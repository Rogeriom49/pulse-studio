use crate::discovery::parse_openapi_json;
use crate::models::{ApiRequestConfig, AssertionRule, AuthConfig, KeyValue};
use serde_json::Value;
use uuid::Uuid;

fn new_id(prefix: &str) -> String {
    format!("{}-{}", prefix, &Uuid::new_v4().to_string()[..8])
}

fn default_2xx_assertion() -> AssertionRule {
    AssertionRule {
        id: new_id("as"),
        target: "status".to_string(),
        field: None,
        operator: "is_2xx".to_string(),
        expected: String::new(),
        enabled: true,
    }
}

/// Tokeniza uma linha de comando estilo shell/cURL respeitando aspas simples, duplas e escapes.
fn shell_tokenize(input: &str) -> Vec<String> {
    let cleaned = input.replace("\\\r\n", " ").replace("\\\n", " ");
    let mut tokens = Vec::new();
    let mut cur = String::new();
    let mut in_single = false;
    let mut in_double = false;
    let mut escaped = false;

    for ch in cleaned.chars() {
        if escaped {
            cur.push(ch);
            escaped = false;
            continue;
        }
        if ch == '\\' && !in_single {
            escaped = true;
            continue;
        }
        if ch == '\'' && !in_double {
            in_single = !in_single;
            continue;
        }
        if ch == '"' && !in_single {
            in_double = !in_double;
            continue;
        }
        if ch.is_whitespace() && !in_single && !in_double {
            if !cur.is_empty() {
                tokens.push(std::mem::take(&mut cur));
            }
            continue;
        }
        cur.push(ch);
    }
    if !cur.is_empty() {
        tokens.push(cur);
    }
    tokens
}

pub fn parse_curl_to_request(
    raw_curl: &str,
    collection_name: &str,
) -> Result<ApiRequestConfig, String> {
    let tokens = shell_tokenize(raw_curl.trim());
    if tokens.is_empty() {
        return Err("Cole um comando cURL válido.".to_string());
    }

    let mut method: Option<String> = None;
    let mut url = String::new();
    let mut headers: Vec<KeyValue> = Vec::new();
    let mut auth = AuthConfig::None;
    let mut body = String::new();
    let mut body_type = "none".to_string();

    let mut i = 0;
    while i < tokens.len() {
        let tok = tokens[i].as_str();
        if i == 0 && tok.eq_ignore_ascii_case("curl") {
            i += 1;
            continue;
        }

        match tok {
            "-X" | "--request" => {
                if let Some(m) = tokens.get(i + 1) {
                    method = Some(m.to_uppercase());
                    i += 2;
                    continue;
                }
            }
            "-H" | "--header" => {
                if let Some(h) = tokens.get(i + 1) {
                    if let Some((k, v)) = h.split_once(':') {
                        let key = k.trim().to_string();
                        let val = v.trim().to_string();
                        if key.eq_ignore_ascii_case("authorization") {
                            if let Some(tok_str) = val.strip_prefix("Bearer ").or_else(|| val.strip_prefix("bearer ")) {
                                auth = AuthConfig::Bearer {
                                    token: tok_str.trim().to_string(),
                                };
                            } else {
                                headers.push(KeyValue { key, value: val, enabled: true });
                            }
                        } else {
                            headers.push(KeyValue { key, value: val, enabled: true });
                        }
                    }
                    i += 2;
                    continue;
                }
            }
            "-d" | "--data" | "--data-raw" | "--data-binary" | "--data-urlencode" => {
                if let Some(d) = tokens.get(i + 1) {
                    if !body.is_empty() {
                        body.push('&');
                    }
                    body.push_str(d);
                    let trimmed = body.trim();
                    body_type = if trimmed.starts_with('{') || trimmed.starts_with('[') {
                        "json".to_string()
                    } else if tok == "--data-urlencode" {
                        "form".to_string()
                    } else {
                        "text".to_string()
                    };
                    if method.is_none() {
                        method = Some("POST".to_string());
                    }
                    i += 2;
                    continue;
                }
            }
            "-u" | "--user" => {
                if let Some(u) = tokens.get(i + 1) {
                    let (user, pass) = u.split_once(':').unwrap_or((u.as_str(), ""));
                    auth = AuthConfig::Basic {
                        username: user.to_string(),
                        password: pass.to_string(),
                    };
                    i += 2;
                    continue;
                }
            }
            "--url" => {
                if let Some(u) = tokens.get(i + 1) {
                    url = u.clone();
                    i += 2;
                    continue;
                }
            }
            other if !other.starts_with('-') && url.is_empty() => {
                url = other.to_string();
            }
            _ => {}
        }
        i += 1;
    }

    if url.is_empty() {
        return Err("Nenhuma URL encontrada no comando cURL.".to_string());
    }

    let final_method = method.unwrap_or_else(|| "GET".to_string());
    let name = url::Url::parse(&url)
        .ok()
        .map(|u| {
            let p = u.path().trim_matches('/');
            if p.is_empty() {
                format!("{} {}", final_method, u.host_str().unwrap_or("API"))
            } else {
                format!("{} /{}", final_method, p)
            }
        })
        .unwrap_or_else(|| format!("{} {}", final_method, url));

    if body_type == "json" {
        if let Ok(v) = serde_json::from_str::<Value>(&body) {
            if let Ok(pretty) = serde_json::to_string_pretty(&v) {
                body = pretty;
            }
        }
    }

    Ok(ApiRequestConfig {
        id: new_id("req"),
        name,
        collection: if collection_name.trim().is_empty() {
            "Importado (cURL)".to_string()
        } else {
            collection_name.trim().to_string()
        },
        method: final_method,
        url,
        headers,
        params: vec![],
        auth,
        body_type,
        body,
        timeout_ms: 15000,
        assertions: vec![default_2xx_assertion()],
    })
}

fn collect_postman_items(
    items: &[Value],
    collection_name: &str,
    out: &mut Vec<ApiRequestConfig>,
) {
    for item in items {
        if let Some(sub_items) = item.get("item").and_then(|v| v.as_array()) {
            let sub_name = item
                .get("name")
                .and_then(|v| v.as_str())
                .map(|s| format!("{} / {}", collection_name, s))
                .unwrap_or_else(|| collection_name.to_string());
            collect_postman_items(sub_items, &sub_name, out);
            continue;
        }

        let Some(req) = item.get("request") else {
            continue;
        };
        let name = item
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("Requisição importada")
            .to_string();

        let method = req
            .get("method")
            .and_then(|v| v.as_str())
            .unwrap_or("GET")
            .to_uppercase();

        let url = match req.get("url") {
            Some(Value::String(s)) => s.clone(),
            Some(Value::Object(obj)) => obj
                .get("raw")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            _ => String::new(),
        };

        if url.is_empty() {
            continue;
        }

        let headers: Vec<KeyValue> = req
            .get("header")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|h| {
                        let key = h.get("key")?.as_str()?.to_string();
                        let value = h.get("value").and_then(|v| v.as_str()).unwrap_or("").to_string();
                        let disabled = h.get("disabled").and_then(|v| v.as_bool()).unwrap_or(false);
                        Some(KeyValue {
                            key,
                            value,
                            enabled: !disabled,
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();

        let mut auth = AuthConfig::None;
        if let Some(auth_obj) = req.get("auth").and_then(|v| v.as_object()) {
            match auth_obj.get("type").and_then(|v| v.as_str()) {
                Some("bearer") => {
                    if let Some(arr) = auth_obj.get("bearer").and_then(|v| v.as_array()) {
                        if let Some(tok) = arr
                            .iter()
                            .find(|x| x.get("key").and_then(|k| k.as_str()) == Some("token"))
                            .and_then(|x| x.get("value").and_then(|v| v.as_str()))
                        {
                            auth = AuthConfig::Bearer {
                                token: tok.to_string(),
                            };
                        }
                    }
                }
                Some("basic") => {
                    if let Some(arr) = auth_obj.get("basic").and_then(|v| v.as_array()) {
                        let u = arr
                            .iter()
                            .find(|x| x.get("key").and_then(|k| k.as_str()) == Some("username"))
                            .and_then(|x| x.get("value").and_then(|v| v.as_str()))
                            .unwrap_or("");
                        let p = arr
                            .iter()
                            .find(|x| x.get("key").and_then(|k| k.as_str()) == Some("password"))
                            .and_then(|x| x.get("value").and_then(|v| v.as_str()))
                            .unwrap_or("");
                        auth = AuthConfig::Basic {
                            username: u.to_string(),
                            password: p.to_string(),
                        };
                    }
                }
                _ => {}
            }
        }

        let mut body = String::new();
        let mut body_type = "none".to_string();
        if let Some(b_obj) = req.get("body").and_then(|v| v.as_object()) {
            if b_obj.get("mode").and_then(|v| v.as_str()) == Some("raw") {
                body = b_obj
                    .get("raw")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let t = body.trim();
                body_type = if t.starts_with('{') || t.starts_with('[') {
                    "json".to_string()
                } else if !t.is_empty() {
                    "text".to_string()
                } else {
                    "none".to_string()
                };
            }
        }

        out.push(ApiRequestConfig {
            id: new_id("req"),
            name,
            collection: collection_name.to_string(),
            method,
            url,
            headers,
            params: vec![],
            auth,
            body_type,
            body,
            timeout_ms: 15000,
            assertions: vec![default_2xx_assertion()],
        });
    }
}

pub fn import_content(
    raw_content: &str,
    custom_collection_name: &str,
) -> Result<(String, Vec<ApiRequestConfig>), String> {
    let trimmed = raw_content.trim();
    if trimmed.is_empty() {
        return Err("Cole um comando cURL ou um JSON de Postman Collection / OpenAPI.".to_string());
    }

    // 1) Tenta interpretar como JSON (Postman Collection ou OpenAPI/Swagger)
    if trimmed.starts_with('{') {
        let doc: Value = serde_json::from_str(trimmed)
            .map_err(|e| format!("JSON inválido: {}", e))?;

        // Postman Collection v2.x
        if let Some(items) = doc.get("item").and_then(|v| v.as_array()) {
            let col_name = if !custom_collection_name.trim().is_empty() {
                custom_collection_name.trim().to_string()
            } else {
                doc.get("info")
                    .and_then(|i| i.get("name"))
                    .and_then(|n| n.as_str())
                    .unwrap_or("Coleção Postman")
                    .to_string()
            };
            let mut reqs = Vec::new();
            collect_postman_items(items, &col_name, &mut reqs);
            if reqs.is_empty() {
                return Err("Nenhuma requisição válida encontrada nesta Postman Collection.".to_string());
            }
            return Ok((format!("Postman Collection ({})", reqs.len()), reqs));
        }

        // OpenAPI / Swagger JSON
        if let Some((ver, endpoints)) = parse_openapi_json(&doc) {
            let col_name = if !custom_collection_name.trim().is_empty() {
                custom_collection_name.trim().to_string()
            } else {
                doc.get("info")
                    .and_then(|i| i.get("title"))
                    .and_then(|n| n.as_str())
                    .unwrap_or("API OpenAPI")
                    .to_string()
            };
            let base = doc
                .get("servers")
                .and_then(|s| s.as_array())
                .and_then(|a| a.first())
                .and_then(|s| s.get("url"))
                .and_then(|u| u.as_str())
                .map(|s| s.trim_end_matches('/').to_string())
                .unwrap_or_else(|| "{{base_url}}".to_string());

            let reqs: Vec<ApiRequestConfig> = endpoints
                .into_iter()
                .map(|ep| {
                    let has_body = ep.sample_body.is_some();
                    ApiRequestConfig {
                        id: new_id("req"),
                        name: if ep.summary.is_empty() {
                            format!("{} {}", ep.method, ep.path)
                        } else {
                            ep.summary
                        },
                        collection: col_name.clone(),
                        method: ep.method,
                        url: format!("{}{}", base, ep.path),
                        headers: vec![KeyValue {
                            key: "Accept".to_string(),
                            value: "application/json".to_string(),
                            enabled: true,
                        }],
                        params: vec![],
                        auth: AuthConfig::None,
                        body_type: if has_body { "json" } else { "none" }.to_string(),
                        body: ep.sample_body.unwrap_or_default(),
                        timeout_ms: 15000,
                        assertions: vec![default_2xx_assertion()],
                    }
                })
                .collect();
            return Ok((format!("{} ({})", ver, reqs.len()), reqs));
        }

        return Err(
            "JSON reconhecido, mas não parece ser uma Postman Collection v2 nem uma especificação OpenAPI/Swagger.".to_string(),
        );
    }

    // 2) Comando cURL
    let req = parse_curl_to_request(trimmed, custom_collection_name)?;
    Ok(("Comando cURL (1)".to_string(), vec![req]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_curl_post_json() {
        let cmd = r#"curl -X POST "https://api.exemplo.com/users" -H "Authorization: Bearer abc123" -H "X-App: pulso" -d '{"name":"Ana"}'"#;
        let req = parse_curl_to_request(cmd, "CRM").expect("curl válido");
        assert_eq!(req.method, "POST");
        assert_eq!(req.url, "https://api.exemplo.com/users");
        assert_eq!(req.collection, "CRM");
        assert_eq!(req.body_type, "json");
        assert!(matches!(req.auth, AuthConfig::Bearer { ref token } if token == "abc123"));
        assert_eq!(req.headers.len(), 1);
    }

    #[test]
    fn test_import_postman_collection() {
        let pm = r#"{
            "info": { "name": "Minha API" },
            "item": [
                {
                    "name": "Listar clientes",
                    "request": {
                        "method": "GET",
                        "url": { "raw": "{{base_url}}/clients" }
                    }
                }
            ]
        }"#;
        let (label, reqs) = import_content(pm, "").expect("postman válido");
        assert!(label.contains("Postman"));
        assert_eq!(reqs.len(), 1);
        assert_eq!(reqs[0].collection, "Minha API");
        assert_eq!(reqs[0].url, "{{base_url}}/clients");
    }
}
