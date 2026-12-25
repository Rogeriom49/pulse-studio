use crate::http_runner::execute_single_request;
use crate::models::{
    ApiRequestConfig, AuthConfig, KeyValue, LoadProfile, LoadTestConfig, LoadTestSummary,
    SecurityAuditConfig, TimelinePoint,
};
use crate::pdf_report::{generate_security_pdf_bytes, generate_stress_pdf_bytes};
use crate::security_audit::{run_batch_security_audit, run_security_audit};
use chrono::Utc;
use reqwest::Client;
use std::collections::HashMap;
use std::fs;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use uuid::Uuid;

#[cfg(target_os = "windows")]
pub fn attach_parent_console() {
    #[link(name = "kernel32")]
    extern "system" {
        fn AttachConsole(dw_process_id: u32) -> i32;
    }
    const ATTACH_PARENT_PROCESS: u32 = 0xFFFFFFFF;
    unsafe {
        let _ = AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

#[cfg(not(target_os = "windows"))]
pub fn attach_parent_console() {}

fn print_help() {
    println!(
        "Pulse CLI v0.2 — Testes de APIs, Segurança (OWASP) e Estresse para terminal e CI/CD

USO:
  Pulse.exe api <URL> [--method GET] [--header \"Chave: Valor\"] [--bearer <TOKEN>] [--body '<JSON>']
  Pulse.exe security <URL> [--method GET] [--bearer <TOKEN>] [--batch] [--pdf <saida.pdf>] [--json <saida.json>]
  Pulse.exe stress <URL> [--method GET] [--vus 15] [--duration 10] [--max-p95 1200] [--max-err 2] [--pdf <saida.pdf>]
  Pulse.exe --help

CÓDIGOS DE SAÍDA (CI/CD):
  0 = Sucesso / SLA aprovado / Sem achados Críticos ou Altos
  1 = Falha HTTP, SLA reprovado ou vulnerabilidade Crítica/Alta detectada"
    );
}

fn flag_val(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find(|w| w[0] == name)
        .map(|w| w[1].clone())
}

fn has_flag(args: &[String], name: &str) -> bool {
    args.iter().any(|a| a == name)
}

fn parse_headers(args: &[String]) -> Vec<KeyValue> {
    let mut out = Vec::new();
    for w in args.windows(2) {
        if w[0] == "--header" || w[0] == "-H" {
            if let Some((k, v)) = w[1].split_once(':') {
                out.push(KeyValue {
                    key: k.trim().to_string(),
                    value: v.trim().to_string(),
                    enabled: true,
                });
            }
        }
    }
    out
}

fn build_cli_request(url: &str, args: &[String]) -> ApiRequestConfig {
    let method = flag_val(args, "--method")
        .or_else(|| flag_val(args, "-X"))
        .unwrap_or_else(|| "GET".to_string())
        .to_uppercase();
    let auth = match flag_val(args, "--bearer") {
        Some(t) => AuthConfig::Bearer { token: t },
        None => AuthConfig::None,
    };
    let body = flag_val(args, "--body").unwrap_or_default();
    let body_type = if body.trim().is_empty() {
        "none".to_string()
    } else if body.trim().starts_with('{') || body.trim().starts_with('[') {
        "json".to_string()
    } else {
        "text".to_string()
    };

    ApiRequestConfig {
        id: Uuid::new_v4().to_string(),
        name: format!("CLI {} {}", method, url),
        collection: "CLI".to_string(),
        method,
        url: url.to_string(),
        headers: parse_headers(args),
        params: vec![],
        auth,
        body_type,
        body,
        timeout_ms: 15000,
        assertions: vec![],
    }
}

async fn run_headless_stress(config: LoadTestConfig) -> Result<LoadTestSummary, String> {
    let vus = config.vus.clamp(1, 500);
    let duration_secs = config.duration_secs.clamp(2, 300);
    let client = Client::builder()
        .user_agent("Pulse-CLI-Stress/0.2")
        .pool_max_idle_per_host(vus as usize + 16)
        .tcp_nodelay(true)
        .build()
        .map_err(|e| format!("Falha ao criar cliente HTTP: {}", e))?;

    let (_, _, masked_url) = crate::http_runner::build_request(&client, &config.request, None)?;
    let started = Instant::now();
    let end_time = started + Duration::from_secs(duration_secs);

    let latencies = Arc::new(Mutex::new(Vec::<f64>::new()));
    let counts = Arc::new(Mutex::new(HashMap::<String, u64>::new()));
    let bytes_acc = Arc::new(Mutex::new(0u64));
    let mut handles = Vec::new();

    for _ in 0..vus {
        let c = client.clone();
        let req = config.request.clone();
        let lat = Arc::clone(&latencies);
        let cnt = Arc::clone(&counts);
        let by = Arc::clone(&bytes_acc);
        handles.push(tokio::spawn(async move {
            while Instant::now() < end_time {
                let t0 = Instant::now();
                if let Ok((b, _, _)) = crate::http_runner::build_request(&c, &req, None) {
                    match b.send().await {
                        Ok(r) => {
                            let st = r.status().as_u16().to_string();
                            let len = r.bytes().await.map(|x| x.len() as u64).unwrap_or(0);
                            let ms = t0.elapsed().as_secs_f64() * 1000.0;
                            if let Ok(mut l) = lat.lock() { l.push(ms); }
                            if let Ok(mut m) = cnt.lock() { *m.entry(st).or_insert(0) += 1; }
                            if let Ok(mut b_ref) = by.lock() { *b_ref += len; }
                        }
                        Err(_) => {
                            let ms = t0.elapsed().as_secs_f64() * 1000.0;
                            if let Ok(mut l) = lat.lock() { l.push(ms); }
                            if let Ok(mut m) = cnt.lock() { *m.entry("ERR".to_string()).or_insert(0) += 1; }
                        }
                    }
                }
            }
        }));
    }

    for h in handles {
        let _ = h.await;
    }

    let elapsed = started.elapsed().as_secs_f64().max(0.1);
    let mut sorted = latencies.lock().map(|v| v.clone()).unwrap_or_default();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let status_counts = counts.lock().map(|v| v.clone()).unwrap_or_default();
    let bytes_received = *bytes_acc.lock().unwrap_or_else(|e| e.into_inner());

    let total: u64 = status_counts.values().sum();
    let success: u64 = status_counts
        .iter()
        .filter(|(k, _)| k.starts_with('2') || k.starts_with('3'))
        .map(|(_, v)| *v)
        .sum();
    let failed = total.saturating_sub(success);
    let err_pct = if total > 0 { (failed as f64 / total as f64) * 100.0 } else { 0.0 };
    let pct_fn = |p: f64| -> f64 {
        if sorted.is_empty() {
            return 0.0;
        }
        let idx = ((p / 100.0) * (sorted.len() as f64 - 1.0)).round() as usize;
        sorted[idx.min(sorted.len() - 1)]
    };
    let avg = if sorted.is_empty() { 0.0 } else { sorted.iter().sum::<f64>() / sorted.len() as f64 };
    let p50 = pct_fn(50.0);
    let p95 = pct_fn(95.0);
    let p99 = pct_fn(99.0);
    let min = *sorted.first().unwrap_or(&0.0);
    let max = *sorted.last().unwrap_or(&0.0);
    let rps = total as f64 / elapsed;

    let mut passed = true;
    let mut notes = Vec::new();
    if let Some(lim) = config.max_p95_ms {
        if p95 > lim {
            passed = false;
            notes.push(format!("p95 acima do limite ({:.1} ms > {:.0} ms)", p95, lim));
        } else {
            notes.push(format!("p95 aprovado ({:.1} ms <= {:.0} ms)", p95, lim));
        }
    }
    if let Some(lim) = config.max_error_rate_pct {
        if err_pct > lim {
            passed = false;
            notes.push(format!("Taxa de erro acima do limite ({:.2}% > {:.1}%)", err_pct, lim));
        } else {
            notes.push(format!("Taxa de erro aprovada ({:.2}% <= {:.1}%)", err_pct, lim));
        }
    }

    Ok(LoadTestSummary {
        id: Uuid::new_v4().to_string(),
        name: config.name,
        timestamp: Utc::now().to_rfc3339(),
        method: config.request.method,
        resolved_url: masked_url,
        profile: LoadProfile::Constant,
        vus,
        duration_secs: (elapsed * 10.0).round() / 10.0,
        total_requests: total,
        success_requests: success,
        failed_requests: failed,
        error_rate_pct: (err_pct * 100.0).round() / 100.0,
        rps: (rps * 10.0).round() / 10.0,
        avg_ms: (avg * 10.0).round() / 10.0,
        p50_ms: (p50 * 10.0).round() / 10.0,
        p95_ms: (p95 * 10.0).round() / 10.0,
        p99_ms: (p99 * 10.0).round() / 10.0,
        min_ms: (min * 10.0).round() / 10.0,
        max_ms: (max * 10.0).round() / 10.0,
        bytes_received,
        status_counts,
        error_samples: vec![],
        timeline: vec![TimelinePoint {
            elapsed_secs: (elapsed * 10.0).round() / 10.0,
            rps: (rps * 10.0).round() / 10.0,
            avg_ms: (avg * 10.0).round() / 10.0,
            p95_ms: (p95 * 10.0).round() / 10.0,
            errors: failed,
            active_vus: vus,
        }],
        thresholds_passed: passed,
        threshold_notes: notes,
        aborted: false,
    })
}

/// Se argumentos de CLI forem fornecidos, executa em modo headless e retorna Some(exit_code).
pub fn maybe_run_cli(args: &[String]) -> Option<i32> {
    if args.len() <= 1 {
        return None;
    }
    let cmd = args[1].as_str();
    if matches!(cmd, "--help" | "-h" | "help") {
        attach_parent_console();
        print_help();
        return Some(0);
    }
    if !matches!(cmd, "api" | "security" | "stress") {
        return None;
    }

    attach_parent_console();
    let Some(url) = args.get(2) else {
        eprintln!("Erro: informe a URL alvo. Use `Pulse.exe --help` para ver exemplos.");
        return Some(1);
    };

    let rt = match tokio::runtime::Runtime::new() {
        Ok(r) => r,
        Err(e) => {
            eprintln!("Falha ao iniciar runtime Tokio: {}", e);
            return Some(1);
        }
    };

    let code = rt.block_on(async {
        match cmd {
            "api" => {
                let req = build_cli_request(url, args);
                let res = execute_single_request(&req, None).await;
                println!("Pulse CLI — {} {}", res.method, res.resolved_url);
                if let Some(err) = &res.error {
                    eprintln!("ERRO: {}", err);
                    return 1;
                }
                println!(
                    "Status: {} | Tempo: {} ms | Tamanho: {} bytes",
                    res.status_text, res.duration_ms, res.size_bytes
                );
                let preview: String = res.body.chars().take(600).collect();
                println!("{}", preview);
                if matches!(res.status, Some(s) if (200..400).contains(&s)) {
                    0
                } else {
                    1
                }
            }
            "security" => {
                let req = build_cli_request(url, args);
                let cfg = SecurityAuditConfig {
                    name: format!("CLI Security {}", url),
                    request: req,
                    check_headers: true,
                    check_cors: true,
                    check_auth: true,
                    check_errors_leaks: true,
                    check_rate_limit: true,
                    check_surface: true,
                    secondary_bearer_token: flag_val(args, "--bearer-b"),
                };
                if has_flag(args, "--batch") {
                    match run_batch_security_audit(url.clone(), cfg, None).await {
                        Ok(batch) => {
                            println!(
                                "Pulse Security (Lote) — {} endpoints | Média: {}/100 ({}) | Crítico: {} | Alto: {} | Médio: {}",
                                batch.total_endpoints,
                                batch.average_score,
                                batch.grade_label,
                                batch.critical_total,
                                batch.high_total,
                                batch.medium_total
                            );
                            if let Some(pdf_path) = flag_val(args, "--pdf") {
                                if let Ok(bytes) = generate_security_pdf_bytes(None, Some(&batch)) {
                                    let _ = fs::write(&pdf_path, bytes);
                                    println!("PDF salvo em: {}", pdf_path);
                                }
                            }
                            if let Some(json_path) = flag_val(args, "--json") {
                                if let Ok(txt) = serde_json::to_string_pretty(&batch) {
                                    let _ = fs::write(&json_path, txt);
                                    println!("JSON salvo em: {}", json_path);
                                }
                            }
                            if batch.critical_total == 0 && batch.high_total == 0 { 0 } else { 1 }
                        }
                        Err(e) => {
                            eprintln!("Erro na auditoria em lote: {}", e);
                            1
                        }
                    }
                } else {
                    match run_security_audit(cfg, None).await {
                        Ok(rep) => {
                            println!(
                                "Pulse Security — {} {} | Nota: {}/100 ({}) | Crítico: {} | Alto: {} | Médio: {} | Aprovados: {}",
                                rep.method,
                                rep.target_url,
                                rep.score,
                                rep.grade_label,
                                rep.critical_count,
                                rep.high_count,
                                rep.medium_count,
                                rep.passed_checks
                            );
                            for f in rep.findings.iter().filter(|f| f.severity != "ok") {
                                println!("  - [{}] {} ({})", f.severity.to_uppercase(), f.title, f.owasp_ref);
                            }
                            if let Some(pdf_path) = flag_val(args, "--pdf") {
                                if let Ok(bytes) = generate_security_pdf_bytes(Some(&rep), None) {
                                    let _ = fs::write(&pdf_path, bytes);
                                    println!("PDF salvo em: {}", pdf_path);
                                }
                            }
                            if let Some(json_path) = flag_val(args, "--json") {
                                if let Ok(txt) = serde_json::to_string_pretty(&rep) {
                                    let _ = fs::write(&json_path, txt);
                                    println!("JSON salvo em: {}", json_path);
                                }
                            }
                            if rep.critical_count == 0 && rep.high_count == 0 { 0 } else { 1 }
                        }
                        Err(e) => {
                            eprintln!("Erro na auditoria: {}", e);
                            1
                        }
                    }
                }
            }
            "stress" => {
                let req = build_cli_request(url, args);
                let vus = flag_val(args, "--vus").and_then(|v| v.parse().ok()).unwrap_or(15);
                let duration_secs = flag_val(args, "--duration").and_then(|v| v.parse().ok()).unwrap_or(10);
                let max_p95_ms = flag_val(args, "--max-p95").and_then(|v| v.parse().ok());
                let max_error_rate_pct = flag_val(args, "--max-err").and_then(|v| v.parse().ok());
                let cfg = LoadTestConfig {
                    name: format!("CLI Stress {}", url),
                    request: req,
                    profile: LoadProfile::Constant,
                    vus,
                    duration_secs,
                    ramp_up_secs: 0,
                    think_time_ms: 0,
                    max_p95_ms,
                    max_error_rate_pct,
                };
                match run_headless_stress(cfg).await {
                    Ok(sum) => {
                        println!(
                            "Pulse Stress — {} {} | {} VUs x {:.1}s | RPS: {:.1}/s | Total: {} | p95: {:.1} ms | p99: {:.1} ms | Erro: {:.2}% | SLA: {}",
                            sum.method,
                            sum.resolved_url,
                            sum.vus,
                            sum.duration_secs,
                            sum.rps,
                            sum.total_requests,
                            sum.p95_ms,
                            sum.p99_ms,
                            sum.error_rate_pct,
                            if sum.thresholds_passed { "APROVADO" } else { "REPROVADO" }
                        );
                        if let Some(pdf_path) = flag_val(args, "--pdf") {
                            let bytes = generate_stress_pdf_bytes(&sum);
                            let _ = fs::write(&pdf_path, bytes);
                            println!("PDF salvo em: {}", pdf_path);
                        }
                        if sum.thresholds_passed { 0 } else { 1 }
                    }
                    Err(e) => {
                        eprintln!("Erro no teste de estresse: {}", e);
                        1
                    }
                }
            }
            _ => 0,
        }
    });

    Some(code)
}
