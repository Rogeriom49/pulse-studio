use crate::models::{
    ApiRequestConfig, ApiResponseResult, AssertionResult, AssertionRule, AuthConfig, Environment,
    KeyValue,
};
use base64::Engine;
use chrono::Utc;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue, AUTHORIZATION, CONTENT_TYPE};
use reqwest::{Certificate, Client, ClientBuilder, Identity, Method, RequestBuilder};
use serde_json::Value;
use std::str::FromStr;
use std::time::{Duration, Instant};

/// Constrói um reqwest::Client aplicando certificado digital (mTLS), CA customizada e opções TLS do ambiente.
pub fn apply_tls_config(
    mut builder: ClientBuilder,
    env: Option<&Environment>,
) -> Result<ClientBuilder, String> {
    let Some(environment) = env else {
        return Ok(builder);
    };
    let tls = &environment.tls;
    if !tls.enabled {
        return Ok(builder);
    }

    let pfx_trimmed = tls.pfx_base64.trim();
    let cert_trimmed = tls.cert_pem.trim();
    let key_trimmed = tls.key_pem.trim();

    if !pfx_trimmed.is_empty() {
        let pfx_der = base64::engine::general_purpose::STANDARD
            .decode(pfx_trimmed.as_bytes())
            .map_err(|_| "Arquivo .pfx/.p12 inválido (falha ao decodificar Base64).".to_string())?;
        let identity = Identity::from_pkcs12_der(&pfx_der, &tls.pfx_password).map_err(|e| {
            format!(
                "Não foi possível abrir o certificado .pfx/.p12 (verifique a senha informada): {}",
                e
            )
        })?;
        builder = builder.use_native_tls().identity(identity);
    } else if !cert_trimmed.is_empty() || !key_trimmed.is_empty() {
        if cert_trimmed.is_empty() {
            return Err("Certificado público (.crt/.pem) ausente na configuração TLS do ambiente.".to_string());
        }
        let has_embedded_key = cert_trimmed.contains("PRIVATE KEY-----");
        if key_trimmed.is_empty() && !has_embedded_key {
            return Err("Chave privada (.key/.pem) ausente na configuração TLS do ambiente.".to_string());
        }

        let combined_pem = if key_trimmed.is_empty() {
            cert_trimmed.to_string()
        } else {
            format!("{}\n{}\n", cert_trimmed, key_trimmed)
        };

        let identity = Identity::from_pem(combined_pem.as_bytes()).map_err(|e| {
            format!(
                "Certificado ou chave privada inválidos (use formato PEM sem senha): {}",
                e
            )
        })?;
        builder = builder.use_rustls_tls().identity(identity);
    }

    let ca_trimmed = tls.ca_pem.trim();
    if !ca_trimmed.is_empty() {
        let ca_cert = Certificate::from_pem(ca_trimmed.as_bytes()).map_err(|e| {
            format!(
                "Certificado CA raiz inválido (verifique se está em formato PEM): {}",
                e
            )
        })?;
        builder = builder.add_root_certificate(ca_cert);
    }

    if tls.accept_invalid_certs {
        builder = builder.danger_accept_invalid_certs(true);
    }

    Ok(builder)
}

/// Substitui placeholders {{chave}} pelas variáveis habilitadas do ambiente ativo.
pub fn resolve_template(input: &str, env: Option<&Environment>) -> String {
    let Some(environment) = env else {
        return input.to_string();
    };

    let mut output = input.to_string();
    for var in &environment.variables {
        if var.enabled && !var.key.trim().is_empty() {
            let token = format!("{{{{{}}}}}", var.key.trim());
            output = output.replace(&token, &var.value);
        }
    }
    output
}

/// Mascara valores de variáveis marcadas como secretas para exibição segura em histórico/logs.
pub fn mask_secrets(input: &str, env: Option<&Environment>) -> String {
    let Some(environment) = env else {
        return input.to_string();
    };

    let mut output = input.to_string();
    for var in &environment.variables {
        if var.enabled && var.is_secret && !var.value.is_empty() {
            output = output.replace(&var.value, "••••••••");
        }
    }
    output
}

pub fn classify_reqwest_error(err: &reqwest::Error) -> (String, String) {
    let raw = err.to_string();
    if err.is_timeout() {
        return (
            "Tempo limite excedido (timeout)".to_string(),
            "O servidor demorou mais do que o limite configurado para responder. Tente aumentar o timeout ou verifique lentidão no destino.".to_string(),
        );
    }
    if err.is_connect() {
        if raw.to_lowercase().contains("dns") || raw.to_lowercase().contains("resolve") {
            return (
                "Falha de resolução DNS".to_string(),
                "Não foi possível encontrar o domínio informado. Confira se a URL está correta e se há conexão com a rede.".to_string(),
            );
        }
        return (
            "Conexão recusada ou inacessível".to_string(),
            "O serviço de destino não aceitou a conexão. Verifique se o servidor/porta está ativo ou se há bloqueio de firewall.".to_string(),
        );
    }
    if raw.to_lowercase().contains("tls") || raw.to_lowercase().contains("certificate") {
        return (
            "Erro de certificado TLS/SSL".to_string(),
            "O certificado HTTPS do destino parece inválido, expirado ou autoassinado.".to_string(),
        );
    }
    if err.is_builder() {
        return (
            "Configuração inválida da requisição".to_string(),
            "Verifique se a URL inclui http:// ou https:// e se os cabeçalhos possuem nomes válidos.".to_string(),
        );
    }
    (
        raw,
        "Ocorreu um erro de rede ao comunicar com o destino. Verifique a URL e tente novamente.".to_string(),
    )
}

pub fn build_request(
    client: &Client,
    config: &ApiRequestConfig,
    env: Option<&Environment>,
) -> Result<(RequestBuilder, String, String), String> {
    let method_str = config.method.trim().to_uppercase();
    let method = Method::from_str(&method_str)
        .map_err(|_| format!("Método HTTP inválido: '{}'", config.method))?;

    let mut resolved_url = resolve_template(config.url.trim(), env);
    if resolved_url.is_empty() {
        return Err("Informe uma URL antes de executar o teste.".to_string());
    }
    if !resolved_url.starts_with("http://") && !resolved_url.starts_with("https://") {
        resolved_url = format!("https://{}", resolved_url);
    }

    let mut parsed_url = url::Url::parse(&resolved_url)
        .map_err(|e| format!("URL inválida ('{}'): {}", resolved_url, e))?;

    let has_query_params = config
        .params
        .iter()
        .any(|p| p.enabled && !p.key.trim().is_empty())
        || matches!(
            &config.auth,
            AuthConfig::ApiKey { key, location, .. } if location == "query" && !key.trim().is_empty()
        );

    if has_query_params {
        let mut pairs = parsed_url.query_pairs_mut();
        for p in &config.params {
            if p.enabled && !p.key.trim().is_empty() {
                let k = resolve_template(p.key.trim(), env);
                let v = resolve_template(&p.value, env);
                pairs.append_pair(&k, &v);
            }
        }
        if let AuthConfig::ApiKey {
            key,
            value,
            location,
        } = &config.auth
        {
            if location == "query" && !key.trim().is_empty() {
                let k = resolve_template(key.trim(), env);
                let v = resolve_template(value, env);
                pairs.append_pair(&k, &v);
            }
        }
    }

    let final_url = parsed_url.to_string();
    let masked_url = mask_secrets(&final_url, env);

    let mut headers = HeaderMap::new();
    for h in &config.headers {
        if h.enabled && !h.key.trim().is_empty() {
            let key_resolved = resolve_template(h.key.trim(), env);
            let val_resolved = resolve_template(&h.value, env);
            let name = HeaderName::from_str(&key_resolved)
                .map_err(|_| format!("Nome de cabeçalho inválido: '{}'", key_resolved))?;
            let val = HeaderValue::from_str(&val_resolved)
                .map_err(|_| format!("Valor de cabeçalho inválido em '{}'", key_resolved))?;
            headers.insert(name, val);
        }
    }

    match &config.auth {
        AuthConfig::None => {}
        AuthConfig::Bearer { token } => {
            let resolved_token = resolve_template(token.trim(), env);
            if !resolved_token.is_empty() {
                let val = HeaderValue::from_str(&format!("Bearer {}", resolved_token))
                    .map_err(|_| "Token Bearer contém caracteres inválidos.".to_string())?;
                headers.insert(AUTHORIZATION, val);
            }
        }
        AuthConfig::Basic { username, password } => {
            let user = resolve_template(username, env);
            let pass = resolve_template(password, env);
            let encoded = base64::engine::general_purpose::STANDARD
                .encode(format!("{}:{}", user, pass));
            let val = HeaderValue::from_str(&format!("Basic {}", encoded))
                .map_err(|_| "Credenciais Basic Auth inválidas.".to_string())?;
            headers.insert(AUTHORIZATION, val);
        }
        AuthConfig::ApiKey {
            key,
            value,
            location,
        } => {
            if location != "query" && !key.trim().is_empty() {
                let k = resolve_template(key.trim(), env);
                let v = resolve_template(value, env);
                let name = HeaderName::from_str(&k)
                    .map_err(|_| format!("Nome de cabeçalho da API Key inválido: '{}'", k))?;
                let val = HeaderValue::from_str(&v)
                    .map_err(|_| "Valor da API Key contém caracteres inválidos.".to_string())?;
                headers.insert(name, val);
            }
        }
    }

    let mut builder = client
        .request(method.clone(), &final_url)
        .timeout(Duration::from_millis(config.timeout_ms.clamp(500, 120_000)));

    let resolved_body = resolve_template(&config.body, env);
    let can_have_body = !matches!(method, Method::GET | Method::HEAD);

    if can_have_body && config.body_type != "none" && !resolved_body.is_empty() {
        match config.body_type.as_str() {
            "json" => {
                if !headers.contains_key(CONTENT_TYPE) {
                    headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
                }
                builder = builder.body(resolved_body);
            }
            "form" => {
                if !headers.contains_key(CONTENT_TYPE) {
                    headers.insert(
                        CONTENT_TYPE,
                        HeaderValue::from_static("application/x-www-form-urlencoded"),
                    );
                }
                builder = builder.body(resolved_body);
            }
            _ => {
                if !headers.contains_key(CONTENT_TYPE) {
                    headers.insert(CONTENT_TYPE, HeaderValue::from_static("text/plain; charset=utf-8"));
                }
                builder = builder.body(resolved_body);
            }
        }
    }

    builder = builder.headers(headers);
    Ok((builder, final_url, masked_url))
}

pub async fn execute_single_request(
    config: &ApiRequestConfig,
    env: Option<&Environment>,
) -> ApiResponseResult {
    let timestamp = Utc::now().to_rfc3339();
    let client_builder = match apply_tls_config(
        Client::builder().user_agent("Pulse-API-Tester/0.2"),
        env,
    ) {
        Ok(b) => b,
        Err(msg) => {
            return ApiResponseResult {
                request_id: config.id.clone(),
                method: config.method.to_uppercase(),
                resolved_url: config.url.clone(),
                status: None,
                status_text: "Erro de certificado TLS".to_string(),
                duration_ms: 0,
                size_bytes: 0,
                headers: vec![],
                body: String::new(),
                is_json: false,
                assertions: vec![],
                all_assertions_passed: false,
                error: Some(msg.clone()),
                friendly_hint: Some(msg),
                timestamp,
            };
        }
    };

    let client = match client_builder.build() {
        Ok(c) => c,
        Err(e) => {
            return ApiResponseResult {
                request_id: config.id.clone(),
                method: config.method.to_uppercase(),
                resolved_url: config.url.clone(),
                status: None,
                status_text: "Erro interno".to_string(),
                duration_ms: 0,
                size_bytes: 0,
                headers: vec![],
                body: String::new(),
                is_json: false,
                assertions: vec![],
                all_assertions_passed: false,
                error: Some(e.to_string()),
                friendly_hint: Some("Falha ao inicializar cliente HTTP local.".to_string()),
                timestamp,
            };
        }
    };

    let (builder, _final_url, masked_url) = match build_request(&client, config, env) {
        Ok(res) => res,
        Err(msg) => {
            return ApiResponseResult {
                request_id: config.id.clone(),
                method: config.method.to_uppercase(),
                resolved_url: config.url.clone(),
                status: None,
                status_text: "Configuração inválida".to_string(),
                duration_ms: 0,
                size_bytes: 0,
                headers: vec![],
                body: String::new(),
                is_json: false,
                assertions: vec![],
                all_assertions_passed: false,
                error: Some(msg.clone()),
                friendly_hint: Some(msg),
                timestamp,
            };
        }
    };

    let started = Instant::now();
    match builder.send().await {
        Ok(resp) => {
            let status_code = resp.status().as_u16();
            let status_text = format!(
                "{} {}",
                status_code,
                resp.status().canonical_reason().unwrap_or("")
            )
            .trim()
            .to_string();

            let resp_headers: Vec<KeyValue> = resp
                .headers()
                .iter()
                .map(|(k, v)| {
                    let key_str = k.to_string();
                    let raw_val = v.to_str().unwrap_or("<binário>").to_string();
                    let safe_val = if key_str.eq_ignore_ascii_case("set-cookie") {
                        mask_secrets(&raw_val, env)
                    } else {
                        mask_secrets(&raw_val, env)
                    };
                    KeyValue {
                        key: key_str,
                        value: safe_val,
                        enabled: true,
                    }
                })
                .collect();

            let bytes = resp.bytes().await.unwrap_or_default();
            let duration_ms = started.elapsed().as_millis() as u64;
            let size_bytes = bytes.len();
            let raw_body = String::from_utf8_lossy(&bytes).to_string();

            let parsed_json: Option<Value> = serde_json::from_str(&raw_body).ok();
            let is_json = parsed_json.is_some();
            let pretty_body = match &parsed_json {
                Some(v) => serde_json::to_string_pretty(v).unwrap_or(raw_body.clone()),
                None => raw_body.clone(),
            };

            let assertions = evaluate_assertions(
                &config.assertions,
                status_code,
                duration_ms,
                &raw_body,
                parsed_json.as_ref(),
                &resp_headers,
                env,
            );
            let all_assertions_passed = assertions.iter().all(|a| a.passed);

            let friendly_hint = if (200..300).contains(&status_code) {
                Some("Resposta recebida com sucesso.".to_string())
            } else if (400..500).contains(&status_code) {
                Some("O servidor indicou erro na requisição (4xx). Confira parâmetros, corpo ou autenticação.".to_string())
            } else if status_code >= 500 {
                Some("O servidor de destino apresentou erro interno (5xx). Verifique os logs da API.".to_string())
            } else {
                None
            };

            ApiResponseResult {
                request_id: config.id.clone(),
                method: config.method.to_uppercase(),
                resolved_url: masked_url,
                status: Some(status_code),
                status_text,
                duration_ms,
                size_bytes,
                headers: resp_headers,
                body: pretty_body,
                is_json,
                assertions,
                all_assertions_passed,
                error: None,
                friendly_hint,
                timestamp,
            }
        }
        Err(err) => {
            let duration_ms = started.elapsed().as_millis() as u64;
            let (err_msg, hint) = classify_reqwest_error(&err);
            ApiResponseResult {
                request_id: config.id.clone(),
                method: config.method.to_uppercase(),
                resolved_url: masked_url,
                status: None,
                status_text: "Sem resposta".to_string(),
                duration_ms,
                size_bytes: 0,
                headers: vec![],
                body: String::new(),
                is_json: false,
                assertions: vec![],
                all_assertions_passed: false,
                error: Some(err_msg),
                friendly_hint: Some(hint),
                timestamp,
            }
        }
    }
}

pub fn lookup_json_path<'a>(root: &'a Value, path: &str) -> Option<&'a Value> {
    let clean = path.trim().trim_start_matches("$.").trim_start_matches('$');
    if clean.is_empty() {
        return Some(root);
    }
    let mut current = root;
    for part in clean.split('.') {
        if part.is_empty() {
            continue;
        }
        if let Ok(idx) = part.parse::<usize>() {
            current = current.get(idx)?;
        } else {
            current = current.get(part)?;
        }
    }
    Some(current)
}

fn value_to_plain_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".to_string(),
        other => other.to_string(),
    }
}

pub fn evaluate_assertions(
    rules: &[AssertionRule],
    status: u16,
    duration_ms: u64,
    raw_body: &str,
    parsed_json: Option<&Value>,
    headers: &[KeyValue],
    env: Option<&Environment>,
) -> Vec<AssertionResult> {
    let mut results = Vec::new();
    for rule in rules {
        if !rule.enabled {
            continue;
        }
        let expected = resolve_template(rule.expected.trim(), env);
        let field = rule.field.as_deref().unwrap_or("").trim();

        let (passed, actual, description) = match rule.target.as_str() {
            "status" => {
                let actual_str = status.to_string();
                let (ok, desc) = match rule.operator.as_str() {
                    "is_2xx" => (
                        (200..300).contains(&status),
                        "Status HTTP deve ser sucesso (2xx)".to_string(),
                    ),
                    "not_equals" => (
                        actual_str != expected,
                        format!("Status HTTP diferente de {}", expected),
                    ),
                    _ => (
                        actual_str == expected,
                        format!("Status HTTP igual a {}", expected),
                    ),
                };
                (ok, actual_str, desc)
            }
            "response_time_ms" => {
                let limit = expected.parse::<u64>().unwrap_or(1000);
                let ok = duration_ms < limit;
                (
                    ok,
                    format!("{} ms", duration_ms),
                    format!("Tempo de resposta menor que {} ms", limit),
                )
            }
            "body_contains" => {
                let ok = raw_body.contains(&expected);
                let actual_str = if ok {
                    "Texto encontrado no corpo".to_string()
                } else {
                    "Texto não encontrado".to_string()
                };
                (
                    ok,
                    actual_str,
                    format!("Corpo contém \"{}\"", expected),
                )
            }
            "json_path" => {
                let found = parsed_json.and_then(|v| lookup_json_path(v, field));
                match rule.operator.as_str() {
                    "exists" => (
                        found.is_some(),
                        found.map(value_to_plain_string).unwrap_or_else(|| "ausente".to_string()),
                        format!("Campo JSON '{}' deve existir", field),
                    ),
                    "contains" => {
                        let actual_str = found
                            .map(value_to_plain_string)
                            .unwrap_or_else(|| "ausente".to_string());
                        let ok = found
                            .map(|v| value_to_plain_string(v).contains(&expected))
                            .unwrap_or(false);
                        (
                            ok,
                            actual_str,
                            format!("Campo JSON '{}' contém \"{}\"", field, expected),
                        )
                    }
                    _ => {
                        let actual_str = found
                            .map(value_to_plain_string)
                            .unwrap_or_else(|| "ausente".to_string());
                        let ok = found
                            .map(|v| value_to_plain_string(v) == expected)
                            .unwrap_or(false);
                        (
                            ok,
                            actual_str,
                            format!("Campo JSON '{}' igual a \"{}\"", field, expected),
                        )
                    }
                }
            }
            "header" => {
                let found = headers
                    .iter()
                    .find(|h| h.key.eq_ignore_ascii_case(field))
                    .map(|h| h.value.clone());
                match rule.operator.as_str() {
                    "exists" => (
                        found.is_some(),
                        found.unwrap_or_else(|| "ausente".to_string()),
                        format!("Cabeçalho '{}' deve existir", field),
                    ),
                    "contains" => {
                        let ok = found
                            .as_ref()
                            .map(|v| v.to_lowercase().contains(&expected.to_lowercase()))
                            .unwrap_or(false);
                        (
                            ok,
                            found.unwrap_or_else(|| "ausente".to_string()),
                            format!("Cabeçalho '{}' contém \"{}\"", field, expected),
                        )
                    }
                    _ => {
                        let ok = found.as_deref() == Some(expected.as_str());
                        (
                            ok,
                            found.unwrap_or_else(|| "ausente".to_string()),
                            format!("Cabeçalho '{}' igual a \"{}\"", field, expected),
                        )
                    }
                }
            }
            _ => (false, "desconhecido".to_string(), "Regra não reconhecida".to_string()),
        };

        results.push(AssertionResult {
            rule_id: rule.id.clone(),
            description,
            passed,
            actual,
            expected: if rule.operator == "is_2xx" {
                "200–299".to_string()
            } else if rule.operator == "exists" {
                "presente".to_string()
            } else {
                expected
            },
        });
    }
    results
}

pub fn build_curl_command(config: &ApiRequestConfig, env: Option<&Environment>) -> String {
    let mut parts = vec![format!("curl -X {}", config.method.to_uppercase())];
    let mut url = resolve_template(config.url.trim(), env);
    if !url.starts_with("http://") && !url.starts_with("https://") && !url.is_empty() {
        url = format!("https://{}", url);
    }
    let query_items: Vec<String> = config
        .params
        .iter()
        .filter(|p| p.enabled && !p.key.trim().is_empty())
        .map(|p| {
            format!(
                "{}={}",
                resolve_template(p.key.trim(), env),
                resolve_template(&p.value, env)
            )
        })
        .collect();
    if !query_items.is_empty() {
        let sep = if url.contains('?') { "&" } else { "?" };
        url = format!("{}{}{}", url, sep, query_items.join("&"));
    }

    parts.push(format!("\"{}\"", mask_secrets(&url, env)));

    for h in &config.headers {
        if h.enabled && !h.key.trim().is_empty() {
            let k = resolve_template(h.key.trim(), env);
            let v = mask_secrets(&resolve_template(&h.value, env), env);
            parts.push(format!("-H \"{}: {}\"", k, v));
        }
    }

    match &config.auth {
        AuthConfig::Bearer { token } if !token.trim().is_empty() => {
            parts.push("-H \"Authorization: Bearer ••••••••\"".to_string());
        }
        AuthConfig::Basic { username, .. } if !username.trim().is_empty() => {
            parts.push(format!("-u \"{}:••••••••\"", username));
        }
        AuthConfig::ApiKey { key, location, .. } if location != "query" && !key.trim().is_empty() => {
            parts.push(format!("-H \"{}: ••••••••\"", key));
        }
        _ => {}
    }

    if config.body_type != "none" && !config.body.trim().is_empty() {
        let safe_body = mask_secrets(&resolve_template(&config.body, env), env).replace('"', "\\\"");
        parts.push(format!("-d \"{}\"", safe_body));
    }

    if let Some(environment) = env {
        if environment.tls.enabled {
            if !environment.tls.pfx_base64.trim().is_empty() {
                let pfx_name = if environment.tls.pfx_filename.trim().is_empty() {
                    "certificado.pfx"
                } else {
                    environment.tls.pfx_filename.trim()
                };
                parts.push(format!("--cert-type P12 --cert \"{}:••••••••\"", pfx_name));
            } else {
                if !environment.tls.cert_pem.trim().is_empty() {
                    let cert_name = if environment.tls.cert_filename.trim().is_empty() {
                        "certificado.pem"
                    } else {
                        environment.tls.cert_filename.trim()
                    };
                    parts.push(format!("--cert \"{}\"", cert_name));
                }
                if !environment.tls.key_pem.trim().is_empty() {
                    let key_name = if environment.tls.key_filename.trim().is_empty() {
                        "chave-privada.key"
                    } else {
                        environment.tls.key_filename.trim()
                    };
                    parts.push(format!("--key \"{}\"", key_name));
                }
            }
            if !environment.tls.ca_pem.trim().is_empty() {
                let ca_name = if environment.tls.ca_filename.trim().is_empty() {
                    "ca-raiz.pem"
                } else {
                    environment.tls.ca_filename.trim()
                };
                parts.push(format!("--cacert \"{}\"", ca_name));
            }
            if environment.tls.accept_invalid_certs {
                parts.push("-k".to_string());
            }
        }
    }

    parts.join(" \\\n  ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::EnvVariable;

    #[test]
    fn test_template_and_secret_masking() {
        let env = Environment {
            id: "dev".into(),
            name: "Dev".into(),
            variables: vec![
                EnvVariable {
                    key: "base_url".into(),
                    value: "https://api.exemplo.dev".into(),
                    is_secret: false,
                    enabled: true,
                },
                EnvVariable {
                    key: "token".into(),
                    value: "segredo-123".into(),
                    is_secret: true,
                    enabled: true,
                },
            ],
            tls: crate::models::TlsConfig::default(),
        };

        let resolved = resolve_template("{{base_url}}/users?key={{token}}", Some(&env));
        assert_eq!(resolved, "https://api.exemplo.dev/users?key=segredo-123");
        let masked = mask_secrets(&resolved, Some(&env));
        assert_eq!(masked, "https://api.exemplo.dev/users?key=••••••••");
    }

    #[test]
    fn test_assertions_evaluation() {
        let json: Value = serde_json::json!({ "data": { "status": "ok" }, "items": [10, 20] });
        let rules = vec![
            AssertionRule {
                id: "1".into(),
                target: "status".into(),
                field: None,
                operator: "is_2xx".into(),
                expected: "".into(),
                enabled: true,
            },
            AssertionRule {
                id: "2".into(),
                target: "json_path".into(),
                field: Some("data.status".into()),
                operator: "equals".into(),
                expected: "ok".into(),
                enabled: true,
            },
            AssertionRule {
                id: "3".into(),
                target: "response_time_ms".into(),
                field: None,
                operator: "less_than".into(),
                expected: "500".into(),
                enabled: true,
            },
        ];

        let results = evaluate_assertions(&rules, 200, 145, "{\"data\":{\"status\":\"ok\"}}", Some(&json), &[], None);
        assert_eq!(results.len(), 3);
        assert!(results.iter().all(|r| r.passed));
    }

    #[test]
    fn test_tls_validation_and_curl_flags() {
        let mut env = Environment {
            id: "mtls".into(),
            name: "Banco Sandbox".into(),
            variables: vec![],
            tls: crate::models::TlsConfig {
                enabled: true,
                cert_filename: "cliente.crt".into(),
                cert_pem: "-----BEGIN CERTIFICATE-----\nFAKE\n-----END CERTIFICATE-----".into(),
                key_filename: String::new(),
                key_pem: String::new(),
                pfx_filename: String::new(),
                pfx_base64: String::new(),
                pfx_password: String::new(),
                ca_filename: String::new(),
                ca_pem: String::new(),
                accept_invalid_certs: false,
            },
        };

        // Sem chave privada deve retornar erro claro
        let err = apply_tls_config(Client::builder(), Some(&env)).unwrap_err();
        assert!(err.contains("Chave privada"));

        env.tls.key_filename = "cliente.key".into();
        env.tls.key_pem = "-----BEGIN PRIVATE KEY-----\nFAKE\n-----END PRIVATE KEY-----".into();

        let req = ApiRequestConfig {
            id: "1".into(),
            name: "Pix".into(),
            collection: "Banco".into(),
            method: "GET".into(),
            url: "https://api.banco.test/pix".into(),
            headers: vec![],
            params: vec![],
            auth: AuthConfig::None,
            body_type: "none".into(),
            body: String::new(),
            timeout_ms: 5000,
            assertions: vec![],
        };

        let curl = build_curl_command(&req, Some(&env));
        assert!(curl.contains("--cert \"cliente.crt\""));
        assert!(curl.contains("--key \"cliente.key\""));
    }
}
