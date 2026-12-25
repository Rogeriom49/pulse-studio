use crate::http_runner::{apply_tls_config, classify_reqwest_error, resolve_template};
use crate::models::{Environment, HealthCheckResult, HealthTarget};
use chrono::Utc;
use futures::future::join_all;
use reqwest::Client;
use std::time::{Duration, Instant};

pub async fn check_all_targets(
    targets: Vec<HealthTarget>,
    env: Option<Environment>,
) -> Vec<HealthCheckResult> {
    let client = apply_tls_config(
        Client::builder()
            .user_agent("Pulse-HealthMonitor/0.2")
            .timeout(Duration::from_secs(12)),
        env.as_ref(),
    )
    .and_then(|b| b.build().map_err(|e| e.to_string()))
    .unwrap_or_else(|_| Client::new());

    let tasks = targets.into_iter().map(|target| {
        let client_clone = client.clone();
        let env_ref = env.clone();
        async move { check_single_target(&client_clone, &target, env_ref.as_ref()).await }
    });

    join_all(tasks).await
}

async fn check_single_target(
    client: &Client,
    target: &HealthTarget,
    env: Option<&Environment>,
) -> HealthCheckResult {
    let checked_at = Utc::now().to_rfc3339();
    let mut resolved = resolve_template(target.url.trim(), env);
    if !resolved.starts_with("http://") && !resolved.starts_with("https://") && !resolved.is_empty()
    {
        resolved = format!("https://{}", resolved);
    }
    let is_https = resolved.starts_with("https://");

    let started = Instant::now();
    match client.get(&resolved).send().await {
        Ok(resp) => {
            let status_code = resp.status().as_u16();
            let server_header = resp
                .headers()
                .get("server")
                .and_then(|v| v.to_str().ok())
                .map(|s| s.to_string());

            let body_text = if !target.keyword.trim().is_empty() {
                resp.text().await.unwrap_or_default()
            } else {
                let _ = resp.bytes().await;
                String::new()
            };

            let latency_ms = started.elapsed().as_millis() as u64;
            let keyword_matched = if !target.keyword.trim().is_empty() {
                Some(body_text.to_lowercase().contains(&target.keyword.trim().to_lowercase()))
            } else {
                None
            };

            let status_ok = status_code == target.expected_status;
            let keyword_ok = keyword_matched.unwrap_or(true);
            let latency_ok = latency_ms <= target.max_latency_ms;

            let (healthy, status_label, friendly_hint) = if !status_ok {
                (
                    false,
                    "Alerta".to_string(),
                    format!(
                        "Respondeu com HTTP {}, mas o esperado era {}.",
                        status_code, target.expected_status
                    ),
                )
            } else if !keyword_ok {
                (
                    false,
                    "Alerta".to_string(),
                    format!(
                        "A aplicação respondeu HTTP {}, mas a palavra-chave \"{}\" não apareceu no conteúdo.",
                        status_code, target.keyword
                    ),
                )
            } else if !latency_ok {
                (
                    true,
                    "Lento".to_string(),
                    format!(
                        "Aplicação no ar, porém acima do tempo ideal ({} ms > {} ms).",
                        latency_ms, target.max_latency_ms
                    ),
                )
            } else {
                (
                    true,
                    "Saudável".to_string(),
                    format!("Aplicação respondendo bem em {} ms.", latency_ms),
                )
            };

            HealthCheckResult {
                target_id: target.id.clone(),
                name: target.name.clone(),
                url: resolved,
                healthy,
                status_label,
                status_code: Some(status_code),
                latency_ms,
                is_https,
                server_header,
                keyword_matched,
                error: None,
                friendly_hint,
                checked_at,
            }
        }
        Err(err) => {
            let latency_ms = started.elapsed().as_millis() as u64;
            let (err_msg, hint) = classify_reqwest_error(&err);
            HealthCheckResult {
                target_id: target.id.clone(),
                name: target.name.clone(),
                url: resolved,
                healthy: false,
                status_label: "Indisponível".to_string(),
                status_code: None,
                latency_ms,
                is_https,
                server_header: None,
                keyword_matched: None,
                error: Some(err_msg),
                friendly_hint: hint,
                checked_at,
            }
        }
    }
}
