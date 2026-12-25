pub mod cli;
pub mod crypto_store;
pub mod discovery;
pub mod health_check;
pub mod http_runner;
pub mod importer;
pub mod load_tester;
pub mod models;
pub mod pdf_report;
pub mod security_audit;
pub mod storage;

use crate::load_tester::LoadTestManager;
use crate::models::{
    ApiRequestConfig, ApiResponseResult, BatchSecuritySummary, BatchSecurityTarget,
    DiscoveryResult, Environment, HealthCheckResult, HealthTarget, ImportResult, LoadTestConfig,
    LoadTestSummary, SecurityAuditConfig, SecurityAuditReport, WorkspaceState,
};
use std::process::Command;
use tauri::{AppHandle, State};

#[tauri::command]
fn get_workspace(app: AppHandle) -> WorkspaceState {
    storage::load_workspace(&app)
}

#[tauri::command]
fn save_workspace(app: AppHandle, workspace: WorkspaceState) -> Result<(), String> {
    storage::save_workspace(&app, &workspace)
}

#[tauri::command]
async fn execute_api_request(
    request: ApiRequestConfig,
    environment: Option<Environment>,
) -> ApiResponseResult {
    http_runner::execute_single_request(&request, environment.as_ref()).await
}

#[tauri::command]
async fn start_load_test(
    app: AppHandle,
    manager: State<'_, LoadTestManager>,
    config: LoadTestConfig,
    environment: Option<Environment>,
) -> Result<LoadTestSummary, String> {
    load_tester::run_load_test(app, &manager, config, environment).await
}

#[tauri::command]
fn stop_load_test(manager: State<'_, LoadTestManager>) {
    manager.request_stop();
}

#[tauri::command]
async fn run_health_checks(
    targets: Vec<HealthTarget>,
    environment: Option<Environment>,
) -> Vec<HealthCheckResult> {
    health_check::check_all_targets(targets, environment).await
}

#[tauri::command]
fn generate_curl(request: ApiRequestConfig, environment: Option<Environment>) -> String {
    http_runner::build_curl_command(&request, environment.as_ref())
}

#[tauri::command]
async fn discover_endpoints(
    base_url: String,
    environment: Option<Environment>,
) -> Result<DiscoveryResult, String> {
    discovery::discover_endpoints(&base_url, environment.as_ref()).await
}

#[tauri::command]
async fn run_security_audit(
    config: SecurityAuditConfig,
    environment: Option<Environment>,
) -> Result<SecurityAuditReport, String> {
    security_audit::run_security_audit(config, environment).await
}

#[tauri::command]
async fn run_batch_security_audit(
    base_url: String,
    config: SecurityAuditConfig,
    environment: Option<Environment>,
) -> Result<BatchSecuritySummary, String> {
    security_audit::run_batch_security_audit(base_url, config, environment).await
}

#[tauri::command]
async fn run_multi_security_audit(
    targets: Vec<BatchSecurityTarget>,
    source_label: String,
    base_label: String,
    config: SecurityAuditConfig,
    environment: Option<Environment>,
) -> Result<BatchSecuritySummary, String> {
    security_audit::run_multi_security_audit(targets, source_label, base_label, config, environment)
        .await
}

#[tauri::command]
fn import_requests(raw_content: String, collection_name: String) -> Result<ImportResult, String> {
    let (source_label, requests) = importer::import_content(&raw_content, &collection_name)?;
    Ok(ImportResult {
        source_label,
        requests,
    })
}

#[tauri::command]
fn get_default_export_dir(app: AppHandle) -> String {
    storage::default_export_directory(&app)
}

#[tauri::command]
fn save_export_text(
    app: AppHandle,
    export_dir: String,
    filename: String,
    content: String,
) -> Result<String, String> {
    let dir = if export_dir.trim().is_empty() {
        storage::default_export_directory(&app)
    } else {
        export_dir
    };
    pdf_report::write_export_bytes(&dir, &filename, content.as_bytes())
}

#[tauri::command]
fn export_stress_pdf(
    app: AppHandle,
    export_dir: String,
    filename: String,
    summary: LoadTestSummary,
) -> Result<String, String> {
    let dir = if export_dir.trim().is_empty() {
        storage::default_export_directory(&app)
    } else {
        export_dir
    };
    let pdf_bytes = pdf_report::generate_stress_pdf_bytes(&summary);
    pdf_report::write_export_bytes(&dir, &filename, &pdf_bytes)
}

#[tauri::command]
fn export_security_pdf(
    app: AppHandle,
    export_dir: String,
    filename: String,
    report: Option<SecurityAuditReport>,
    batch: Option<BatchSecuritySummary>,
) -> Result<String, String> {
    let dir = if export_dir.trim().is_empty() {
        storage::default_export_directory(&app)
    } else {
        export_dir
    };
    let pdf_bytes = pdf_report::generate_security_pdf_bytes(report.as_ref(), batch.as_ref())?;
    pdf_report::write_export_bytes(&dir, &filename, &pdf_bytes)
}

#[tauri::command]
fn pick_export_folder(initial_dir: Option<String>) -> Result<Option<String>, String> {
    #[cfg(target_os = "windows")]
    {
        use base64::Engine;
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        let init_b64 = base64::engine::general_purpose::STANDARD
            .encode(initial_dir.unwrap_or_default().as_bytes());
        let ps = format!(
            "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; \
             Add-Type -AssemblyName System.Windows.Forms; \
             $d = New-Object System.Windows.Forms.FolderBrowserDialog; \
             $d.Description = 'Escolha a pasta padrao de exportacoes do Pulse'; \
             $d.ShowNewFolderButton = $true; \
             $init = [System.Text.Encoding]::UTF8.GetString([Convert]::FromBase64String('{}')); \
             if ($init -and (Test-Path -LiteralPath $init)) {{ $d.SelectedPath = $init }}; \
             if ($d.ShowDialog() -eq 'OK') {{ \
               $b64 = [Convert]::ToBase64String([System.Text.Encoding]::UTF8.GetBytes($d.SelectedPath)); \
               Write-Output $b64 \
             }}",
            init_b64
        );
        let output = Command::new("powershell")
            .args(["-NoProfile", "-STA", "-Command", &ps])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| format!("Falha ao abrir seletor de pasta: {}", e))?;
        let raw_b64 = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if raw_b64.is_empty() {
            return Ok(None);
        }
        let decoded = base64::engine::general_purpose::STANDARD
            .decode(raw_b64.as_bytes())
            .map_err(|e| format!("Falha ao decodificar caminho UTF-8: {}", e))?;
        let path_utf8 = String::from_utf8(decoded)
            .map_err(|e| format!("Caminho inválido em UTF-8: {}", e))?;
        if path_utf8.trim().is_empty() {
            Ok(None)
        } else {
            Ok(Some(path_utf8))
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = initial_dir;
        Ok(None)
    }
}

#[tauri::command]
fn open_path_in_os(path: String) -> Result<(), String> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err("Caminho vazio.".to_string());
    }
    let p = std::path::PathBuf::from(trimmed);
    if !p.exists() {
        let _ = std::fs::create_dir_all(&p);
    }
    #[cfg(target_os = "windows")]
    {
        Command::new("explorer")
            .arg(trimmed)
            .spawn()
            .map_err(|e| format!("Não foi possível abrir o caminho: {}", e))?;
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(trimmed)
            .spawn()
            .map_err(|e| format!("Não foi possível abrir o caminho: {}", e))?;
    }
    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open")
            .arg(trimmed)
            .spawn()
            .map_err(|e| format!("Não foi possível abrir o caminho: {}", e))?;
    }
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(LoadTestManager::default())
        .invoke_handler(tauri::generate_handler![
            get_workspace,
            save_workspace,
            execute_api_request,
            start_load_test,
            stop_load_test,
            run_health_checks,
            generate_curl,
            discover_endpoints,
            run_security_audit,
            run_batch_security_audit,
            run_multi_security_audit,
            import_requests,
            get_default_export_dir,
            save_export_text,
            export_stress_pdf,
            export_security_pdf,
            pick_export_folder,
            open_path_in_os,
        ])
        .run(tauri::generate_context!())
        .expect("Erro ao iniciar a aplicação Pulse");
}
