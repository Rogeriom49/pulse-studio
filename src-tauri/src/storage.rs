use crate::crypto_store::{decrypt_secret, encrypt_secret};
use crate::models::{
    ApiRequestConfig, AssertionRule, AuthConfig, EnvVariable, Environment, HealthTarget, KeyValue,
    TlsConfig, WorkspaceState,
};
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

pub fn default_workspace() -> WorkspaceState {
    let dev_env = Environment {
        id: "env-dev".to_string(),
        name: "Desenvolvimento".to_string(),
        variables: vec![
            EnvVariable {
                key: "base_url".to_string(),
                value: "https://jsonplaceholder.typicode.com".to_string(),
                is_secret: false,
                enabled: true,
            },
            EnvVariable {
                key: "httpbin_url".to_string(),
                value: "https://httpbin.org".to_string(),
                is_secret: false,
                enabled: true,
            },
            EnvVariable {
                key: "api_token".to_string(),
                value: "pulse-demo-token-2026".to_string(),
                is_secret: true,
                enabled: true,
            },
        ],
        tls: TlsConfig::default(),
    };

    let local_env = Environment {
        id: "env-local".to_string(),
        name: "Localhost".to_string(),
        variables: vec![
            EnvVariable {
                key: "base_url".to_string(),
                value: "http://127.0.0.1:3000".to_string(),
                is_secret: false,
                enabled: true,
            },
            EnvVariable {
                key: "httpbin_url".to_string(),
                value: "http://127.0.0.1:8080".to_string(),
                is_secret: false,
                enabled: true,
            },
            EnvVariable {
                key: "api_token".to_string(),
                value: "dev-local-secret".to_string(),
                is_secret: true,
                enabled: true,
            },
        ],
        tls: TlsConfig::default(),
    };

    let requests = vec![
        ApiRequestConfig {
            id: "req-1".to_string(),
            name: "Listar publicações".to_string(),
            collection: "API de Exemplo".to_string(),
            method: "GET".to_string(),
            url: "{{base_url}}/posts".to_string(),
            headers: vec![KeyValue {
                key: "Accept".to_string(),
                value: "application/json".to_string(),
                enabled: true,
            }],
            params: vec![KeyValue {
                key: "_limit".to_string(),
                value: "5".to_string(),
                enabled: true,
            }],
            auth: AuthConfig::None,
            body_type: "none".to_string(),
            body: String::new(),
            timeout_ms: 10000,
            assertions: vec![
                AssertionRule {
                    id: "as-1".to_string(),
                    target: "status".to_string(),
                    field: None,
                    operator: "equals".to_string(),
                    expected: "200".to_string(),
                    enabled: true,
                },
                AssertionRule {
                    id: "as-2".to_string(),
                    target: "response_time_ms".to_string(),
                    field: None,
                    operator: "less_than".to_string(),
                    expected: "1500".to_string(),
                    enabled: true,
                },
                AssertionRule {
                    id: "as-3".to_string(),
                    target: "json_path".to_string(),
                    field: Some("0.id".to_string()),
                    operator: "exists".to_string(),
                    expected: String::new(),
                    enabled: true,
                },
            ],
        },
        ApiRequestConfig {
            id: "req-2".to_string(),
            name: "Criar publicação (POST)".to_string(),
            collection: "API de Exemplo".to_string(),
            method: "POST".to_string(),
            url: "{{base_url}}/posts".to_string(),
            headers: vec![KeyValue {
                key: "Accept".to_string(),
                value: "application/json".to_string(),
                enabled: true,
            }],
            params: vec![],
            auth: AuthConfig::Bearer {
                token: "{{api_token}}".to_string(),
            },
            body_type: "json".to_string(),
            body: "{\n  \"title\": \"Teste funcional com Pulse\",\n  \"body\": \"Validação automatizada de endpoint REST\",\n  \"userId\": 1\n}".to_string(),
            timeout_ms: 10000,
            assertions: vec![
                AssertionRule {
                    id: "as-4".to_string(),
                    target: "status".to_string(),
                    field: None,
                    operator: "is_2xx".to_string(),
                    expected: String::new(),
                    enabled: true,
                },
                AssertionRule {
                    id: "as-5".to_string(),
                    target: "json_path".to_string(),
                    field: Some("title".to_string()),
                    operator: "contains".to_string(),
                    expected: "Pulse".to_string(),
                    enabled: true,
                },
            ],
        },
        ApiRequestConfig {
            id: "req-3".to_string(),
            name: "Inspecionar cabeçalhos e auth".to_string(),
            collection: "Diagnóstico".to_string(),
            method: "GET".to_string(),
            url: "{{httpbin_url}}/headers".to_string(),
            headers: vec![KeyValue {
                key: "X-Origem".to_string(),
                value: "Pulse-Desktop".to_string(),
                enabled: true,
            }],
            params: vec![],
            auth: AuthConfig::Bearer {
                token: "{{api_token}}".to_string(),
            },
            body_type: "none".to_string(),
            body: String::new(),
            timeout_ms: 10000,
            assertions: vec![AssertionRule {
                id: "as-6".to_string(),
                target: "status".to_string(),
                field: None,
                operator: "equals".to_string(),
                expected: "200".to_string(),
                enabled: true,
            }],
        },
    ];

    let health_targets = vec![
        HealthTarget {
            id: "ht-1".to_string(),
            name: "JSONPlaceholder API".to_string(),
            url: "https://jsonplaceholder.typicode.com/todos/1".to_string(),
            expected_status: 200,
            max_latency_ms: 1200,
            keyword: "userId".to_string(),
        },
        HealthTarget {
            id: "ht-2".to_string(),
            name: "GitHub Status API".to_string(),
            url: "https://www.githubstatus.com/api/v2/status.json".to_string(),
            expected_status: 200,
            max_latency_ms: 1500,
            keyword: "indicator".to_string(),
        },
        HealthTarget {
            id: "ht-3".to_string(),
            name: "Aplicação Local (Exemplo)".to_string(),
            url: "http://127.0.0.1:3000/health".to_string(),
            expected_status: 200,
            max_latency_ms: 500,
            keyword: String::new(),
        },
    ];

    WorkspaceState {
        active_environment_id: Some("env-dev".to_string()),
        export_dir: String::new(),
        environments: vec![dev_env, local_env],
        requests,
        health_targets,
        history: vec![],
    }
}

pub fn default_export_directory(app: &AppHandle) -> String {
    if let Ok(downloads) = app.path().download_dir() {
        return downloads.join("Pulse Reports").to_string_lossy().to_string();
    }
    if let Ok(docs) = app.path().document_dir() {
        return docs.join("Pulse Reports").to_string_lossy().to_string();
    }
    if let Ok(data) = app.path().app_data_dir() {
        return data.join("exports").to_string_lossy().to_string();
    }
    "Pulse Reports".to_string()
}

fn workspace_file_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Não foi possível localizar diretório de dados: {}", e))?;
    fs::create_dir_all(&dir)
        .map_err(|e| format!("Falha ao criar diretório de dados: {}", e))?;
    Ok(dir.join("pulse-workspace.json"))
}

/// Caso o usuário já tenha dados salvos do nome anterior (com.pulso.stresstest), migra automaticamente.
fn legacy_workspace_path(app: &AppHandle) -> Option<PathBuf> {
    let dir = app.path().app_data_dir().ok()?;
    let parent = dir.parent()?;
    let legacy = parent.join("com.pulso.stresstest").join("pulso-workspace.json");
    if legacy.exists() {
        Some(legacy)
    } else {
        None
    }
}

fn decrypt_workspace_secrets(state: &mut WorkspaceState) {
    for env in &mut state.environments {
        for var in &mut env.variables {
            if var.is_secret {
                var.value = decrypt_secret(&var.value);
            }
        }
        if !env.tls.key_pem.is_empty() {
            env.tls.key_pem = decrypt_secret(&env.tls.key_pem);
        }
        if !env.tls.pfx_base64.is_empty() {
            env.tls.pfx_base64 = decrypt_secret(&env.tls.pfx_base64);
        }
        if !env.tls.pfx_password.is_empty() {
            env.tls.pfx_password = decrypt_secret(&env.tls.pfx_password);
        }
    }
}

fn encrypt_workspace_secrets(state: &WorkspaceState) -> WorkspaceState {
    let mut clone = state.clone();
    for env in &mut clone.environments {
        for var in &mut env.variables {
            if var.is_secret && !var.value.is_empty() {
                var.value = encrypt_secret(&var.value);
            }
        }
        if !env.tls.key_pem.is_empty() {
            env.tls.key_pem = encrypt_secret(&env.tls.key_pem);
        }
        if !env.tls.pfx_base64.is_empty() {
            env.tls.pfx_base64 = encrypt_secret(&env.tls.pfx_base64);
        }
        if !env.tls.pfx_password.is_empty() {
            env.tls.pfx_password = encrypt_secret(&env.tls.pfx_password);
        }
    }
    clone
}

pub fn load_workspace(app: &AppHandle) -> WorkspaceState {
    let Ok(path) = workspace_file_path(app) else {
        return default_workspace();
    };
    let mut state = match fs::read_to_string(&path) {
        Ok(content) => serde_json::from_str(&content).unwrap_or_else(|_| default_workspace()),
        Err(_) => {
            if let Some(legacy_path) = legacy_workspace_path(app) {
                if let Ok(content) = fs::read_to_string(legacy_path) {
                    if let Ok(migrated) = serde_json::from_str::<WorkspaceState>(&content) {
                        let mut m = migrated;
                        decrypt_workspace_secrets(&mut m);
                        if m.export_dir.trim().is_empty() {
                            m.export_dir = default_export_directory(app);
                        }
                        let _ = save_workspace(app, &m);
                        return m;
                    }
                }
            }
            let mut defaults = default_workspace();
            defaults.export_dir = default_export_directory(app);
            let _ = save_workspace(app, &defaults);
            defaults
        }
    };
    decrypt_workspace_secrets(&mut state);
    if state.export_dir.trim().is_empty() || state.export_dir.contains('\u{FFFD}') {
        state.export_dir = default_export_directory(app);
        let _ = save_workspace(app, &state);
    }
    state
}

pub fn save_workspace(app: &AppHandle, state: &WorkspaceState) -> Result<(), String> {
    let path = workspace_file_path(app)?;
    let encrypted = encrypt_workspace_secrets(state);
    let serialized = serde_json::to_string_pretty(&encrypted)
        .map_err(|e| format!("Falha ao serializar workspace: {}", e))?;
    fs::write(path, serialized).map_err(|e| format!("Falha ao salvar workspace: {}", e))
}
