use crate::http_runner::{apply_tls_config, resolve_template};
use crate::models::{DiscoveredEndpoint, DiscoveryResult, Environment};
use futures::future::join_all;
use reqwest::Client;
use serde_json::{Map, Value};
use std::collections::HashSet;
use std::time::Duration;

const OPENAPI_CANDIDATES: &[&str] = &[
    "/openapi.json",
    "/swagger.json",
    "/v3/api-docs",
    "/v2/api-docs",
    "/swagger/v1/swagger.json",
    "/api-docs",
    "/docs/openapi.json",
];

const HTTP_METHODS: &[&str] = &["get", "post", "put", "patch", "delete", "head", "options"];

fn normalize_base_url(raw: &str, env: Option<&Environment>) -> Result<(String, String), String> {
    let mut resolved = resolve_template(raw.trim(), env);
    if resolved.is_empty() {
        resolved = resolve_template("{{base_url}}", env);
    }
    if resolved.is_empty() || resolved == "{{base_url}}" {
        return Err(
            "Informe uma URL base (ou configure a variável base_url no ambiente ativo).".to_string(),
        );
    }
    if !resolved.starts_with("http://") && !resolved.starts_with("https://") {
        resolved = format!("https://{}", resolved);
    }

    let parsed = url::Url::parse(&resolved)
        .map_err(|e| format!("URL base inválida ('{}'): {}", resolved, e))?;

    let origin = parsed.origin().ascii_serialization();
    let trimmed_full = resolved.trim_end_matches('/').to_string();
    Ok((origin, trimmed_full))
}

fn build_sample_from_schema(schema: &Value, root: &Value, depth: u8) -> Value {
    if depth > 4 {
        return Value::Object(Map::new());
    }
    if let Some(example) = schema.get("example") {
        return example.clone();
    }
    if let Some(ref_str) = schema.get("$ref").and_then(|v| v.as_str()) {
        if let Some(target) = resolve_json_pointer(root, ref_str) {
            return build_sample_from_schema(target, root, depth + 1);
        }
    }

    let schema_type = schema.get("type").and_then(|v| v.as_str()).unwrap_or("");
    match schema_type {
        "object" => {
            let mut obj = Map::new();
            if let Some(props) = schema.get("properties").and_then(|v| v.as_object()) {
                for (k, v) in props {
                    obj.insert(k.clone(), build_sample_from_schema(v, root, depth + 1));
                }
            }
            Value::Object(obj)
        }
        "array" => {
            if let Some(items) = schema.get("items") {
                Value::Array(vec![build_sample_from_schema(items, root, depth + 1)])
            } else {
                Value::Array(vec![])
            }
        }
        "integer" => Value::Number(1.into()),
        "number" => serde_json::json!(1.0),
        "boolean" => Value::Bool(true),
        "string" => {
            if let Some(enum_val) = schema
                .get("enum")
                .and_then(|v| v.as_array())
                .and_then(|a| a.first())
            {
                return enum_val.clone();
            }
            Value::String("exemplo".to_string())
        }
        _ => {
            if schema.get("properties").is_some() {
                let mut obj = Map::new();
                if let Some(props) = schema.get("properties").and_then(|v| v.as_object()) {
                    for (k, v) in props {
                        obj.insert(k.clone(), build_sample_from_schema(v, root, depth + 1));
                    }
                }
                Value::Object(obj)
            } else {
                Value::String(String::new())
            }
        }
    }
}

fn resolve_json_pointer<'a>(root: &'a Value, ref_str: &str) -> Option<&'a Value> {
    let pointer = ref_str.strip_prefix('#')?;
    root.pointer(pointer)
}

fn extract_sample_body(op: &Value, root: &Value) -> Option<String> {
    // OpenAPI 3.x
    if let Some(content) = op.get("requestBody").and_then(|rb| rb.get("content")) {
        if let Some(app_json) = content.get("application/json") {
            if let Some(example) = app_json.get("example") {
                return serde_json::to_string_pretty(example).ok();
            }
            if let Some(examples) = app_json.get("examples").and_then(|v| v.as_object()) {
                if let Some(first_val) = examples.values().next().and_then(|e| e.get("value")) {
                    return serde_json::to_string_pretty(first_val).ok();
                }
            }
            if let Some(schema) = app_json.get("schema") {
                let sample = build_sample_from_schema(schema, root, 0);
                return serde_json::to_string_pretty(&sample).ok();
            }
        }
    }

    // Swagger 2.0 body parameter
    if let Some(params) = op.get("parameters").and_then(|p| p.as_array()) {
        for p in params {
            if p.get("in").and_then(|v| v.as_str()) == Some("body") {
                if let Some(schema) = p.get("schema") {
                    let sample = build_sample_from_schema(schema, root, 0);
                    return serde_json::to_string_pretty(&sample).ok();
                }
            }
        }
    }

    None
}

pub fn parse_openapi_json(doc: &Value) -> Option<(String, Vec<DiscoveredEndpoint>)> {
    let paths = doc.get("paths")?.as_object()?;
    let version = doc
        .get("openapi")
        .and_then(|v| v.as_str())
        .map(|v| format!("OpenAPI {}", v))
        .or_else(|| {
            doc.get("swagger")
                .and_then(|v| v.as_str())
                .map(|v| format!("Swagger {}", v))
        })
        .unwrap_or_else(|| "OpenAPI".to_string());

    let mut endpoints = Vec::new();
    for (path, item) in paths {
        let Some(methods_obj) = item.as_object() else {
            continue;
        };
        for &m in HTTP_METHODS {
            if let Some(op) = methods_obj.get(m) {
                let summary = op
                    .get("summary")
                    .and_then(|v| v.as_str())
                    .or_else(|| op.get("description").and_then(|v| v.as_str()))
                    .unwrap_or("")
                    .trim()
                    .to_string();
                let sample_body = extract_sample_body(op, doc);
                endpoints.push(DiscoveredEndpoint {
                    method: m.to_uppercase(),
                    path: path.clone(),
                    summary,
                    sample_body,
                    source: "openapi".to_string(),
                });
            }
        }
    }

    if endpoints.is_empty() {
        return None;
    }

    endpoints.sort_by(|a, b| a.path.cmp(&b.path).then(a.method.cmp(&b.method)));
    Some((version, endpoints))
}

fn parse_route_entry_string(raw: &str, origin: &str) -> Option<(String, String, String)> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }

    let mut parts = trimmed.splitn(2, char::is_whitespace);
    let first = parts.next()?.trim();
    let rest = parts.next().map(|s| s.trim());

    let (method, route_raw) = if let Some(r) = rest {
        let up = first.to_uppercase();
        if HTTP_METHODS.iter().any(|m| m.eq_ignore_ascii_case(&up)) {
            (up, r)
        } else {
            ("GET".to_string(), trimmed)
        }
    } else {
        ("GET".to_string(), trimmed)
    };

    // Separa eventual anotação entre parênteses no final: "/protected  (Authorization: ...)"
    let (clean_path_part, extra_note) = match route_raw.find(" (") {
        Some(idx) => (route_raw[..idx].trim(), route_raw[idx..].trim().to_string()),
        None => (route_raw.split_whitespace().next().unwrap_or(route_raw), String::new()),
    };

    let path = if clean_path_part.starts_with("http://") || clean_path_part.starts_with("https://") {
        if let Ok(u) = url::Url::parse(clean_path_part) {
            if u.origin().ascii_serialization() == origin {
                let mut p = u.path().to_string();
                if let Some(q) = u.query() {
                    p.push('?');
                    p.push_str(q);
                }
                p
            } else {
                return None;
            }
        } else {
            return None;
        }
    } else if clean_path_part.starts_with('/') {
        clean_path_part.to_string()
    } else {
        return None;
    };

    Some((method, path, extra_note))
}

pub fn parse_root_index_json(doc: &Value, origin: &str) -> Vec<DiscoveredEndpoint> {
    let mut seen: HashSet<(String, String)> = HashSet::new();
    let mut endpoints = Vec::new();

    let mut push_unique = |method: String, path: String, summary: String| {
        let key = (method.clone(), path.clone());
        if seen.insert(key) {
            endpoints.push(DiscoveredEndpoint {
                method,
                path,
                summary,
                sample_body: None,
                source: "root_index".to_string(),
            });
        }
    };

    // 1) Array em "endpoints" ou "routes"
    for field in ["endpoints", "routes", "paths"] {
        if let Some(arr) = doc.get(field).and_then(|v| v.as_array()) {
            for item in arr {
                if let Some(s) = item.as_str() {
                    if let Some((m, p, note)) = parse_route_entry_string(s, origin) {
                        push_unique(m, p, note);
                    }
                } else if let Some(obj) = item.as_object() {
                    if let Some(p) = obj.get("path").or_else(|| obj.get("url")).and_then(|v| v.as_str()) {
                        let m = obj
                            .get("method")
                            .and_then(|v| v.as_str())
                            .unwrap_or("GET")
                            .to_uppercase();
                        let summary = obj
                            .get("summary")
                            .or_else(|| obj.get("description"))
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string();
                        if p.starts_with('/') {
                            push_unique(m, p.to_string(), summary);
                        }
                    }
                }
            }
        }
    }

    // 2) HAL _links
    if let Some(links) = doc.get("_links").and_then(|v| v.as_object()) {
        for (rel, val) in links {
            if let Some(href) = val.get("href").and_then(|v| v.as_str()) {
                if let Some((m, p, _)) = parse_route_entry_string(href, origin) {
                    push_unique(m, p, format!("Link HAL: {}", rel));
                }
            }
        }
    }

    // 3) Objeto raiz estilo GitHub API: { "users_url": "https://api.exemplo.com/users" }
    if let Some(obj) = doc.as_object() {
        for (k, v) in obj {
            if let Some(s) = v.as_str() {
                if s.starts_with("http://") || s.starts_with("https://") {
                    if let Some((m, p, _)) = parse_route_entry_string(s, origin) {
                        let clean_label = k.replace("_url", "").replace('_', " ");
                        push_unique(m, p, clean_label);
                    }
                }
            }
        }
    }

    endpoints.sort_by(|a, b| a.path.cmp(&b.path).then(a.method.cmp(&b.method)));
    endpoints
}

pub async fn discover_endpoints(
    raw_base_url: &str,
    env: Option<&Environment>,
) -> Result<DiscoveryResult, String> {
    let (origin, trimmed_full) = normalize_base_url(raw_base_url, env)?;

    let client = apply_tls_config(
        Client::builder()
            .user_agent("Pulse-EndpointDiscovery/0.2")
            .timeout(Duration::from_secs(5)),
        env,
    )?
    .build()
    .map_err(|e| format!("Falha ao criar cliente HTTP: {}", e))?;

    // Se o usuário já colou a URL direta de um arquivo .json (ex.: .../openapi.json)
    if trimmed_full.to_lowercase().ends_with(".json") {
        if let Ok(resp) = client.get(&trimmed_full).send().await {
            if resp.status().is_success() {
                if let Ok(doc) = resp.json::<Value>().await {
                    if let Some((ver, endpoints)) = parse_openapi_json(&doc) {
                        return Ok(DiscoveryResult {
                            base_url: origin,
                            source_label: ver,
                            spec_url: Some(trimmed_full),
                            endpoints,
                            note: "Endpoints carregados diretamente da especificação informada.".to_string(),
                        });
                    }
                }
            }
        }
    }

    // Camada 1: sonda paralela nos caminhos padrão de OpenAPI/Swagger
    let probe_urls: Vec<String> = OPENAPI_CANDIDATES
        .iter()
        .map(|suffix| format!("{}{}", origin, suffix))
        .collect();

    let probe_tasks = probe_urls.into_iter().map(|url| {
        let c = client.clone();
        async move {
            let resp = c.get(&url).send().await.ok()?;
            if !resp.status().is_success() {
                return None;
            }
            let doc = resp.json::<Value>().await.ok()?;
            let (ver, endpoints) = parse_openapi_json(&doc)?;
            Some((url, ver, endpoints))
        }
    });

    for found in join_all(probe_tasks).await.into_iter().flatten() {
        let (spec_url, ver, endpoints) = found;
        let count = endpoints.len();
        return Ok(DiscoveryResult {
            base_url: origin,
            source_label: ver,
            spec_url: Some(spec_url.clone()),
            endpoints,
            note: format!(
                "{} endpoint(s) descoberto(s) automaticamente via {}.",
                count, spec_url
            ),
        });
    }

    // Camada 2: inspeciona GET / (índice JSON / HATEOAS / links)
    let root_url = format!("{}/", origin);
    if let Ok(resp) = client.get(&root_url).send().await {
        if resp.status().is_success() {
            if let Ok(doc) = resp.json::<Value>().await {
                if let Some((ver, endpoints)) = parse_openapi_json(&doc) {
                    let count = endpoints.len();
                    return Ok(DiscoveryResult {
                        base_url: origin,
                        source_label: ver,
                        spec_url: Some(root_url),
                        endpoints,
                        note: format!("{} endpoint(s) descoberto(s) na raiz da API.", count),
                    });
                }
                let root_endpoints = parse_root_index_json(&doc, &origin);
                if !root_endpoints.is_empty() {
                    let count = root_endpoints.len();
                    return Ok(DiscoveryResult {
                        base_url: origin,
                        source_label: "Índice JSON (GET /)".to_string(),
                        spec_url: Some(root_url),
                        endpoints: root_endpoints,
                        note: format!(
                            "{} endpoint(s) extraído(s) do índice retornado pela raiz da API.",
                            count
                        ),
                    });
                }
            }
        }
    }

    Ok(DiscoveryResult {
        base_url: origin.clone(),
        source_label: "Nenhum catálogo público encontrado".to_string(),
        spec_url: None,
        endpoints: vec![],
        note: format!(
            "Não encontramos OpenAPI/Swagger nem índice JSON público em {}. Se a documentação estiver em outro caminho (ex.: /docs/openapi.json), cole a URL dela acima e busque novamente.",
            origin
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_openapi_v3() {
        let doc = serde_json::json!({
            "openapi": "3.0.3",
            "paths": {
                "/posts": {
                    "get": { "summary": "Listar posts" },
                    "post": {
                        "summary": "Criar post",
                        "requestBody": {
                            "content": {
                                "application/json": {
                                    "example": { "title": "Oi", "userId": 1 }
                                }
                            }
                        }
                    }
                }
            }
        });
        let (ver, eps) = parse_openapi_json(&doc).expect("deveria parsear openapi");
        assert_eq!(ver, "OpenAPI 3.0.3");
        assert_eq!(eps.len(), 2);
        assert_eq!(eps[0].method, "GET");
        assert_eq!(eps[1].method, "POST");
        assert!(eps[1].sample_body.as_deref().unwrap_or("").contains("title"));
    }

    #[test]
    fn test_parse_root_index() {
        let doc = serde_json::json!({
            "endpoints": ["GET /health", "POST /posts", "GET /protected (Bearer)"]
        });
        let eps = parse_root_index_json(&doc, "http://127.0.0.1:3000");
        assert_eq!(eps.len(), 3);
        assert_eq!(eps[0].path, "/health");
        assert_eq!(eps[1].method, "POST");
    }
}
