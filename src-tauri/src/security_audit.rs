use crate::discovery::discover_endpoints;
use crate::http_runner::{apply_tls_config, build_request, mask_secrets, resolve_template};
use crate::models::{
    ApiRequestConfig, AuthConfig, BatchSecuritySummary, BatchSecurityTarget, Environment,
    SecurityAuditConfig, SecurityAuditReport, SecurityFinding,
};
use futures::future::join_all;
use std::sync::Arc;
use tokio::sync::Semaphore;
use chrono::Utc;
use reqwest::header::{HeaderValue, CONTENT_TYPE, ORIGIN};
use reqwest::{Client, Method};
use std::time::{Duration, Instant};
use uuid::Uuid;

fn finding(
    id: &str,
    category: &str,
    owasp_ref: &str,
    severity: &str,
    title: &str,
    description: impl Into<String>,
    evidence: impl Into<String>,
    remediation: impl Into<String>,
) -> SecurityFinding {
    SecurityFinding {
        id: id.to_string(),
        category: category.to_string(),
        owasp_ref: owasp_ref.to_string(),
        severity: severity.to_string(),
        title: title.to_string(),
        description: description.into(),
        evidence: evidence.into(),
        remediation: remediation.into(),
    }
}

pub fn compute_security_score(findings: &[SecurityFinding]) -> (u8, String) {
    let mut score: i32 = 100;
    for f in findings {
        match f.severity.as_str() {
            "critical" => score -= 25,
            "high" => score -= 15,
            "medium" => score -= 8,
            "low" => score -= 3,
            _ => {}
        }
    }
    let clamped = score.clamp(0, 100) as u8;
    let label = if clamped >= 85 {
        "Excelente"
    } else if clamped >= 65 {
        "Bom"
    } else if clamped >= 40 {
        "Atenção"
    } else {
        "Crítico"
    };
    (clamped, label.to_string())
}

fn detect_sensitive_patterns(body: &str) -> Vec<&'static str> {
    let lower = body.to_lowercase();
    let mut hits = Vec::new();
    let checks: &[(&str, &str)] = &[
        ("-----begin private key-----", "Chave privada exposta na resposta"),
        ("-----begin rsa private key-----", "Chave privada RSA exposta"),
        ("akia", "Possível chave de acesso AWS (AKIA...)"),
        ("sqlstate", "Mensagem interna de banco de dados (SQLSTATE)"),
        ("syntax error at or near", "Erro de sintaxe SQL exposto"),
        ("nullpointerexception", "Stack trace Java (NullPointerException)"),
        ("traceback (most recent call last)", "Stack trace Python exposto"),
        ("at object.<anonymous>", "Stack trace Node.js exposto"),
        ("referenceerror:", "Erro interno de runtime JavaScript exposto"),
        ("stacktrace", "Campo de stacktrace exposto no erro"),
    ];

    for (needle, label) in checks {
        if *needle == "akia" {
            // Verifica padrão mais específico de AWS Key (AKIA + 16 chars alfanuméricos)
            if body.contains("AKIA") && body.len() >= 20 {
                let bytes = body.as_bytes();
                for win in bytes.windows(20) {
                    if &win[0..4] == b"AKIA"
                        && win[4..].iter().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
                    {
                        hits.push(*label);
                        break;
                    }
                }
            }
        } else if lower.contains(needle) {
            hits.push(*label);
        }
    }
    hits
}

pub async fn run_security_audit(
    config: SecurityAuditConfig,
    env: Option<Environment>,
) -> Result<SecurityAuditReport, String> {
    let started = Instant::now();
    let client = apply_tls_config(
        Client::builder()
            .user_agent("Pulse-SecurityAudit/0.2")
            .timeout(Duration::from_secs(10))
            .redirect(reqwest::redirect::Policy::limited(5)),
        env.as_ref(),
    )?
    .build()
    .map_err(|e| format!("Falha ao inicializar cliente de auditoria: {}", e))?;

    let (base_builder, final_url, masked_url) =
        build_request(&client, &config.request, env.as_ref())?;

    let parsed_url = url::Url::parse(&final_url)
        .map_err(|e| format!("URL inválida para auditoria: {}", e))?;
    let origin = parsed_url.origin().ascii_serialization();
    let is_https = parsed_url.scheme() == "https";

    let mut findings: Vec<SecurityFinding> = Vec::new();

    // 1. Transporte / HTTPS
    if is_https {
        findings.push(finding(
            "transport-https",
            "Transporte & TLS",
            "API8 — Má Configuração",
            "ok",
            "Conexão criptografada via HTTPS",
            "O endpoint utiliza HTTPS para proteger dados e credenciais em trânsito.",
            format!("Esquema detectado: {}", parsed_url.scheme()),
            "Mantenha TLS 1.2+ ativo e renove certificados automaticamente.",
        ));
    } else {
        let is_local = parsed_url
            .host_str()
            .map(|h| h == "localhost" || h == "127.0.0.1" || h == "::1")
            .unwrap_or(false);
        findings.push(finding(
            "transport-http",
            "Transporte & TLS",
            "API8 — Má Configuração",
            if is_local { "medium" } else { "high" },
            "Endpoint operando sem HTTPS (HTTP puro)",
            if is_local {
                "O endpoint está em HTTP local (aceitável em desenvolvimento, mas crítico se publicado assim)."
            } else {
                "Dados, cabeçalhos e tokens trafegam sem criptografia e podem ser interceptados na rede."
            },
            format!("URL avaliada: {}", masked_url),
            "Habilite HTTPS (TLS 1.2/1.3) e redirecione automaticamente tráfego HTTP para HTTPS.",
        ));
    }

    // Execução base para inspecionar cabeçalhos, corpo e status
    let base_resp = base_builder
        .send()
        .await
        .map_err(|e| format!("Não foi possível conectar ao endpoint para auditar: {}", e))?;
    let base_status = base_resp.status().as_u16();
    let base_headers = base_resp.headers().clone();
    let base_body = base_resp.text().await.unwrap_or_default();

    // 2. Cabeçalhos de Segurança HTTP
    if config.check_headers {
        let has_header = |name: &str| base_headers.get(name).is_some();

        if is_https {
            if has_header("strict-transport-security") {
                findings.push(finding(
                    "hdr-hsts",
                    "Cabeçalhos HTTP",
                    "API8 — Má Configuração",
                    "ok",
                    "HSTS configurado",
                    "O servidor instrui clientes a sempre utilizarem HTTPS.",
                    format!(
                        "Strict-Transport-Security: {}",
                        base_headers
                            .get("strict-transport-security")
                            .and_then(|v| v.to_str().ok())
                            .unwrap_or("")
                    ),
                    "Nenhuma ação necessária.",
                ));
            } else {
                findings.push(finding(
                    "hdr-hsts-missing",
                    "Cabeçalhos HTTP",
                    "API8 — Má Configuração",
                    "medium",
                    "Cabeçalho Strict-Transport-Security (HSTS) ausente",
                    "Sem HSTS, navegadores podem tentar conexões HTTP antes do redirecionamento, abrindo margem para downgrade.",
                    "Cabeçalho 'Strict-Transport-Security' não encontrado.",
                    "Adicione 'Strict-Transport-Security: max-age=31536000; includeSubDomains' nas respostas HTTPS.",
                ));
            }
        }

        let xcto = base_headers
            .get("x-content-type-options")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        if xcto.eq_ignore_ascii_case("nosniff") {
            findings.push(finding(
                "hdr-xcto",
                "Cabeçalhos HTTP",
                "API8 — Má Configuração",
                "ok",
                "X-Content-Type-Options configurado como nosniff",
                "Previne que navegadores interpretem respostas com tipo MIME incorreto.",
                format!("X-Content-Type-Options: {}", xcto),
                "Nenhuma ação necessária.",
            ));
        } else {
            findings.push(finding(
                "hdr-xcto-missing",
                "Cabeçalhos HTTP",
                "API8 — Má Configuração",
                "low",
                "Cabeçalho X-Content-Type-Options ausente",
                "Sem 'nosniff', clientes podem tentar adivinhar o tipo do conteúdo retornado (MIME sniffing).",
                "Cabeçalho 'X-Content-Type-Options: nosniff' não encontrado.",
                "Retorne o cabeçalho 'X-Content-Type-Options: nosniff' em todas as respostas da API.",
            ));
        }

        let has_framing_guard = has_header("x-frame-options")
            || base_headers
                .get("content-security-policy")
                .and_then(|v| v.to_str().ok())
                .map(|v| v.to_lowercase().contains("frame-ancestors"))
                .unwrap_or(false);

        if has_framing_guard {
            findings.push(finding(
                "hdr-frame-ok",
                "Cabeçalhos HTTP",
                "API8 — Má Configuração",
                "ok",
                "Proteção contra Clickjacking presente",
                "A resposta define X-Frame-Options ou CSP frame-ancestors.",
                "Proteção de enquadramento detectada nos cabeçalhos.",
                "Nenhuma ação necessária.",
            ));
        } else {
            findings.push(finding(
                "hdr-frame-missing",
                "Cabeçalhos HTTP",
                "API8 — Má Configuração",
                "low",
                "Cabeçalho X-Frame-Options / CSP ausente",
                "Embora mais crítico em páginas HTML, definir CSP/X-Frame-Options reforça a defesa em profundidade.",
                "Nem 'X-Frame-Options' nem 'Content-Security-Policy' foram encontrados.",
                "Adicione 'X-Frame-Options: DENY' e 'Content-Security-Policy: frame-ancestors 'none''.",
            ));
        }

        // Vazamento de tecnologia via Server / X-Powered-By
        let mut tech_leaks = Vec::new();
        for hdr_name in ["x-powered-by", "server", "x-aspnet-version"] {
            if let Some(val) = base_headers.get(hdr_name).and_then(|v| v.to_str().ok()) {
                if !val.trim().is_empty() {
                    tech_leaks.push(format!("{}: {}", hdr_name, val));
                }
            }
        }
        if tech_leaks.is_empty() {
            findings.push(finding(
                "hdr-fingerprint-ok",
                "Cabeçalhos HTTP",
                "API8 — Má Configuração",
                "ok",
                "Sem exposição explícita de tecnologia nos cabeçalhos",
                "Cabeçalhos como X-Powered-By e Server não revelam framework ou versão.",
                "Nenhum cabeçalho de fingerprint detectado.",
                "Nenhuma ação necessária.",
            ));
        } else {
            findings.push(finding(
                "hdr-fingerprint",
                "Cabeçalhos HTTP",
                "API8 — Má Configuração",
                "low",
                "Exposição de tecnologia/servidor nos cabeçalhos",
                "Revelar o servidor ou framework facilita o mapeamento de versões e vulnerabilidades conhecidas.",
                tech_leaks.join(" · "),
                "Remova ou oculte os cabeçalhos 'X-Powered-By' e 'Server' no servidor/proxy reverso.",
            ));
        }
    }

    // 3. Verificação de CORS
    if config.check_cors {
        let probe_origin = "https://origem-nao-autorizada.pulse.invalid";
        if let Ok(cors_resp) = client
            .get(&final_url)
            .header(ORIGIN, HeaderValue::from_static(probe_origin))
            .send()
            .await
        {
            let acao = cors_resp
                .headers()
                .get("access-control-allow-origin")
                .and_then(|v| v.to_str().ok())
                .map(|s| s.trim().to_string());
            let acac = cors_resp
                .headers()
                .get("access-control-allow-credentials")
                .and_then(|v| v.to_str().ok())
                .map(|s| s.eq_ignore_ascii_case("true"))
                .unwrap_or(false);

            match acao.as_deref() {
                Some(o) if o == probe_origin && acac => {
                    findings.push(finding(
                        "cors-reflected-creds",
                        "Política CORS",
                        "API8 — Má Configuração",
                        "critical",
                        "CORS reflete qualquer origem com credenciais habilitadas",
                        "A API aceitou uma origem externa arbitrária junto com Access-Control-Allow-Credentials: true, permitindo que sites terceiros leiam dados autenticados.",
                        format!("Origin enviado: {} -> ACAO: {}, ACAC: true", probe_origin, o),
                        "Valide o cabeçalho Origin contra uma lista explícita (allowlist) de domínios confiáveis.",
                    ));
                }
                Some(o) if o == probe_origin => {
                    findings.push(finding(
                        "cors-reflected",
                        "Política CORS",
                        "API8 — Má Configuração",
                        "high",
                        "CORS reflete dinamicamente qualquer domínio de origem",
                        "O servidor ecoou uma origem externa desconhecida em Access-Control-Allow-Origin.",
                        format!("Origin enviado: {} -> ACAO: {}", probe_origin, o),
                        "Restrinja Access-Control-Allow-Origin apenas aos domínios autorizados da sua aplicação.",
                    ));
                }
                Some("*") if acac => {
                    findings.push(finding(
                        "cors-wildcard-creds",
                        "Política CORS",
                        "API8 — Má Configuração",
                        "high",
                        "CORS curinga (*) combinado com Allow-Credentials",
                        "Configuração insegura que mistura acesso público total (*) com envio de credenciais.",
                        "Access-Control-Allow-Origin: * · Access-Control-Allow-Credentials: true",
                        "Nunca combine '*' com Allow-Credentials: true; defina origens explícitas.",
                    ));
                }
                Some("*") => {
                    findings.push(finding(
                        "cors-wildcard",
                        "Política CORS",
                        "API8 — Má Configuração",
                        "medium",
                        "CORS permissivo com curinga (*)",
                        "Qualquer site na internet pode consultar esta API via navegador. Aceitável apenas para APIs 100% públicas.",
                        "Access-Control-Allow-Origin: *",
                        "Se a API for privada ou exigir autenticação, substitua '*' pela lista exata de origens confiáveis.",
                    ));
                }
                _ => {
                    findings.push(finding(
                        "cors-ok",
                        "Política CORS",
                        "API8 — Má Configuração",
                        "ok",
                        "Política CORS restritiva para origens desconhecidas",
                        "A API não liberou uma origem externa não autorizada.",
                        format!(
                            "Access-Control-Allow-Origin: {}",
                            acao.unwrap_or_else(|| "(não definido)".to_string())
                        ),
                        "Nenhuma ação necessária.",
                    ));
                }
            }
        }
    }

    // 4. Controle de Autenticação (OWASP API2)
    if config.check_auth {
        let has_auth_configured = !matches!(config.request.auth, AuthConfig::None)
            || config
                .request
                .headers
                .iter()
                .any(|h| h.enabled && h.key.eq_ignore_ascii_case("authorization"));

        if has_auth_configured {
            let mut no_auth_req: ApiRequestConfig = config.request.clone();
            no_auth_req.auth = AuthConfig::None;
            no_auth_req
                .headers
                .retain(|h| !h.key.eq_ignore_ascii_case("authorization"));

            if let Ok((b_no_auth, _, _)) = build_request(&client, &no_auth_req, env.as_ref()) {
                if let Ok(resp) = b_no_auth.send().await {
                    let st = resp.status().as_u16();
                    if (200..300).contains(&st) {
                        findings.push(finding(
                            "auth-bypass-no-creds",
                            "Autenticação",
                            "API2 — Falha de Autenticação",
                            "critical",
                            "Endpoint respondeu sucesso (2xx) mesmo SEM credenciais",
                            "Você configurou autenticação nesta requisição, mas ao reenviar sem token/credenciais a API ainda retornou sucesso.",
                            format!("Requisição sem Authorization retornou HTTP {}", st),
                            "Exija validação obrigatória de token/sessão no middleware da rota e retorne HTTP 401 quando ausente.",
                        ));
                    } else if st == 401 || st == 403 {
                        findings.push(finding(
                            "auth-required-ok",
                            "Autenticação",
                            "API2 — Falha de Autenticação",
                            "ok",
                            "Acesso sem credenciais bloqueado corretamente",
                            "Ao remover as credenciais, o servidor recusou a chamada conforme esperado.",
                            format!("Requisição sem credenciais retornou HTTP {}", st),
                            "Nenhuma ação necessária.",
                        ));
                    }
                }
            }

            // Testa também com token adulterado/inválido
            let mut bad_token_req = config.request.clone();
            bad_token_req.auth = AuthConfig::Bearer {
                token: "pulse-token-invalido-teste-000".to_string(),
            };
            if let Ok((b_bad, _, _)) = build_request(&client, &bad_token_req, env.as_ref()) {
                if let Ok(resp) = b_bad.send().await {
                    let st = resp.status().as_u16();
                    if (200..300).contains(&st) {
                        findings.push(finding(
                            "auth-invalid-token-accepted",
                            "Autenticação",
                            "API2 — Falha de Autenticação",
                            "critical",
                            "API aceitou um token Bearer inválido",
                            "Um token fictício foi aceito pelo endpoint com resposta 2xx — possível falta de verificação de assinatura ou expiração.",
                            format!("Token inválido retornou HTTP {}", st),
                            "Valide assinatura criptográfica, emissor (iss), audiência (aud) e expiração (exp) do token no servidor.",
                        ));
                    } else if st == 401 || st == 403 {
                        findings.push(finding(
                            "auth-invalid-token-rejected",
                            "Autenticação",
                            "API2 — Falha de Autenticação",
                            "ok",
                            "Token inválido rejeitado corretamente",
                            "A API validou a credencial e rejeitou o token fictício.",
                            format!("Token inválido retornou HTTP {}", st),
                            "Nenhuma ação necessária.",
                        ));
                    }
                }
            }
        } else {
            findings.push(finding(
                "auth-not-configured",
                "Autenticação",
                "API2 — Falha de Autenticação",
                "low",
                "Endpoint testado sem autenticação configurada",
                "A requisição atual não possui Bearer/Basic/API Key configurado, portanto o teste de quebra de autenticação foi pulado.",
                format!("Status atual sem auth: HTTP {}", base_status),
                "Se este endpoint deveria ser privado, configure a autenticação na requisição e execute a auditoria novamente.",
            ));
        }

        // Teste Guiado BOLA / IDOR (OWASP API1) quando o usuário informa um Token B
        if let Some(sec_tok_raw) = config.secondary_bearer_token.as_deref() {
            let sec_tok = sec_tok_raw.trim();
            if !sec_tok.is_empty() && (200..300).contains(&base_status) {
                let mut user_b_req = config.request.clone();
                user_b_req.auth = AuthConfig::Bearer {
                    token: sec_tok.to_string(),
                };
                if let Ok((b_user_b, _, _)) = build_request(&client, &user_b_req, env.as_ref()) {
                    if let Ok(resp_b) = b_user_b.send().await {
                        let st_b = resp_b.status().as_u16();
                        let body_b = resp_b.text().await.unwrap_or_default();
                        if st_b == 401 || st_b == 403 || st_b == 404 {
                            findings.push(finding(
                                "bola-protected",
                                "Controle de Objeto (BOLA/IDOR)",
                                "API1 — BOLA / IDOR",
                                "ok",
                                "Isolamento entre Usuário A e Usuário B validado",
                                "Ao tentar acessar o mesmo recurso com o Token do Usuário B, a API bloqueou ou ocultou o objeto corretamente.",
                                format!("Usuário A: HTTP {} · Usuário B: HTTP {}", base_status, st_b),
                                "Nenhuma ação necessária.",
                            ));
                        } else if (200..300).contains(&st_b) {
                            let same_payload = !base_body.is_empty() && body_b == base_body;
                            findings.push(finding(
                                "bola-risk",
                                "Controle de Objeto (BOLA/IDOR)",
                                "API1 — BOLA / IDOR",
                                if same_payload { "critical" } else { "high" },
                                if same_payload {
                                    "Possível BOLA/IDOR: Usuário B recebeu o MESMO conteúdo do Usuário A"
                                } else {
                                    "Atenção BOLA/IDOR: Usuário B obteve HTTP 2xx no recurso do Usuário A"
                                },
                                "O endpoint retornou sucesso para um segundo token diferente na mesma rota/ID. Se este recurso pertence apenas ao Usuário A, há quebra de autorização em nível de objeto.",
                                format!(
                                    "Usuário A: HTTP {} ({} bytes) · Usuário B: HTTP {} ({} bytes)",
                                    base_status,
                                    base_body.len(),
                                    st_b,
                                    body_b.len()
                                ),
                                "Valide no backend se o dono do recurso (owner_id/tenant_id) corresponde ao usuário autenticado no token antes de retornar os dados.",
                            ));
                        }
                    }
                }
            }
        }
    }

    // 5. Erros Verbosos e Vazamento de Dados Sensíveis
    if config.check_errors_leaks {
        let mut leak_hits = detect_sensitive_patterns(&base_body);

        // Envia um JSON malformado inofensivo apenas em métodos com corpo (ou POST seguro) para checar se vaza stacktrace
        if matches!(
            config.request.method.to_uppercase().as_str(),
            "POST" | "PUT" | "PATCH"
        ) {
            if let Ok(resp) = client
                .request(
                    Method::from_bytes(config.request.method.to_uppercase().as_bytes())
                        .unwrap_or(Method::POST),
                    &final_url,
                )
                .header(CONTENT_TYPE, HeaderValue::from_static("application/json"))
                .body("{json_invalido_teste_pulse")
                .send()
                .await
            {
                let err_status = resp.status().as_u16();
                let err_body = resp.text().await.unwrap_or_default();
                let err_leaks = detect_sensitive_patterns(&err_body);
                for h in err_leaks {
                    if !leak_hits.contains(&h) {
                        leak_hits.push(h);
                    }
                }
                if err_status >= 500 {
                    findings.push(finding(
                        "error-handling-5xx",
                        "Tratamento de Erros",
                        "API8 — Má Configuração",
                        "medium",
                        "JSON malformado provocou erro interno (HTTP 5xx)",
                        "Entradas malformadas deveriam retornar erro de cliente (HTTP 400 Bad Request), e não erro interno do servidor.",
                        format!("Envio de JSON malformado retornou HTTP {}", err_status),
                        "Trate erros de parsing de JSON no middleware e responda com HTTP 400 e mensagem genérica.",
                    ));
                }
            }
        }

        if leak_hits.is_empty() {
            findings.push(finding(
                "leaks-ok",
                "Vazamento de Dados",
                "API3 — Exposição Excessiva",
                "ok",
                "Nenhum stack trace ou segredo evidente detectado",
                "As respostas inspecionadas não expuseram erros internos de banco, stack traces ou chaves privadas.",
                format!("Corpo analisado ({} bytes).", base_body.len()),
                "Continue usando mensagens de erro genéricas e DTOs filtrados em produção.",
            ));
        } else {
            findings.push(finding(
                "leaks-found",
                "Vazamento de Dados",
                "API3 — Exposição Excessiva",
                "high",
                "Possível vazamento de detalhes internos ou segredos",
                "Foram encontrados indícios de stack trace, erro de banco de dados ou credencial na resposta.",
                mask_secrets(&leak_hits.join(" · "), env.as_ref()),
                "Desative modo debug em produção, registre stack traces apenas em logs internos e nunca retorne credenciais na API.",
            ));
        }
    }

    // 6. Rate Limiting (rajada leve e controlada de 15 chamadas)
    if config.check_rate_limit {
        let mut saw_429 = false;
        let mut saw_rl_header = false;
        let burst_count = 15u8;

        for _ in 0..burst_count {
            if let Ok(r) = client.get(&final_url).send().await {
                if r.status().as_u16() == 429 {
                    saw_429 = true;
                }
                for key in [
                    "x-ratelimit-limit",
                    "x-ratelimit-remaining",
                    "ratelimit-limit",
                    "retry-after",
                ] {
                    if r.headers().contains_key(key) {
                        saw_rl_header = true;
                    }
                }
                if saw_429 || saw_rl_header {
                    break;
                }
            }
        }

        if saw_429 || saw_rl_header {
            findings.push(finding(
                "rate-limit-ok",
                "Rate Limiting",
                "API4 — Consumo Irrestrito",
                "ok",
                "Indício de controle de taxa (Rate Limit) detectado",
                "A API sinalizou cabeçalhos de limite de requisições ou respondeu HTTP 429.",
                if saw_429 {
                    "HTTP 429 Too Many Requests recebido durante rajada controlada."
                } else {
                    "Cabeçalhos X-RateLimit / RateLimit encontrados."
                },
                "Verifique se os limites estão calibrados por IP e por usuário autenticado.",
            ));
        } else {
            findings.push(finding(
                "rate-limit-missing",
                "Rate Limiting",
                "API4 — Consumo Irrestrito",
                "medium",
                "Nenhum indício de Rate Limiting detectado",
                format!(
                    "Após {} requisições rápidas consecutivas, não houve HTTP 429 nem cabeçalhos de limite (X-RateLimit-* / Retry-After).",
                    burst_count
                ),
                format!("{} chamadas consecutivas sem sinalização de limite.", burst_count),
                "Implemente rate limiting no API Gateway, proxy reverso (Nginx/Cloudflare) ou middleware da aplicação.",
            ));
        }
    }

    // 7. Superfície Exposta & Métodos HTTP (não destrutivo)
    if config.check_surface {
        // Verifica método TRACE
        if let Ok(trace_resp) = client
            .request(Method::TRACE, &final_url)
            .send()
            .await
        {
            let st = trace_resp.status().as_u16();
            if (200..300).contains(&st) {
                findings.push(finding(
                    "method-trace",
                    "Superfície & Métodos",
                    "API8 — Má Configuração",
                    "medium",
                    "Método HTTP TRACE habilitado",
                    "O método TRACE ecoa a requisição recebida e pode facilitar ataques de roubo de cabeçalhos em cenários específicos.",
                    format!("TRACE {} retornou HTTP {}", masked_url, st),
                    "Desabilite o método HTTP TRACE no servidor web ou proxy reverso.",
                ));
            }
        }

        // Checa caminhos sensíveis comuns na origem (somente leitura)
        let sensitive_paths = ["/.env", "/.git/config", "/actuator/env", "/actuator/heapdump", "/debug/pprof/"];
        let mut exposed = Vec::new();
        for sp in sensitive_paths {
            let probe = format!("{}{}", origin, sp);
            if let Ok(r) = client.get(&probe).send().await {
                if r.status().as_u16() == 200 {
                    let ct = r
                        .headers()
                        .get(CONTENT_TYPE)
                        .and_then(|v| v.to_str().ok())
                        .unwrap_or("")
                        .to_lowercase();
                    // Ignora SPAs que devolvem index.html com 200 para qualquer rota
                    if !ct.contains("text/html") {
                        exposed.push(sp.to_string());
                    }
                }
            }
        }

        if exposed.is_empty() {
            findings.push(finding(
                "surface-ok",
                "Superfície & Métodos",
                "API9 — Gestão de Inventário",
                "ok",
                "Rotas sensíveis comuns não estão expostas",
                "Verificações somente leitura para /.env, /.git/config e endpoints de debug não retornaram exposição pública.",
                format!("Origem verificada: {}", origin),
                "Mantenha endpoints administrativos e arquivos de configuração fora do acesso público.",
            ));
        } else {
            findings.push(finding(
                "surface-exposed",
                "Superfície & Métodos",
                "API9 — Gestão de Inventário",
                "critical",
                "Arquivos ou rotas administrativas sensíveis expostas",
                "Caminhos críticos responderam HTTP 200 publicamente e podem expor credenciais ou estado interno do servidor.",
                format!("Rotas acessíveis: {}", exposed.join(", ")),
                "Bloqueie imediatamente acesso público a arquivos de configuração (.env/.git) e endpoints de diagnóstico (/actuator, /debug).",
            ));
        }
    }

    let (score, grade_label) = compute_security_score(&findings);
    let critical_count = findings.iter().filter(|f| f.severity == "critical").count();
    let high_count = findings.iter().filter(|f| f.severity == "high").count();
    let medium_count = findings.iter().filter(|f| f.severity == "medium").count();
    let low_count = findings.iter().filter(|f| f.severity == "low").count();
    let passed_checks = findings.iter().filter(|f| f.severity == "ok").count();

    // Ordena por severidade mais crítica primeiro
    let rank = |s: &str| match s {
        "critical" => 0,
        "high" => 1,
        "medium" => 2,
        "low" => 3,
        _ => 4,
    };
    findings.sort_by_key(|f| rank(&f.severity));

    Ok(SecurityAuditReport {
        id: Uuid::new_v4().to_string(),
        name: config.name,
        method: config.request.method.to_uppercase(),
        target_url: masked_url,
        score,
        grade_label,
        total_checks: findings.len(),
        passed_checks,
        critical_count,
        high_count,
        medium_count,
        low_count,
        duration_ms: started.elapsed().as_millis() as u64,
        timestamp: Utc::now().to_rfc3339(),
        findings,
    })
}

pub async fn run_multi_security_audit(
    targets: Vec<BatchSecurityTarget>,
    source_label: String,
    base_label: String,
    template_config: SecurityAuditConfig,
    env: Option<Environment>,
) -> Result<BatchSecuritySummary, String> {
    if targets.is_empty() {
        return Err("Selecione ao menos um endpoint para auditar.".to_string());
    }

    let started = Instant::now();
    let sem = Arc::new(Semaphore::new(6));

    // Marca qual índice é o primeiro de cada origem/domínio distinto, garantindo que
    // check_rate_limit e check_surface rodem 1 vez por domínio único no lote!
    let mut seen_origins = std::collections::HashSet::new();
    let target_list: Vec<(BatchSecurityTarget, bool)> = targets
        .into_iter()
        .take(40)
        .map(|t| {
            let resolved = resolve_template(t.url.trim(), env.as_ref());
            let with_scheme = if resolved.starts_with("http://") || resolved.starts_with("https://") {
                resolved
            } else {
                format!("https://{}", resolved)
            };
            let origin_key = url::Url::parse(&with_scheme)
                .map(|u| u.origin().ascii_serialization())
                .unwrap_or_else(|_| with_scheme.clone());
            let first_for_origin = seen_origins.insert(origin_key);
            (t, first_for_origin)
        })
        .collect();

    let tasks = target_list.into_iter().map(|(t, first_for_origin)| {
        let sem_clone = Arc::clone(&sem);
        let tpl = template_config.clone();
        let env_clone = env.clone();
        async move {
            let _permit = sem_clone.acquire_owned().await.ok()?;
            let mut req = tpl.request.clone();
            req.method = t.method.trim().to_uppercase();
            req.url = t.url.trim().to_string();
            if !t.body.trim().is_empty() {
                req.body_type = if t.body_type.trim().is_empty() {
                    "json".to_string()
                } else {
                    t.body_type
                };
                req.body = t.body;
            }

            let cfg = SecurityAuditConfig {
                name: if t.name.trim().is_empty() {
                    format!("{} {}", req.method, req.url)
                } else {
                    t.name
                },
                request: req,
                check_headers: tpl.check_headers,
                check_cors: tpl.check_cors,
                check_auth: tpl.check_auth,
                check_errors_leaks: tpl.check_errors_leaks,
                check_rate_limit: tpl.check_rate_limit && first_for_origin,
                check_surface: tpl.check_surface && first_for_origin,
                secondary_bearer_token: tpl.secondary_bearer_token.clone(),
            };

            run_security_audit(cfg, env_clone).await.ok()
        }
    });

    let mut reports: Vec<SecurityAuditReport> = join_all(tasks).await.into_iter().flatten().collect();

    if reports.is_empty() {
        return Err(
            "Não foi possível conectar a nenhum dos endpoints selecionados para auditar."
                .to_string(),
        );
    }

    // Ordena pelos endpoints mais críticos (menor nota primeiro)
    reports.sort_by_key(|r| (r.score, std::cmp::Reverse(r.critical_count), std::cmp::Reverse(r.high_count)));

    let sum_scores: u32 = reports.iter().map(|r| r.score as u32).sum();
    let avg_score = (sum_scores / reports.len() as u32) as u8;
    let grade_label = if avg_score >= 85 {
        "Excelente"
    } else if avg_score >= 65 {
        "Bom"
    } else if avg_score >= 40 {
        "Atenção"
    } else {
        "Crítico"
    }
    .to_string();

    let critical_total = reports.iter().map(|r| r.critical_count).sum();
    let high_total = reports.iter().map(|r| r.high_count).sum();
    let medium_total = reports.iter().map(|r| r.medium_count).sum();
    let low_total = reports.iter().map(|r| r.low_count).sum();
    let passed_total = reports.iter().map(|r| r.passed_checks).sum();

    Ok(BatchSecuritySummary {
        base_url: if base_label.trim().is_empty() {
            format!("{} endpoints selecionados", reports.len())
        } else {
            base_label
        },
        source_label,
        average_score: avg_score,
        grade_label,
        total_endpoints: reports.len(),
        critical_total,
        high_total,
        medium_total,
        low_total,
        passed_total,
        duration_ms: started.elapsed().as_millis() as u64,
        timestamp: Utc::now().to_rfc3339(),
        reports,
    })
}

pub async fn run_batch_security_audit(
    raw_base_url: String,
    template_config: SecurityAuditConfig,
    env: Option<Environment>,
) -> Result<BatchSecuritySummary, String> {
    let discovered = discover_endpoints(&raw_base_url, env.as_ref()).await?;
    if discovered.endpoints.is_empty() {
        return Err(discovered.note);
    }

    let targets: Vec<BatchSecurityTarget> = discovered
        .endpoints
        .into_iter()
        .map(|ep| {
            let has_body = ep.sample_body.is_some()
                && matches!(ep.method.as_str(), "POST" | "PUT" | "PATCH");
            BatchSecurityTarget {
                name: format!("{} {}", ep.method, ep.path),
                method: ep.method,
                url: format!("{}{}", discovered.base_url.trim_end_matches('/'), ep.path),
                body_type: if has_body { "json".to_string() } else { "none".to_string() },
                body: if has_body {
                    ep.sample_body.unwrap_or_default()
                } else {
                    String::new()
                },
            }
        })
        .collect();

    run_multi_security_audit(
        targets,
        discovered.source_label,
        discovered.base_url,
        template_config,
        env,
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_score_calculation() {
        let items = vec![
            finding("1", "CORS", "API8", "high", "t", "d", "e", "r"),
            finding("2", "Headers", "API8", "medium", "t", "d", "e", "r"),
            finding("3", "TLS", "API8", "ok", "t", "d", "e", "r"),
        ];
        let (score, label) = compute_security_score(&items);
        assert_eq!(score, 77);
        assert_eq!(label, "Bom");
    }

    #[test]
    fn test_sensitive_pattern_detection() {
        let hits = detect_sensitive_patterns("Error: SQLSTATE[42601] syntax error at or near");
        assert!(!hits.is_empty());
        let clean = detect_sensitive_patterns("{\"status\":\"ok\",\"items\":[1,2,3]}");
        assert!(clean.is_empty());
    }
}
