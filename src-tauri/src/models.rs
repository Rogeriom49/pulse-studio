use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyValue {
    pub key: String,
    pub value: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AuthConfig {
    None,
    Bearer { token: String },
    Basic { username: String, password: String },
    ApiKey {
        key: String,
        value: String,
        #[serde(default = "default_header_location")]
        location: String, // "header" | "query"
    },
}

fn default_header_location() -> String {
    "header".to_string()
}

impl Default for AuthConfig {
    fn default() -> Self {
        Self::None
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssertionRule {
    pub id: String,
    pub target: String, // "status" | "response_time_ms" | "body_contains" | "json_path" | "header"
    pub field: Option<String>, // json path or header name
    pub operator: String, // "equals" | "not_equals" | "less_than" | "contains" | "exists" | "is_2xx"
    pub expected: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssertionResult {
    pub rule_id: String,
    pub description: String,
    pub passed: bool,
    pub actual: String,
    pub expected: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiRequestConfig {
    pub id: String,
    pub name: String,
    pub collection: String,
    pub method: String,
    pub url: String,
    #[serde(default)]
    pub headers: Vec<KeyValue>,
    #[serde(default)]
    pub params: Vec<KeyValue>,
    #[serde(default)]
    pub auth: AuthConfig,
    #[serde(default = "default_body_type")]
    pub body_type: String, // "none" | "json" | "text" | "form"
    #[serde(default)]
    pub body: String,
    #[serde(default = "default_timeout_ms")]
    pub timeout_ms: u64,
    #[serde(default)]
    pub assertions: Vec<AssertionRule>,
}

fn default_body_type() -> String {
    "none".to_string()
}

fn default_timeout_ms() -> u64 {
    15000
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiResponseResult {
    pub request_id: String,
    pub method: String,
    pub resolved_url: String,
    pub status: Option<u16>,
    pub status_text: String,
    pub duration_ms: u64,
    pub size_bytes: usize,
    pub headers: Vec<KeyValue>,
    pub body: String,
    pub is_json: bool,
    pub assertions: Vec<AssertionResult>,
    pub all_assertions_passed: bool,
    pub error: Option<String>,
    pub friendly_hint: Option<String>,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoadProfile {
    Constant,
    RampUp,
    Spike,
}

impl Default for LoadProfile {
    fn default() -> Self {
        Self::Constant
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoadTestConfig {
    pub name: String,
    pub request: ApiRequestConfig,
    #[serde(default)]
    pub profile: LoadProfile,
    pub vus: u32,
    pub duration_secs: u64,
    #[serde(default)]
    pub ramp_up_secs: u64,
    #[serde(default)]
    pub think_time_ms: u64,
    pub max_p95_ms: Option<f64>,
    pub max_error_rate_pct: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimelinePoint {
    pub elapsed_secs: f64,
    pub rps: f64,
    pub avg_ms: f64,
    pub p95_ms: f64,
    pub errors: u64,
    pub active_vus: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoadTestTick {
    pub run_id: String,
    pub elapsed_secs: f64,
    pub duration_secs: u64,
    pub active_vus: u32,
    pub total_requests: u64,
    pub success_requests: u64,
    pub failed_requests: u64,
    pub current_rps: f64,
    pub avg_ms: f64,
    pub p50_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
    pub status_counts: HashMap<String, u64>,
    pub point: TimelinePoint,
    pub finished: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoadTestSummary {
    pub id: String,
    pub name: String,
    pub timestamp: String,
    pub method: String,
    pub resolved_url: String,
    pub profile: LoadProfile,
    pub vus: u32,
    pub duration_secs: f64,
    pub total_requests: u64,
    pub success_requests: u64,
    pub failed_requests: u64,
    pub error_rate_pct: f64,
    pub rps: f64,
    pub avg_ms: f64,
    pub p50_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
    pub min_ms: f64,
    pub max_ms: f64,
    pub bytes_received: u64,
    pub status_counts: HashMap<String, u64>,
    pub error_samples: Vec<String>,
    pub timeline: Vec<TimelinePoint>,
    pub thresholds_passed: bool,
    pub threshold_notes: Vec<String>,
    pub aborted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthTarget {
    pub id: String,
    pub name: String,
    pub url: String,
    #[serde(default = "default_expected_status")]
    pub expected_status: u16,
    #[serde(default = "default_max_latency_ms")]
    pub max_latency_ms: u64,
    #[serde(default)]
    pub keyword: String,
}

fn default_expected_status() -> u16 {
    200
}

fn default_max_latency_ms() -> u64 {
    1500
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthCheckResult {
    pub target_id: String,
    pub name: String,
    pub url: String,
    pub healthy: bool,
    pub status_label: String, // "Saudável" | "Lento" | "Alerta" | "Indisponível"
    pub status_code: Option<u16>,
    pub latency_ms: u64,
    pub is_https: bool,
    pub server_header: Option<String>,
    pub keyword_matched: Option<bool>,
    pub error: Option<String>,
    pub friendly_hint: String,
    pub checked_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvVariable {
    pub key: String,
    pub value: String,
    #[serde(default)]
    pub is_secret: bool,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TlsConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub cert_filename: String,
    #[serde(default)]
    pub cert_pem: String,
    #[serde(default)]
    pub key_filename: String,
    #[serde(default)]
    pub key_pem: String,
    #[serde(default)]
    pub pfx_filename: String,
    #[serde(default)]
    pub pfx_base64: String,
    #[serde(default)]
    pub pfx_password: String,
    #[serde(default)]
    pub ca_filename: String,
    #[serde(default)]
    pub ca_pem: String,
    #[serde(default)]
    pub accept_invalid_certs: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Environment {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub variables: Vec<EnvVariable>,
    #[serde(default)]
    pub tls: TlsConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: String,
    pub kind: String, // "api" | "load" | "health"
    pub title: String,
    pub badge: String,
    pub target_url: String,
    pub status_summary: String,
    pub ok: bool,
    pub duration_ms: u64,
    pub timestamp: String,
    pub details_json: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveredEndpoint {
    pub method: String,
    pub path: String,
    pub summary: String,
    pub sample_body: Option<String>,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveryResult {
    pub base_url: String,
    pub source_label: String,
    pub spec_url: Option<String>,
    pub endpoints: Vec<DiscoveredEndpoint>,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityAuditConfig {
    pub name: String,
    pub request: ApiRequestConfig,
    #[serde(default = "default_true")]
    pub check_headers: bool,
    #[serde(default = "default_true")]
    pub check_cors: bool,
    #[serde(default = "default_true")]
    pub check_auth: bool,
    #[serde(default = "default_true")]
    pub check_errors_leaks: bool,
    #[serde(default = "default_true")]
    pub check_rate_limit: bool,
    #[serde(default = "default_true")]
    pub check_surface: bool,
    #[serde(default)]
    pub secondary_bearer_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportResult {
    pub source_label: String,
    pub requests: Vec<ApiRequestConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchSecurityTarget {
    pub name: String,
    pub method: String,
    pub url: String,
    #[serde(default)]
    pub body_type: String,
    #[serde(default)]
    pub body: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchSecuritySummary {
    pub base_url: String,
    pub source_label: String,
    pub average_score: u8,
    pub grade_label: String,
    pub total_endpoints: usize,
    pub critical_total: usize,
    pub high_total: usize,
    pub medium_total: usize,
    pub low_total: usize,
    pub passed_total: usize,
    pub duration_ms: u64,
    pub timestamp: String,
    pub reports: Vec<SecurityAuditReport>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityFinding {
    pub id: String,
    pub category: String,
    pub owasp_ref: String,
    pub severity: String, // "critical" | "high" | "medium" | "low" | "ok"
    pub title: String,
    pub description: String,
    pub evidence: String,
    pub remediation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityAuditReport {
    pub id: String,
    pub name: String,
    pub method: String,
    pub target_url: String,
    pub score: u8,
    pub grade_label: String, // "Excelente" | "Bom" | "Atenção" | "Crítico"
    pub total_checks: usize,
    pub passed_checks: usize,
    pub critical_count: usize,
    pub high_count: usize,
    pub medium_count: usize,
    pub low_count: usize,
    pub duration_ms: u64,
    pub timestamp: String,
    pub findings: Vec<SecurityFinding>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceState {
    pub active_environment_id: Option<String>,
    #[serde(default)]
    pub export_dir: String,
    #[serde(default)]
    pub environments: Vec<Environment>,
    #[serde(default)]
    pub requests: Vec<ApiRequestConfig>,
    #[serde(default)]
    pub health_targets: Vec<HealthTarget>,
    #[serde(default)]
    pub history: Vec<HistoryEntry>,
}
