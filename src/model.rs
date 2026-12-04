use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TomcatUser {
    pub username: String,
    #[serde(default)]
    pub password: String,
    #[serde(default)]
    pub roles: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TomcatServer {
    pub id: String,
    pub name: String,
    pub tomcat_home: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub major_version: u32,
    #[serde(default)]
    pub is_tomee: bool,
    #[serde(default = "default_http_port")]
    pub default_http_port: u16,
    #[serde(default = "default_admin_port")]
    pub default_admin_port: u16,
    #[serde(default)]
    pub is_default: bool,
    #[serde(default)]
    pub managed_install: bool,
    #[serde(default)]
    pub imported_users: Vec<TomcatUser>,
    #[serde(default)]
    pub managed_users: Vec<TomcatUser>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JdkInfo {
    pub id: String,
    pub name: String,
    pub home: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub major_version: u32,
    #[serde(default)]
    pub vendor: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DeploymentKind {
    Directory,
    Exploded,
    War,
    Artifact,
}

impl Default for DeploymentKind {
    fn default() -> Self {
        Self::Directory
    }
}

impl DeploymentKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Directory => "directory",
            Self::Exploded => "exploded",
            Self::War => "war",
            Self::Artifact => "artifact",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeploymentSpec {
    pub id: String,
    #[serde(default = "default_true")]
    pub active: bool,
    #[serde(default)]
    pub kind: DeploymentKind,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub source_path: String,
    #[serde(default = "default_context_path")]
    pub context_path: String,
    #[serde(default = "default_dot")]
    pub module_path: String,
    #[serde(default)]
    pub module_key: String,
    #[serde(default)]
    pub artifact_id: String,
    #[serde(default)]
    pub context_xml_path: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BeforeLaunchTaskKind {
    AutoBuild,
    MavenGoal,
    GradleTask,
    CleanWork,
}

impl Default for BeforeLaunchTaskKind {
    fn default() -> Self {
        Self::AutoBuild
    }
}

impl BeforeLaunchTaskKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::AutoBuild => "auto-build",
            Self::MavenGoal => "maven-goal",
            Self::GradleTask => "gradle-task",
            Self::CleanWork => "clean-work",
        }
    }

    pub fn from_legacy_build(raw: &str) -> Option<Self> {
        match raw.trim() {
            "none" => None,
            "maven-compile" => Some(Self::MavenGoal),
            "gradle-classes" => Some(Self::GradleTask),
            _ => Some(Self::AutoBuild),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BeforeLaunchTask {
    pub id: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub kind: BeforeLaunchTaskKind,
    #[serde(default)]
    pub label: String,
    #[serde(default = "default_dot")]
    pub module_path: String,
    #[serde(default)]
    pub goal_or_task: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SmartTomcatProConfig {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub project_root: String,
    #[serde(default)]
    pub server_id: String,
    #[serde(default)]
    pub jre_home: String,
    #[serde(default)]
    pub catalina_base: String,
    #[serde(default = "default_http_port")]
    pub http_port: u16,
    #[serde(default = "default_admin_port")]
    pub admin_port: u16,
    #[serde(default)]
    pub ajp_enabled: bool,
    #[serde(default = "default_ajp_port")]
    pub ajp_port: u16,
    #[serde(default)]
    pub ssl_enabled: bool,
    #[serde(default = "default_ssl_port")]
    pub ssl_port: u16,
    #[serde(default)]
    pub ssl_keystore_path: String,
    #[serde(default)]
    pub ssl_keystore_pass: String,
    #[serde(default)]
    pub ssl_keystore_alias: String,
    #[serde(default = "default_uri_encoding")]
    pub uri_encoding: String,
    #[serde(default = "default_vm_options")]
    pub vm_options: String,
    #[serde(default)]
    pub env_vars: BTreeMap<String, String>,
    #[serde(default = "default_true")]
    pub pass_parent_envs: bool,
    #[serde(default)]
    pub extra_classpath: Vec<String>,
    #[serde(default = "default_true")]
    pub reloadable: bool,
    #[serde(default)]
    pub allow_linking: bool,
    #[serde(default = "default_true")]
    pub caching_allowed: bool,
    #[serde(default = "default_cache_max_size")]
    pub cache_max_size: u32,
    #[serde(default)]
    pub open_browser: bool,
    #[serde(default)]
    pub deploy_tomcat_apps: bool,
    #[serde(default)]
    pub preserve_sessions: bool,
    #[serde(default)]
    pub allow_multiple_instances: bool,
    #[serde(default)]
    pub clean_work_dir: bool,
    #[serde(default)]
    pub include_provided: bool,
    #[serde(default)]
    pub preserve_custom_conf: bool,
    #[serde(default)]
    pub deployments: Vec<DeploymentSpec>,
    #[serde(default)]
    pub before_launch_tasks: Vec<BeforeLaunchTask>,
}

impl SmartTomcatProConfig {
    pub fn primary_deployment(&self) -> Option<&DeploymentSpec> {
        self.deployments
            .iter()
            .find(|d| d.active)
            .or_else(|| self.deployments.first())
    }

    pub fn active_deployments(&self) -> Vec<&DeploymentSpec> {
        self.deployments.iter().filter(|d| d.active).collect()
    }

    pub fn primary_context_path(&self) -> String {
        self.primary_deployment()
            .map(|d| normalize_context_path(&d.context_path))
            .unwrap_or_else(|| "/".to_owned())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectedArtifact {
    pub id: String,
    #[serde(default)]
    pub kind: DeploymentKind,
    pub name: String,
    pub source_path: String,
    #[serde(default = "default_dot")]
    pub module_path: String,
    #[serde(default)]
    pub module_key: String,
    #[serde(default = "default_context_path")]
    pub suggested_context_path: String,
    #[serde(default)]
    pub build_tool: String,
    #[serde(default)]
    pub has_web_xml: bool,
    #[serde(default)]
    pub packaging: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DependencyCoord {
    pub group: String,
    pub artifact: String,
    pub version: String,
    pub scope: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunningSession {
    pub operation_id: String,
    pub config_id: String,
    pub config_name: String,
    pub instance_index: u32,
    pub project_root: String,
    pub http_port: u16,
    pub admin_port: u16,
    pub ssl_enabled: bool,
    pub ssl_port: u16,
    pub context_path: String,
    pub urls: Vec<String>,
    pub debug: bool,
    pub url: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeploymentLaunchSpec {
    pub id: String,
    pub active: bool,
    pub kind: String,
    pub name: String,
    pub source_path: String,
    pub context_path: String,
    pub module_path: String,
    pub context_xml_path: String,
    pub dependencies: Vec<DependencyCoord>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BeforeLaunchTaskSpec {
    pub id: String,
    pub enabled: bool,
    pub kind: String,
    pub label: String,
    pub module_path: String,
    pub goal_or_task: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchSpec {
    pub config_id: String,
    pub config_name: String,
    pub project_root: String,
    pub tomcat_home: String,
    pub major_version: u32,
    pub catalina_base: String,
    pub module_path: String,
    pub http_port: u16,
    pub admin_port: u16,
    #[serde(default)]
    pub ajp_enabled: bool,
    #[serde(default = "default_ajp_port")]
    pub ajp_port: u16,
    pub ssl_port: u16,
    pub ssl_enabled: bool,
    #[serde(default)]
    pub ssl_keystore_path: String,
    #[serde(default)]
    pub ssl_keystore_pass: String,
    #[serde(default)]
    pub ssl_keystore_alias: String,
    pub uri_encoding: String,
    pub vm_options_list: Vec<String>,
    pub extra_classpath: Vec<String>,
    pub reloadable: bool,
    #[serde(default)]
    pub allow_linking: bool,
    #[serde(default = "default_true")]
    pub caching_allowed: bool,
    #[serde(default = "default_cache_max_size")]
    pub cache_max_size: u32,
    pub deploy_tomcat_apps: bool,
    pub preserve_sessions: bool,
    pub clean_work_dir: bool,
    pub include_provided: bool,
    pub preserve_custom_conf: bool,
    pub jre_home: String,
    pub before_launch_build: String,
    pub before_launch_tasks: Vec<BeforeLaunchTaskSpec>,
    pub deployments: Vec<DeploymentLaunchSpec>,
    pub managed_users: Vec<TomcatUser>,
    pub dependencies: Vec<DependencyCoord>,
    pub sibling_modules: Vec<String>,
    #[serde(default)]
    pub env_vars: BTreeMap<String, String>,
    #[serde(default = "default_true")]
    pub pass_parent_envs: bool,
    #[serde(default)]
    pub apply_env_in_child: bool,
    #[serde(default)]
    pub debug_child: bool,
    #[serde(default)]
    pub open_browser: bool,
    #[serde(default)]
    pub app_url: String,
    pub child_env_overrides: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProbeResult {
    pub name: String,
    pub tomcat_home: String,
    #[serde(default)]
    pub server_info: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub major_version: u32,
    #[serde(default)]
    pub is_tomee: bool,
    #[serde(default)]
    pub managed_install: bool,
    #[serde(default = "default_http_port")]
    pub default_http_port: u16,
    #[serde(default = "default_admin_port")]
    pub default_admin_port: u16,
    #[serde(default)]
    pub imported_users: Vec<TomcatUser>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClasspathResult {
    #[serde(default)]
    pub classes_dirs: Vec<String>,
    #[serde(default)]
    pub jar_files: Vec<String>,
    #[serde(default)]
    pub missing_artifacts: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeploymentPreview {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub context_path: String,
    #[serde(default)]
    pub context_file_name: String,
    #[serde(default)]
    pub doc_base: String,
    #[serde(default)]
    pub context_xml: String,
    #[serde(default)]
    pub classes_dirs: Vec<String>,
    #[serde(default)]
    pub jar_files: Vec<String>,
    #[serde(default)]
    pub missing_artifacts: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewResult {
    #[serde(default)]
    pub server_xml: String,
    #[serde(default)]
    pub tomcat_users_xml: String,
    #[serde(default)]
    pub context_xml: String,
    #[serde(default)]
    pub context_file_name: String,
    #[serde(default)]
    pub catalina_base: String,
    #[serde(default)]
    pub deployments: Vec<DeploymentPreview>,
    #[serde(default)]
    pub classes_dirs: Vec<String>,
    #[serde(default)]
    pub jar_files: Vec<String>,
    #[serde(default)]
    pub missing_artifacts: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MaterializeResult {
    #[serde(default)]
    pub catalina_base: String,
    #[serde(default)]
    pub server_xml_path: String,
    #[serde(default)]
    pub tomcat_users_xml_path: String,
    #[serde(default)]
    pub context_xml_path: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildResult {
    #[serde(default)]
    pub ok: bool,
    #[serde(default)]
    pub command: String,
    #[serde(default)]
    pub output: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogsResult {
    #[serde(default)]
    pub files: Vec<String>,
    #[serde(default)]
    pub selected_file: String,
    #[serde(default)]
    pub selected_file_path: String,
    #[serde(default)]
    pub content: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TomcatReleaseEntry {
    pub major: u32,
    pub version: String,
    pub label: String,
    #[serde(default)]
    pub download_url: String,
    #[serde(default)]
    pub archive_url: String,
    #[serde(default)]
    pub installed: bool,
    #[serde(default)]
    pub installed_path: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadTomcatResult {
    #[serde(default)]
    pub installed_path: String,
    #[serde(default)]
    pub already_installed: bool,
    #[serde(default)]
    pub source_url: String,
    pub server: ProbeResult,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HttpsStatus {
    #[serde(default)]
    pub os: String,
    #[serde(default)]
    pub mkcert_available: bool,
    #[serde(default)]
    pub mkcert_path: String,
    #[serde(default)]
    pub ca_cert_path: String,
    #[serde(default)]
    pub ca_exists: bool,
    #[serde(default)]
    pub ca_trusted: bool,
    #[serde(default)]
    pub keystore_path: String,
    #[serde(default)]
    pub keystore_exists: bool,
    #[serde(default)]
    pub trust_command: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HttpsSetupResult {
    #[serde(default)]
    pub ok: bool,
    #[serde(default)]
    pub mode: String,
    #[serde(default)]
    pub keystore_path: String,
    #[serde(default)]
    pub keystore_pass: String,
    #[serde(default)]
    pub keystore_alias: String,
    #[serde(default)]
    pub ca_cert_path: String,
    #[serde(default)]
    pub ca_trusted: bool,
    #[serde(default)]
    pub trust_command: String,
    #[serde(default)]
    pub steps: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileEntryItem {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    #[serde(default)]
    pub size: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListFilesResult {
    pub dir: String,
    pub entries: Vec<FileEntryItem>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectScan {
    pub project_root: String,
    pub project_name: String,
    pub artifacts: Vec<DetectedArtifact>,
    pub module_paths: Vec<String>,
    pub build_tool: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImportedIdeaConfig {
    pub name: String,
    pub server_hint: String,
    pub jre_home: String,
    pub catalina_base: String,
    pub http_port: Option<u16>,
    pub admin_port: Option<u16>,
    pub ajp_port: Option<u16>,
    pub ssl_port: Option<u16>,
    pub vm_options: String,
    pub extra_classpath: Vec<String>,
    pub env_vars: BTreeMap<String, String>,
    pub pass_parent_envs: bool,
    pub allow_multiple_instances: bool,
    pub deploy_tomcat_apps: bool,
    pub preserve_sessions: bool,
    pub deployments: Vec<DeploymentSpec>,
}

fn default_http_port() -> u16 {
    8080
}
fn default_admin_port() -> u16 {
    8005
}
fn default_ajp_port() -> u16 {
    8009
}
fn default_ssl_port() -> u16 {
    8443
}
fn default_cache_max_size() -> u32 {
    102400
}
fn default_context_path() -> String {
    "/".to_owned()
}
fn default_dot() -> String {
    ".".to_owned()
}
fn default_uri_encoding() -> String {
    "UTF-8".to_owned()
}
fn default_vm_options() -> String {
    "-Dfile.encoding=UTF-8".to_owned()
}
fn default_true() -> bool {
    true
}

pub fn validate_port(port: u16, label: &str) -> Result<u16, String> {
    if port == 0 {
        return Err(format!("{label} must be between 1 and 65535"));
    }
    Ok(port)
}

pub fn validate_config(cfg: &SmartTomcatProConfig) -> Result<(), String> {
    if cfg.name.trim().is_empty() {
        return Err("Configuration name is required".to_owned());
    }
    validate_port(cfg.http_port, "HTTP port")?;
    if cfg.ajp_enabled {
        validate_port(cfg.ajp_port, "AJP port")?;
    }
    if cfg.ssl_enabled {
        validate_port(cfg.ssl_port, "HTTPs port")?;
    }
    let active: Vec<&DeploymentSpec> = cfg.active_deployments();
    if active.is_empty() && !cfg.deploy_tomcat_apps {
        return Err("At least one active deployment (or 'Deploy applications configured in Tomcat instance') is required".to_owned());
    }
    let mut seen_contexts = BTreeSet::new();
    for dep in active {
        if dep.source_path.trim().is_empty() {
            return Err(format!("Deployment '{}' has an empty source path", dep.name));
        }
        let norm = normalize_context_path(&dep.context_path);
        if !seen_contexts.insert(norm.clone()) {
            return Err(format!("Duplicate active context path: {norm}"));
        }
    }
    Ok(())
}

pub fn min_jdk_for_tomcat(tomcat_major: u32) -> u32 {
    match tomcat_major {
        11 => 17,
        10 => 11,
        9 => 8,
        8 => 8,
        7 => 7,
        _ => 8,
    }
}

pub fn normalize_context_path(raw: &str) -> String {
    let mut trimmed = raw.trim().to_owned();
    if trimmed.is_empty() || trimmed == "/" {
        return "/".to_owned();
    }
    while trimmed.ends_with('/') && trimmed.len() > 1 {
        trimmed.pop();
    }
    if !trimmed.starts_with('/') {
        trimmed.insert(0, '/');
    }
    trimmed
}

pub fn context_xml_filename(context_path: &str) -> String {
    let norm = normalize_context_path(context_path);
    if norm == "/" {
        "ROOT.xml".to_owned()
    } else {
        format!("{}.xml", norm[1..].replace('/', "#"))
    }
}

pub fn build_deployment_url(cfg: &SmartTomcatProConfig, context_path: &str) -> String {
    let ctx = normalize_context_path(context_path);
    let suffix = if ctx == "/" {
        "/".to_owned()
    } else {
        format!("{ctx}/")
    };
    if cfg.ssl_enabled && cfg.ssl_port > 0 {
        format!("https://localhost:{}{}", cfg.ssl_port, suffix)
    } else {
        format!("http://localhost:{}{}", cfg.http_port, suffix)
    }
}

pub fn build_app_url(cfg: &SmartTomcatProConfig) -> String {
    build_deployment_url(cfg, &cfg.primary_context_path())
}

pub fn build_all_app_urls(cfg: &SmartTomcatProConfig) -> Vec<String> {
    let active = cfg.active_deployments();
    if active.is_empty() {
        vec![build_deployment_url(cfg, "/")]
    } else {
        active
            .into_iter()
            .map(|d| build_deployment_url(cfg, &d.context_path))
            .collect()
    }
}

/// Ensures `cfg-<sanitized>` always satisfies OpenIDEA `validate_item_id` (`[a-z0-9][a-z0-9._-]*`, <= 64 chars).
pub fn sanitize_config_id(raw: &str) -> String {
    let mut out = String::new();
    for ch in raw.chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_alphanumeric() || matches!(lower, '.' | '_' | '-') {
            out.push(lower);
        } else if !out.ends_with('-') {
            out.push('-');
        }
        if out.len() >= 48 {
            break;
        }
    }
    let trimmed = out.trim_matches(|c| c == '-' || c == '.' || c == '_');
    if trimmed.is_empty() {
        "default".to_owned()
    } else if !trimmed.chars().next().is_some_and(|c| c.is_ascii_alphanumeric()) {
        format!("c{trimmed}")
    } else {
        trimmed.to_owned()
    }
}

pub fn stable_hash_hex(input: &str) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in input.as_bytes() {
        hash ^= u64::from(*b);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

/// Splits JVM VM options respecting single/double quotes and backslash escapes.
pub fn parse_vm_options(raw: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_single = false;
    let mut in_double = false;
    let mut chars = raw.chars().peekable();

    while let Some(ch) = chars.next() {
        match ch {
            '\\' if !in_single => {
                if let Some(next) = chars.next() {
                    cur.push(next);
                }
            }
            '\'' if !in_double => {
                in_single = !in_single;
            }
            '"' if !in_single => {
                in_double = !in_double;
            }
            c if c.is_whitespace() && !in_single && !in_double => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            c => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

pub fn is_commonly_inherited_env(name: &str) -> bool {
    let upper = name.trim().to_ascii_uppercase();
    if upper.is_empty() || upper.starts_with("LC_") || upper.starts_with("XDG_") {
        return true;
    }
    matches!(
        upper.as_str(),
        "PATH"
            | "HOME"
            | "USER"
            | "LOGNAME"
            | "SHELL"
            | "TMPDIR"
            | "TEMP"
            | "TMP"
            | "LANG"
            | "LANGUAGE"
            | "JAVA_HOME"
            | "JRE_HOME"
            | "JDK_HOME"
            | "CATALINA_HOME"
            | "CATALINA_BASE"
            | "CLASSPATH"
            | "JAVA_TOOL_OPTIONS"
            | "PWD"
            | "OLDPWD"
            | "SHLVL"
            | "TERM"
            | "TZ"
            | "DISPLAY"
            | "WAYLAND_DISPLAY"
            | "HOMEBREW_PREFIX"
            | "COMSPEC"
            | "SYSTEMROOT"
            | "WINDIR"
            | "APPDATA"
            | "LOCALAPPDATA"
            | "USERPROFILE"
            | "PROGRAMFILES"
            | "PROGRAMFILES(X86)"
            | "OS"
            | "NUMBER_OF_PROCESSORS"
            | "COMPUTERNAME"
            | "USERNAME"
            | "SSH_AUTH_SOCK"
            | "__CF_USER_TEXT_ENCODING"
            | "LD_PRELOAD"
            | "LD_AUDIT"
            | "LD_LIBRARY_PATH"
            | "DYLD_INSERT_LIBRARIES"
            | "DYLD_LIBRARY_PATH"
            | "DYLD_FRAMEWORK_PATH"
            | "DYLD_FALLBACK_LIBRARY_PATH"
            | "DYLD_FALLBACK_FRAMEWORK_PATH"
    )
}

pub fn filter_safe_launch_env(
    env_vars: &BTreeMap<String, String>,
) -> (Vec<(String, String)>, BTreeMap<String, String>) {
    let mut safe = Vec::new();
    let mut child_overrides = BTreeMap::new();
    for (k, v) in env_vars {
        let key = k.trim();
        if key.is_empty()
            || key.len() > 256
            || key.contains(['=', '\0'])
            || key.chars().any(char::is_whitespace)
        {
            continue;
        }
        if v.len() > 32768 || v.contains('\0') {
            continue;
        }
        if is_commonly_inherited_env(key) || safe.len() >= 64 {
            child_overrides.insert(key.to_owned(), v.clone());
        } else {
            safe.push((key.to_owned(), v.clone()));
        }
    }
    (safe, child_overrides)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_duplicate_contexts_and_optional_admin_port() {
        let mut cfg = SmartTomcatProConfig {
            id: "c1".into(),
            name: "Tomcat 10".into(),
            project_root: "/proj".into(),
            server_id: "srv1".into(),
            jre_home: String::new(),
            catalina_base: String::new(),
            http_port: 8080,
            admin_port: 0, // Allowed in SmartTomcat Pro!
            ajp_enabled: false,
            ajp_port: 8009,
            ssl_enabled: false,
            ssl_port: 8443,
            ssl_keystore_path: String::new(),
            ssl_keystore_pass: String::new(),
            ssl_keystore_alias: String::new(),
            uri_encoding: "UTF-8".into(),
            vm_options: String::new(),
            env_vars: BTreeMap::new(),
            pass_parent_envs: true,
            extra_classpath: vec![],
            reloadable: true,
            allow_linking: false,
            caching_allowed: true,
            cache_max_size: 102400,
            open_browser: false,
            deploy_tomcat_apps: false,
            preserve_sessions: false,
            allow_multiple_instances: false,
            clean_work_dir: false,
            include_provided: false,
            preserve_custom_conf: false,
            deployments: vec![
                DeploymentSpec {
                    id: "d1".into(),
                    active: true,
                    kind: DeploymentKind::Directory,
                    name: "web1".into(),
                    source_path: "app1/src/main/webapp".into(),
                    context_path: "/app".into(),
                    module_path: "app1".into(),
                    module_key: String::new(),
                    artifact_id: String::new(),
                    context_xml_path: String::new(),
                },
                DeploymentSpec {
                    id: "d2".into(),
                    active: true,
                    kind: DeploymentKind::War,
                    name: "web2.war".into(),
                    source_path: "app2/target/web2.war".into(),
                    context_path: "app/".into(),
                    module_path: "app2".into(),
                    module_key: String::new(),
                    artifact_id: String::new(),
                    context_xml_path: String::new(),
                },
            ],
            before_launch_tasks: vec![],
        };
        assert!(validate_config(&cfg).is_err());
        cfg.deployments[1].context_path = "/api".into();
        assert!(validate_config(&cfg).is_ok());
    }

    #[test]
    fn context_path_and_jdk_requirements() {
        assert_eq!(normalize_context_path(""), "/");
        assert_eq!(normalize_context_path("shop/"), "/shop");
        assert_eq!(context_xml_filename("/api/v1/"), "api#v1.xml");
        assert_eq!(min_jdk_for_tomcat(11), 17);
        assert_eq!(min_jdk_for_tomcat(10), 11);
        assert_eq!(min_jdk_for_tomcat(9), 8);
    }
}
