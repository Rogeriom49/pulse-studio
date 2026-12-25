use crate::http_runner::{apply_tls_config, build_request, classify_reqwest_error};
use crate::models::{
    Environment, LoadProfile, LoadTestConfig, LoadTestSummary, LoadTestTick, TimelinePoint,
};
use chrono::Utc;
use reqwest::Client;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};
use uuid::Uuid;

pub struct LoadTestManager {
    pub cancel_flag: Arc<AtomicBool>,
    pub running: Arc<AtomicBool>,
}

impl Default for LoadTestManager {
    fn default() -> Self {
        Self {
            cancel_flag: Arc::new(AtomicBool::new(false)),
            running: Arc::new(AtomicBool::new(false)),
        }
    }
}

impl LoadTestManager {
    pub fn request_stop(&self) {
        self.cancel_flag.store(true, Ordering::SeqCst);
    }
}

#[derive(Default)]
struct MetricsCollector {
    latencies_ms: Vec<f64>,
    window_latencies_ms: Vec<f64>,
    window_requests: u64,
    window_errors: u64,
    total_requests: u64,
    success_requests: u64,
    failed_requests: u64,
    bytes_received: u64,
    status_counts: HashMap<String, u64>,
    error_samples: Vec<String>,
}

fn percentile(sorted: &[f64], pct: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let idx = ((pct / 100.0) * (sorted.len() as f64 - 1.0)).round() as usize;
    sorted[idx.min(sorted.len() - 1)]
}

fn compute_stats(values: &[f64]) -> (f64, f64, f64, f64, f64, f64) {
    if values.is_empty() {
        return (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let sum: f64 = sorted.iter().sum();
    let avg = sum / sorted.len() as f64;
    let p50 = percentile(&sorted, 50.0);
    let p95 = percentile(&sorted, 95.0);
    let p99 = percentile(&sorted, 99.0);
    let min = *sorted.first().unwrap_or(&0.0);
    let max = *sorted.last().unwrap_or(&0.0);
    (avg, p50, p95, p99, min, max)
}

pub async fn run_load_test(
    app: AppHandle,
    manager: &LoadTestManager,
    config: LoadTestConfig,
    env: Option<Environment>,
) -> Result<LoadTestSummary, String> {
    if manager.running.swap(true, Ordering::SeqCst) {
        return Err("Já existe um teste de estresse em andamento. Interrompa ou aguarde a conclusão.".to_string());
    }
    manager.cancel_flag.store(false, Ordering::SeqCst);

    let result = run_load_test_inner(app, manager, config, env).await;
    manager.running.store(false, Ordering::SeqCst);
    result
}

async fn run_load_test_inner(
    app: AppHandle,
    manager: &LoadTestManager,
    config: LoadTestConfig,
    env: Option<Environment>,
) -> Result<LoadTestSummary, String> {
    let vus = config.vus.clamp(1, 500);
    let duration_secs = config.duration_secs.clamp(2, 300);
    let ramp_up_secs = config.ramp_up_secs.min(duration_secs.saturating_sub(1));
    let think_time_ms = config.think_time_ms.min(10_000);

    let client = apply_tls_config(
        Client::builder()
            .user_agent("Pulse-StressTest/0.2")
            .pool_max_idle_per_host(vus as usize + 16)
            .tcp_nodelay(true),
        env.as_ref(),
    )?
    .build()
    .map_err(|e| format!("Falha ao inicializar cliente de carga: {}", e))?;

    // Validação prévia da requisição antes de disparar os usuários virtuais
    let (_, _, masked_url) = build_request(&client, &config.request, env.as_ref())?;

    let run_id = Uuid::new_v4().to_string();
    let metrics = Arc::new(Mutex::new(MetricsCollector::default()));
    let active_vus = Arc::new(AtomicU32::new(0));
    let cancel_flag = Arc::clone(&manager.cancel_flag);
    let started = Instant::now();
    let end_time = started + Duration::from_secs(duration_secs);

    let mut handles = Vec::with_capacity(vus as usize);

    for vu_idx in 0..vus {
        let start_delay = match config.profile {
            LoadProfile::Constant => Duration::from_millis(0),
            LoadProfile::RampUp => {
                let effective_ramp = if ramp_up_secs == 0 {
                    (duration_secs / 2).max(1)
                } else {
                    ramp_up_secs
                };
                let ratio = vu_idx as f64 / (vus.max(1) as f64);
                Duration::from_secs_f64(ratio * effective_ramp as f64)
            }
            LoadProfile::Spike => {
                let baseline_count = (vus / 5).max(1);
                if vu_idx < baseline_count {
                    Duration::from_millis(0)
                } else {
                    Duration::from_secs_f64(duration_secs as f64 * 0.30)
                }
            }
        };

        let client_clone = client.clone();
        let req_cfg = config.request.clone();
        let env_clone = env.clone();
        let metrics_clone = Arc::clone(&metrics);
        let active_clone = Arc::clone(&active_vus);
        let cancel_clone = Arc::clone(&cancel_flag);

        handles.push(tokio::spawn(async move {
            if !start_delay.is_zero() {
                let wake_at = started + start_delay;
                while Instant::now() < wake_at {
                    if cancel_clone.load(Ordering::Relaxed) || Instant::now() >= end_time {
                        return;
                    }
                    tokio::time::sleep(Duration::from_millis(80)).await;
                }
            }

            active_clone.fetch_add(1, Ordering::Relaxed);

            while Instant::now() < end_time && !cancel_clone.load(Ordering::Relaxed) {
                let req_start = Instant::now();
                let built = build_request(&client_clone, &req_cfg, env_clone.as_ref());
                match built {
                    Ok((builder, _, _)) => match builder.send().await {
                        Ok(resp) => {
                            let status = resp.status().as_u16();
                            let bytes_len = resp.bytes().await.map(|b| b.len() as u64).unwrap_or(0);
                            let elapsed_ms = req_start.elapsed().as_secs_f64() * 1000.0;
                            let ok = (200..400).contains(&status);

                            if let Ok(mut m) = metrics_clone.lock() {
                                m.total_requests += 1;
                                m.window_requests += 1;
                                m.bytes_received += bytes_len;
                                m.latencies_ms.push(elapsed_ms);
                                m.window_latencies_ms.push(elapsed_ms);
                                *m.status_counts.entry(status.to_string()).or_insert(0) += 1;
                                if ok {
                                    m.success_requests += 1;
                                } else {
                                    m.failed_requests += 1;
                                    m.window_errors += 1;
                                    if m.error_samples.len() < 8 {
                                        let sample = format!("HTTP {}", status);
                                        if !m.error_samples.contains(&sample) {
                                            m.error_samples.push(sample);
                                        }
                                    }
                                }
                            }
                        }
                        Err(e) => {
                            let elapsed_ms = req_start.elapsed().as_secs_f64() * 1000.0;
                            let (err_label, _) = classify_reqwest_error(&e);
                            if let Ok(mut m) = metrics_clone.lock() {
                                m.total_requests += 1;
                                m.window_requests += 1;
                                m.failed_requests += 1;
                                m.window_errors += 1;
                                m.latencies_ms.push(elapsed_ms);
                                m.window_latencies_ms.push(elapsed_ms);
                                *m.status_counts.entry("ERR".to_string()).or_insert(0) += 1;
                                if m.error_samples.len() < 8 && !m.error_samples.contains(&err_label)
                                {
                                    m.error_samples.push(err_label);
                                }
                            }
                        }
                    },
                    Err(e) => {
                        if let Ok(mut m) = metrics_clone.lock() {
                            m.total_requests += 1;
                            m.failed_requests += 1;
                            m.window_errors += 1;
                            if m.error_samples.len() < 8 && !m.error_samples.contains(&e) {
                                m.error_samples.push(e);
                            }
                        }
                        break;
                    }
                }

                if think_time_ms > 0 && Instant::now() < end_time && !cancel_clone.load(Ordering::Relaxed)
                {
                    tokio::time::sleep(Duration::from_millis(think_time_ms)).await;
                }
            }

            active_clone.fetch_sub(1, Ordering::Relaxed);
        }));
    }

    // Loop de telemetria a cada 500ms
    let mut timeline: Vec<TimelinePoint> = Vec::new();
    let mut last_tick = Instant::now();

    loop {
        tokio::time::sleep(Duration::from_millis(500)).await;
        let now = Instant::now();
        let dt = now.duration_since(last_tick).as_secs_f64().max(0.1);
        last_tick = now;

        let elapsed = now.duration_since(started).as_secs_f64();
        let active = active_vus.load(Ordering::Relaxed);
        let done_by_time = now >= end_time;
        let cancelled = cancel_flag.load(Ordering::Relaxed);

        let tick_payload = if let Ok(mut m) = metrics.lock() {
            let window_rps = m.window_requests as f64 / dt;
            let (win_avg, _, win_p95, _, _, _) = compute_stats(&m.window_latencies_ms);
            let win_errors = m.window_errors;
            m.window_requests = 0;
            m.window_errors = 0;
            m.window_latencies_ms.clear();

            let (avg, p50, p95, p99, _, _) = compute_stats(&m.latencies_ms);
            let point = TimelinePoint {
                elapsed_secs: (elapsed * 10.0).round() / 10.0,
                rps: (window_rps * 10.0).round() / 10.0,
                avg_ms: (win_avg * 10.0).round() / 10.0,
                p95_ms: (win_p95 * 10.0).round() / 10.0,
                errors: win_errors,
                active_vus: active,
            };
            timeline.push(point.clone());

            Some(LoadTestTick {
                run_id: run_id.clone(),
                elapsed_secs: elapsed.min(duration_secs as f64),
                duration_secs,
                active_vus: active,
                total_requests: m.total_requests,
                success_requests: m.success_requests,
                failed_requests: m.failed_requests,
                current_rps: point.rps,
                avg_ms: (avg * 10.0).round() / 10.0,
                p50_ms: (p50 * 10.0).round() / 10.0,
                p95_ms: (p95 * 10.0).round() / 10.0,
                p99_ms: (p99 * 10.0).round() / 10.0,
                status_counts: m.status_counts.clone(),
                point,
                finished: false,
            })
        } else {
            None
        };

        if let Some(tick) = tick_payload {
            let _ = app.emit("load-test-tick", tick);
        }

        if done_by_time || cancelled {
            break;
        }
    }

    for h in handles {
        let _ = h.await;
    }

    let total_elapsed = started.elapsed().as_secs_f64().max(0.1);
    let aborted = cancel_flag.load(Ordering::Relaxed);

    let m = metrics
        .lock()
        .map_err(|_| "Erro ao consolidar métricas do teste de estresse.".to_string())?;

    let (avg, p50, p95, p99, min, max) = compute_stats(&m.latencies_ms);
    let rps = m.total_requests as f64 / total_elapsed;
    let error_rate_pct = if m.total_requests > 0 {
        (m.failed_requests as f64 / m.total_requests as f64) * 100.0
    } else {
        0.0
    };

    let mut thresholds_passed = true;
    let mut threshold_notes = Vec::new();

    if let Some(limit_p95) = config.max_p95_ms {
        if p95 <= limit_p95 {
            threshold_notes.push(format!(
                "Latência p95 aprovada ({:.1} ms ≤ {:.0} ms)",
                p95, limit_p95
            ));
        } else {
            thresholds_passed = false;
            threshold_notes.push(format!(
                "Latência p95 acima do limite ({:.1} ms > {:.0} ms)",
                p95, limit_p95
            ));
        }
    }

    if let Some(limit_err) = config.max_error_rate_pct {
        if error_rate_pct <= limit_err {
            threshold_notes.push(format!(
                "Taxa de erro aprovada ({:.2}% ≤ {:.1}%)",
                error_rate_pct, limit_err
            ));
        } else {
            thresholds_passed = false;
            threshold_notes.push(format!(
                "Taxa de erro acima do limite ({:.2}% > {:.1}%)",
                error_rate_pct, limit_err
            ));
        }
    }

    if threshold_notes.is_empty() {
        if error_rate_pct == 0.0 {
            threshold_notes.push("Todas as requisições foram atendidas sem falhas.".to_string());
        } else {
            threshold_notes.push(format!(
                "Teste concluído com {:.2}% de falhas nas respostas.",
                error_rate_pct
            ));
        }
    }

    let summary = LoadTestSummary {
        id: run_id,
        name: config.name,
        timestamp: Utc::now().to_rfc3339(),
        method: config.request.method.to_uppercase(),
        resolved_url: masked_url,
        profile: config.profile,
        vus,
        duration_secs: (total_elapsed * 10.0).round() / 10.0,
        total_requests: m.total_requests,
        success_requests: m.success_requests,
        failed_requests: m.failed_requests,
        error_rate_pct: (error_rate_pct * 100.0).round() / 100.0,
        rps: (rps * 10.0).round() / 10.0,
        avg_ms: (avg * 10.0).round() / 10.0,
        p50_ms: (p50 * 10.0).round() / 10.0,
        p95_ms: (p95 * 10.0).round() / 10.0,
        p99_ms: (p99 * 10.0).round() / 10.0,
        min_ms: (min * 10.0).round() / 10.0,
        max_ms: (max * 10.0).round() / 10.0,
        bytes_received: m.bytes_received,
        status_counts: m.status_counts.clone(),
        error_samples: m.error_samples.clone(),
        timeline,
        thresholds_passed,
        threshold_notes,
        aborted,
    };

    Ok(summary)
}
