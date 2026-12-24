pub mod console_rules;
pub mod gutter;
pub mod launcher;
pub mod model;
pub mod scanner;
pub mod services;
pub mod xml_gen;

use crate::console_rules::smart_tomcat_console_rules;
use crate::gutter::{ActiveGutterSession, compute_gutter_actions_with_state};
use crate::launcher::{
    MIN_BUILD_BUDGET_MS, MIN_PROBE_BUDGET_MS, MIN_SCAN_BUDGET_MS, build_before_launch,
    build_java_boot_args, clean_cache, default_tomcat_install_dir, detect_ide_jdks, detect_jdks,
    detect_servers, download_tomcat, effective_catalina_base, ensure_call_budget,
    ensure_launcher_jar, format_plugin_stop_command, has_call_budget, https_setup, https_status,
    is_path_inside_project, join_host_path, launch_spec_path, list_files_in_dir,
    list_tomcat_versions, materialize_config, parse_java_major_version, preview_config,
    probe_server, read_logs, read_tomcat_users, stop_server, write_launch_spec,
};
use crate::model::{
    BeforeLaunchTask, BeforeLaunchTaskKind, BeforeLaunchTaskSpec, DependencyCoord,
    DeploymentKind, DeploymentLaunchSpec, DeploymentPreview, DeploymentSpec, JdkInfo, LaunchSpec,
    PreviewResult, ProjectScan, RunningSession, SmartTomcatProConfig, TomcatServer, TomcatUser,
    build_all_app_urls, build_app_url, build_deployment_url, context_xml_filename,
    filter_safe_launch_env, normalize_context_path, sanitize_config_id, stable_hash_hex,
    validate_config,
};
use crate::scanner::{
    collect_build_dependencies, find_artifact_for_path, import_idea_smart_tomcat_configs,
    relative_path, scan_project_artifacts,
};
use crate::services::{build_status_bar, render_service_details, render_services_view};
use crate::xml_gen::{
    generate_context_xml_preview, generate_tomcat_users_xml_preview, summarize_server_xml_ports,
};

use openidea_plugin::details::{Details, Tab};
use openidea_plugin::execution::RunConfigDraft;
use openidea_plugin::language_features::{Document as LangDoc, GutterAction, LanguageFeatures};
use openidea_plugin::views::{View, ViewEvent, Viewport, Views};
use openidea_plugin::{
    ConsoleLinkRule, Context, Debugger, Error, Event, EventKind, FileDialog, FileFilter,
    Invocation, LaunchConfigurations, NotificationLevel, PickItem, Plugin,
    PluginLaunchConfiguration, PluginRunConfiguration, Project, RunAnything, RunAnythingItem,
    SubscriptionOptions, host, register_plugin,
};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

const STORAGE_SERVERS_KEY: &str = "smartTomcatPro.servers.v1";
const STORAGE_CONFIGS_KEY: &str = "smartTomcatPro.configs.v1";
const STORAGE_CONSOLE_HIGHLIGHT_KEY: &str = "smartTomcatPro.consoleHighlightOverride";
const STORAGE_CONFIGURE_TIP_DISMISSED_KEY: &str = "smartTomcatPro.configureTipDismissed";
const STATUS_BAR_ID: &str = "smart-tomcat-pro-status";
const RUNNER_CONFIG_ID: &str = "smart-tomcat-pro-runner";
const VIEW_PANEL_ID: &str = "smart-tomcat-pro";
const VIEW_RUN_CONFIG_ID: &str = "smart-tomcat-pro-config";
const VIEW_SERVICES_ID: &str = "smart-tomcat-pro-services";
const VIEW_SERVER_MANAGER_ID: &str = "server-manager";
const VIEW_HTTPS_WIZARD_ID: &str = "https-wizard";
const RUN_CONFIG_TYPE_ID: &str = "smart-tomcat-pro-config";
const JAVA_DEBUG_ADAPTER_ID: &str = "java-debug";

#[derive(Default, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct RunConfigSnapshotInput {
    #[serde(default)]
    id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    #[allow(dead_code)]
    kind: String,
    #[serde(default)]
    mode: Option<String>,
    #[serde(default)]
    params: BTreeMap<String, String>,
    #[serde(default)]
    #[allow(dead_code)]
    env: BTreeMap<String, String>,
    #[serde(default)]
    #[allow(dead_code)]
    cwd: Option<String>,
    #[serde(default)]
    allow_parallel: bool,
    #[serde(default)]
    project_root: Option<String>,
    #[serde(default)]
    #[allow(dead_code)]
    debug_adapter: Option<String>,
    #[serde(default)]
    #[allow(dead_code)]
    detected: bool,
}

struct ActiveDetachedTask {
    task: host::Task,
    project_root: Option<String>,
    config_id: Option<String>,
    operation_id: Option<String>,
}

#[derive(Default)]
pub struct SmartTomcatProPlugin {
    servers: Vec<TomcatServer>,
    configs: Vec<SmartTomcatProConfig>,
    jdks: Vec<JdkInfo>,
    sessions: Vec<RunningSession>,
    scans: BTreeMap<String, ProjectScan>,
    previews: BTreeMap<String, PreviewResult>,
    logs_cache: BTreeMap<String, String>,
    active_tasks: BTreeMap<String, ActiveDetachedTask>,
    console_highlight_override: Option<bool>,
    configure_tip_dismissed: bool,
    pending_panel_action: Option<Value>,
    last_project_root: Option<String>,
    java_major: Option<u32>,
    next_seq: u64,
    storage_loaded: bool,
}

fn effective_locale() -> String {
    match host::setting_string("language").as_deref() {
        Some("zh-CN") => "zh-CN".to_owned(),
        Some("en") => "en".to_owned(),
        _ => host::locale(),
    }
}

fn is_zh_locale(locale: &str) -> bool {
    locale.to_ascii_lowercase().starts_with("zh")
}

fn is_zh() -> bool {
    is_zh_locale(&effective_locale())
}

impl SmartTomcatProPlugin {
    fn ensure_storage_loaded(&mut self) {
        if self.storage_loaded {
            return;
        }
        self.storage_loaded = true;
        if let Ok(Some(raw)) = host::storage::get(STORAGE_SERVERS_KEY)
            && let Ok(list) = serde_json::from_str::<Vec<TomcatServer>>(&raw)
        {
            self.servers = list;
        }
        if let Ok(Some(raw)) = host::storage::get(STORAGE_CONFIGS_KEY)
            && let Ok(list) = serde_json::from_str::<Vec<SmartTomcatProConfig>>(&raw)
        {
            self.configs = list;
        }
        if let Ok(Some(raw)) = host::storage::get(STORAGE_CONSOLE_HIGHLIGHT_KEY) {
            self.console_highlight_override = match raw.as_str() {
                "true" => Some(true),
                "false" => Some(false),
                _ => None,
            };
        }
        if let Ok(Some(raw)) = host::storage::get(STORAGE_CONFIGURE_TIP_DISMISSED_KEY) {
            self.configure_tip_dismissed = raw == "true";
        }
    }

    fn notify_run_configs_changed(project: Option<&Project>) {
        let _ = host::refresh_run_configurations(project);
    }

    fn persist_servers(&self) {
        if let Ok(raw) = serde_json::to_string(&self.servers) {
            let _ = host::storage::set(STORAGE_SERVERS_KEY, &raw);
        }
        Self::notify_run_configs_changed(None);
    }

    fn persist_configs(&self) {
        if let Ok(raw) = serde_json::to_string(&self.configs) {
            let _ = host::storage::set(STORAGE_CONFIGS_KEY, &raw);
        }
        Self::notify_run_configs_changed(None);
    }

    fn persist_console_override(&self) {
        match self.console_highlight_override {
            Some(v) => {
                let _ = host::storage::set(
                    STORAGE_CONSOLE_HIGHLIGHT_KEY,
                    if v { "true" } else { "false" },
                );
            }
            None => {
                let _ = host::storage::delete(STORAGE_CONSOLE_HIGHLIGHT_KEY);
            }
        }
    }

    fn is_console_highlighting_enabled(&self) -> bool {
        self.console_highlight_override
            .unwrap_or_else(|| host::setting_bool("consoleHighlighting").unwrap_or(true))
    }

    fn sync_console_rules(&self) {
        if self.is_console_highlighting_enabled() {
            let _ = host::set_console_rules(&smart_tomcat_console_rules());
            let links = vec![
                ConsoleLinkRule::new(
                    r#"https?://(localhost|127\.0\.0\.1|\[::1\]):[0-9]{1,5}[^\s"'<>]*"#,
                    "open-browser",
                )
                .tooltip("Open SmartTomcat Pro URL in browser"),
            ];
            let _ = host::set_console_links(&links);
        } else {
            let _ = host::set_console_rules(&[]);
            let _ = host::set_console_links(&[]);
        }
    }

    fn next_id(&mut self, prefix: &str) -> String {
        self.next_seq += 1;
        format!("{prefix}-{}", self.next_seq)
    }

    fn make_task_id(kind: &str, key: &str) -> String {
        let sanitized = sanitize_config_id(key);
        let raw = format!("{kind}:{sanitized}");
        if raw.len() <= 128 {
            raw
        } else {
            raw[..128].to_owned()
        }
    }

    fn start_tracked_task(
        &mut self,
        id: &str,
        title: &str,
        project_root: Option<String>,
        config_id: Option<String>,
    ) -> Option<host::Task> {
        self.active_tasks.remove(id);
        match host::begin_detached_task(id, title) {
            Ok(task) => {
                self.active_tasks.insert(
                    id.to_owned(),
                    ActiveDetachedTask {
                        task,
                        project_root,
                        config_id,
                        operation_id: None,
                    },
                );
                None
            }
            Err(_) => Some(host::begin_task(title, true)),
        }
    }

    fn report_tracked_task(&self, id: &str, done: u32, total: Option<u32>, message: Option<&str>) {
        if let Some(entry) = self.active_tasks.get(id) {
            entry.task.report(done, total, message);
        }
    }

    fn is_tracked_task_cancelled(&self, id: &str) -> bool {
        self.active_tasks
            .get(id)
            .is_some_and(|entry| entry.task.is_cancelled())
    }

    fn finish_tracked_task(&mut self, id: &str) {
        self.active_tasks.remove(id);
    }

    fn finish_tasks_for_config(&mut self, config_id: &str) {
        self.active_tasks
            .retain(|_, t| t.config_id.as_deref() != Some(config_id));
    }

    fn finish_tasks_for_operation(&mut self, operation_id: &str) {
        self.active_tasks
            .retain(|_, t| t.operation_id.as_deref() != Some(operation_id));
    }

    fn finish_tasks_for_project(&mut self, project_root: &str) {
        self.active_tasks
            .retain(|_, t| t.project_root.as_deref() != Some(project_root));
    }

    fn parse_cancelled_task_id(data: &str) -> Option<String> {
        if let Ok(val) = serde_json::from_str::<Value>(data) {
            if let Some(id) = val.as_str() {
                let trimmed = id.trim();
                if !trimmed.is_empty() {
                    return Some(trimmed.to_owned());
                }
            }
            if let Some(id) = val.get("id").and_then(Value::as_str) {
                let trimmed = id.trim();
                if !trimmed.is_empty() {
                    return Some(trimmed.to_owned());
                }
            }
        }
        let trimmed = data.trim().trim_matches('"');
        (!trimmed.is_empty()).then(|| trimmed.to_owned())
    }

    fn resolve_project(&mut self, ctx: Option<&Invocation<'_>>) -> Option<Project> {
        if let Some(c) = ctx
            && let Some(p) = c.project()
        {
            if let Ok(root) = p.root() {
                self.last_project_root = Some(root);
            }
            return Some(p);
        }
        if let Some(c) = ctx
            && let Some(ed) = c.editor()
            && let Some(p) = host::project_of(&ed.path())
        {
            if let Ok(root) = p.root() {
                self.last_project_root = Some(root);
            }
            return Some(p);
        }
        if let Some(p) = host::invoking_project() {
            if let Ok(root) = p.root() {
                self.last_project_root = Some(root);
            }
            return Some(p);
        }
        if let Ok(list) = host::projects()
            && let Some(first) = list.into_iter().next()
        {
            if let Ok(root) = first.root() {
                self.last_project_root = Some(root);
            }
            return Some(first);
        }
        None
    }

    fn current_project_root(&self) -> String {
        if let Some(root) = &self.last_project_root {
            return root.clone();
        }
        if let Ok(list) = host::projects()
            && let Some(first) = list.into_iter().next()
            && let Ok(root) = first.root()
        {
            return root;
        }
        String::new()
    }

    fn ensure_scanned(&mut self, ctx: Option<&Invocation<'_>>, force: bool) -> Option<String> {
        let project = self.resolve_project(ctx)?;
        let root = project.root().ok()?;
        let auto_detect = host::setting_bool("autoDetectWebapps").unwrap_or(true);
        if (force || !self.scans.contains_key(&root)) && has_call_budget(MIN_SCAN_BUDGET_MS) {
            let scan = scan_project_artifacts(&project, auto_detect);
            self.scans.insert(root.clone(), scan);
        }
        Some(root)
    }

    fn host_java_is_9_or_newer(&mut self, project: Option<&Project>) -> bool {
        if let Some(major) = self.java_major {
            return major >= 9;
        }
        if !has_call_budget(MIN_PROBE_BUDGET_MS) {
            return false;
        }
        let cmd = openidea_plugin::host::Command::new("java").arg("-version");
        let probed = host::run_command(&cmd, project, None).ok().and_then(|out| {
            let combined = format!("{}\n{}", out.stderr, out.stdout);
            parse_java_major_version(&combined)
        });
        if let Some(major) = probed {
            self.java_major = Some(major);
            return major >= 9;
        }
        false
    }

    fn stop_config_instance(
        &mut self,
        config_id: &str,
        proj: Option<&Project>,
    ) -> Result<(), Error> {
        let active_ops: Vec<String> = self
            .sessions
            .iter()
            .filter(|s| s.config_id == config_id && !s.operation_id.trim().is_empty())
            .map(|s| s.operation_id.clone())
            .collect();
        let mut stopped_via_host = false;
        for op_id in &active_ops {
            if host::stop_run(op_id).is_ok() {
                stopped_via_host = true;
            }
        }
        if !stopped_via_host
            && let Some(cfg) = self.configs.iter().find(|c| c.id == config_id).cloned()
            && cfg.admin_port > 0
        {
            let wait_port = if cfg.ssl_enabled {
                cfg.ssl_port
            } else {
                cfg.http_port
            };
            stop_server(cfg.admin_port, Some(wait_port), proj)?;
        }
        self.sessions.retain(|s| s.config_id != config_id);
        self.finish_tasks_for_config(config_id);
        Ok(())
    }

    fn upsert_native_run_config(&self, cfg: &SmartTomcatProConfig) -> Result<String, Error> {
        let draft = RunConfigDraft {
            id: Some(format!("cfg-{}", sanitize_config_id(&cfg.id))),
            type_id: RUN_CONFIG_TYPE_ID.to_owned(),
            name: if cfg.name.trim().is_empty() {
                "SmartTomcat Pro".to_owned()
            } else {
                cfg.name.clone()
            },
            command: Some("java".to_owned()),
            args: Vec::new(),
            cwd: None,
            env: Vec::new(),
            params: vec![
                ("configId".to_owned(), cfg.id.clone()),
                (
                    "configJson".to_owned(),
                    serde_json::to_string(cfg).unwrap_or_default(),
                ),
            ],
            allow_parallel: cfg.allow_multiple_instances,
        };
        host::upsert_run_configuration(&draft)
    }

    fn ensure_jdks_loaded(&mut self, project: Option<&Project>, force: bool) {
        if (force || self.jdks.is_empty())
            && let Ok(list) = detect_jdks(project)
        {
            self.jdks = list;
        }
    }

    fn configs_for_root(&self, root: &str) -> Vec<SmartTomcatProConfig> {
        if root.is_empty() {
            return self.configs.clone();
        }
        self.configs
            .iter()
            .filter(|c| c.project_root.is_empty() || c.project_root == root)
            .cloned()
            .collect()
    }

    fn default_server(&self) -> Option<&TomcatServer> {
        self.servers
            .iter()
            .find(|s| s.is_default)
            .or_else(|| self.servers.first())
    }

    fn sync_ui_surfaces(&mut self, root: Option<&str>) {
        let active_root = root
            .map(str::to_owned)
            .unwrap_or_else(|| self.current_project_root());
        let cfgs = self.configs_for_root(&active_root);
        let (item, menu) = build_status_bar(&cfgs, &self.sessions, is_zh());
        let _ = host::set_status_item_menu(STATUS_BAR_ID, &item, &menu);
        let badge = (!self.sessions.is_empty()).then(|| self.sessions.len().to_string());
        let _ = host::set_view_badge("smart-tomcat-pro", badge.as_deref());
        host::refresh_view("smart-tomcat-pro-services");
        self.push_snapshot_to_webview(&active_root);
    }

    fn push_snapshot_to_webview(&self, root: &str) {
        let snapshot = self.build_snapshot_json(root);
        let payload = json!({
            "op": "snapshot",
            "locale": effective_locale(),
            "snapshot": snapshot,
        })
        .to_string();
        let _ = host::post_view_message(VIEW_PANEL_ID, &payload);
        let _ = host::post_view_message(VIEW_RUN_CONFIG_ID, &payload);
    }

    fn extract_detected_cfg_key(raw_id: &str) -> Option<&str> {
        let trimmed = raw_id
            .strip_prefix("workspace:")
            .and_then(|s| s.split_once(':'))
            .map_or(raw_id, |(_, rest)| rest);
        trimmed
            .strip_prefix("plugin:ruyimg.smart-tomcat-pro:cfg-")
            .or_else(|| trimmed.strip_prefix("cfg-"))
    }

    fn resolve_project_for_root(&mut self, root: &str, ctx: Option<&Invocation<'_>>) -> Option<Project> {
        if let Some(proj) = self.resolve_project(ctx)
            && proj.root().ok().as_deref() == Some(root)
        {
            return Some(proj);
        }
        if !root.is_empty() {
            if let Some(p) = host::project_of(root) {
                self.last_project_root = Some(root.to_owned());
                return Some(p);
            }
            if let Ok(list) = host::projects()
                && let Some(found) = list
                    .into_iter()
                    .find(|p| p.root().ok().as_deref() == Some(root))
            {
                self.last_project_root = Some(root.to_owned());
                return Some(found);
            }
        }
        self.resolve_project(ctx)
    }

    fn build_ephemeral_config_for_root(&self, root: &str) -> SmartTomcatProConfig {
        let scan = self.scans.get(root).cloned().unwrap_or_default();
        let artifact = scan
            .artifacts
            .iter()
            .find(|a| a.kind == DeploymentKind::Directory)
            .or_else(|| scan.artifacts.first())
            .cloned();
        let default_http = host::setting_number("defaultHttpPort")
            .map(|n| n as u16)
            .filter(|&p| p > 0)
            .unwrap_or(8080);
        let default_admin = host::setting_number("defaultAdminPort")
            .map(|n| n as u16)
            .unwrap_or(8005);
        let default_vm = host::setting_string("defaultVmOptions")
            .unwrap_or_else(|| "-Dfile.encoding=UTF-8".to_owned());
        let open_browser = host::setting_bool("autoOpenBrowser").unwrap_or(false);
        let before_raw = host::setting_string("defaultBeforeLaunchBuild")
            .unwrap_or_else(|| "auto".to_owned());
        let server_id = self
            .default_server()
            .map(|s| s.id.clone())
            .unwrap_or_default();

        let dep = match artifact {
            Some(art) => DeploymentSpec {
                id: "dep-1".to_owned(),
                active: true,
                kind: art.kind,
                name: art.name,
                source_path: art.source_path,
                context_path: normalize_context_path(&art.suggested_context_path),
                module_path: art.module_path,
                module_key: art.module_key,
                artifact_id: art.id,
                context_xml_path: String::new(),
            },
            None => DeploymentSpec {
                id: "dep-1".to_owned(),
                active: true,
                kind: DeploymentKind::Directory,
                name: "webapp".to_owned(),
                source_path: "src/main/webapp".to_owned(),
                context_path: "/".to_owned(),
                module_path: ".".to_owned(),
                module_key: String::new(),
                artifact_id: String::new(),
                context_xml_path: String::new(),
            },
        };

        let before_launch_tasks = BeforeLaunchTaskKind::from_legacy_build(&before_raw)
            .map(|kind| {
                vec![BeforeLaunchTask {
                    id: "task-1".to_owned(),
                    enabled: true,
                    kind: kind.clone(),
                    label: match kind {
                        BeforeLaunchTaskKind::AutoBuild => "Build".to_owned(),
                        BeforeLaunchTaskKind::MavenGoal => "Maven compile".to_owned(),
                        BeforeLaunchTaskKind::GradleTask => "Gradle classes".to_owned(),
                        BeforeLaunchTaskKind::CleanWork => "Clean work dir".to_owned(),
                    },
                    module_path: dep.module_path.clone(),
                    goal_or_task: match kind {
                        BeforeLaunchTaskKind::MavenGoal => "compile".to_owned(),
                        BeforeLaunchTaskKind::GradleTask => "classes".to_owned(),
                        _ => String::new(),
                    },
                }]
            })
            .unwrap_or_default();

        SmartTomcatProConfig {
            id: "cfg-native".to_owned(),
            name: "SmartTomcat Pro".to_owned(),
            project_root: root.to_owned(),
            server_id,
            jre_home: String::new(),
            catalina_base: String::new(),
            http_port: default_http,
            admin_port: default_admin,
            ajp_enabled: false,
            ajp_port: 8009,
            ssl_enabled: false,
            ssl_port: 8443,
            ssl_keystore_path: String::new(),
            ssl_keystore_pass: String::new(),
            ssl_keystore_alias: String::new(),
            uri_encoding: "UTF-8".to_owned(),
            vm_options: default_vm,
            env_vars: BTreeMap::new(),
            pass_parent_envs: true,
            extra_classpath: Vec::new(),
            reloadable: true,
            allow_linking: false,
            caching_allowed: true,
            cache_max_size: 102400,
            open_browser,
            deploy_tomcat_apps: false,
            preserve_sessions: false,
            allow_multiple_instances: false,
            clean_work_dir: false,
            include_provided: false,
            preserve_custom_conf: false,
            deployments: vec![dep],
            before_launch_tasks,
        }
    }

    fn cmd_prepare_run_config(
        &mut self,
        ctx: &Invocation<'_>,
        arg: Option<&str>,
    ) -> Result<Option<String>, Error> {
        let raw = arg
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| Error::Invalid("Missing run configuration snapshot".into()))?;
        let snap: RunConfigSnapshotInput = serde_json::from_str(raw)
            .map_err(|e| Error::Invalid(format!("Invalid run configuration snapshot: {e}")))?;

        let snap_root = snap
            .project_root
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned);
        let project = match &snap_root {
            Some(r) => self.resolve_project_for_root(r, Some(ctx)),
            None => self.resolve_project(Some(ctx)),
        };
        let scanned_root = project
            .as_ref()
            .and_then(|p| p.root().ok())
            .or_else(|| self.ensure_scanned(Some(ctx), false));
        let eff_root = snap_root
            .or(scanned_root)
            .unwrap_or_else(|| self.current_project_root());
        if let Some(p) = project.as_ref()
            && !eff_root.is_empty()
            && !self.scans.contains_key(&eff_root)
            && has_call_budget(MIN_SCAN_BUDGET_MS)
        {
            let auto_detect = host::setting_bool("autoDetectWebapps").unwrap_or(true);
            self.scans
                .insert(eff_root.clone(), scan_project_artifacts(p, auto_detect));
        }

        let mut cfg = if let Some(cfg_json) = snap.params.get("configJson")
            && let Ok(parsed) = serde_json::from_str::<SmartTomcatProConfig>(cfg_json)
        {
            parsed
        } else if let Some(cfg_id) = snap.params.get("configId")
            && let Some(found) = self.configs.iter().find(|c| c.id == *cfg_id).cloned()
        {
            let mut found = found;
            found.allow_multiple_instances = snap.allow_parallel || found.allow_multiple_instances;
            found
        } else if let Some(key) = Self::extract_detected_cfg_key(&snap.id)
            && let Some(found) = self
                .configs
                .iter()
                .find(|c| sanitize_config_id(&c.id) == key || c.id == key)
                .cloned()
        {
            let mut found = found;
            found.allow_multiple_instances = snap.allow_parallel || found.allow_multiple_instances;
            found
        } else {
            let mut fallback = self.build_ephemeral_config_for_root(&eff_root);
            fallback.allow_multiple_instances = snap.allow_parallel;
            fallback
        };

        if !snap.name.trim().is_empty() {
            cfg.name = snap.name.clone();
        }
        if cfg.project_root.trim().is_empty() {
            cfg.project_root = eff_root.clone();
        }
        if cfg.id.trim().is_empty() {
            cfg.id = if !snap.id.trim().is_empty() {
                format!("native-{}", sanitize_config_id(&snap.id))
            } else {
                "cfg-native".to_owned()
            };
        }

        validate_config(&cfg).map_err(Error::Invalid)?;
        self.validate_catalina_base_not_home(&cfg)
            .map_err(Error::Invalid)?;
        ensure_call_budget(MIN_PROBE_BUDGET_MS, "prepare-run-config")?;

        let prepare_title = if is_zh() {
            format!("正在准备运行配置：{}", cfg.name)
        } else {
            format!("Preparing Tomcat configuration: {}", cfg.name)
        };
        let task = host::begin_task(&prepare_title, true);
        task.report(1, Some(3), Some("Ensuring launcher JAR..."));

        let (plugin_dir, launcher_jar) = ensure_launcher_jar()?;
        if task.is_cancelled() {
            return Err(Error::Cancelled);
        }
        task.report(2, Some(3), Some("Building launch specification..."));
        let apply_env_in_child = !cfg.env_vars.is_empty() || !cfg.pass_parent_envs;
        let (server, catalina_base, mut spec) =
            self.prepare_spec_for_config(&cfg, project.as_ref(), &eff_root, apply_env_in_child)?;
        let is_debug_mode = snap
            .mode
            .as_deref()
            .is_some_and(|m| m.eq_ignore_ascii_case("debug"));
        let has_ide_default_jdk = project
            .as_ref()
            .is_some_and(|p| detect_ide_jdks(p).iter().any(|d| d.id == "ide-project-default"));
        let needs_child_debug = is_debug_mode
            && (!cfg.jre_home.trim().is_empty()
                || apply_env_in_child
                || !spec.child_env_overrides.is_empty()
                || has_ide_default_jdk);
        if needs_child_debug {
            spec.debug_child = true;
        }
        let spec_path = write_launch_spec(&plugin_dir, &spec)?;
        if task.is_cancelled() {
            return Err(Error::Cancelled);
        }
        task.report(3, Some(3), Some("Probing JVM arguments..."));
        let add_opens = self.host_java_is_9_or_newer(project.as_ref());
        let boot_args = build_java_boot_args(
            &launcher_jar,
            &server,
            &cfg,
            &catalina_base,
            &spec_path,
            add_opens,
        );
        let (safe_env_vec, _) = filter_safe_launch_env(&cfg.env_vars);
        let safe_env: BTreeMap<String, String> = safe_env_vec.into_iter().collect();
        let wait_port = if cfg.ssl_enabled {
            cfg.ssl_port
        } else {
            cfg.http_port
        };
        let stop_command = format_plugin_stop_command(&launcher_jar, cfg.admin_port, Some(wait_port));

        let mut patch = json!({
            "command": "java",
            "args": boot_args,
            "cwd": Value::Null,
            "env": safe_env,
            "debugAdapter": JAVA_DEBUG_ADAPTER_ID,
            "allowParallel": cfg.allow_multiple_instances,
            "stopCommand": stop_command,
        });
        if needs_child_debug {
            patch["javaDebug"] = json!({
                "host": "127.0.0.1",
                "timeoutMs": 30000,
            });
        }
        if is_path_inside_project(&catalina_base, &eff_root) {
            let logs_dir = join_host_path(&catalina_base, "logs");
            let mut log_files = vec![json!({
                "id": "catalina-out",
                "title": "Catalina Out",
                "path": join_host_path(&logs_dir, "catalina.out"),
            })];
            if let Some(p) = project.as_ref()
                && let Ok(rel_logs) = p.find_files("**/logs/*.log", 8)
            {
                for rel in rel_logs {
                    let abs = join_host_path(&eff_root, &rel);
                    if is_path_inside_project(&abs, &logs_dir)
                        && let Some(name) = rel.rsplit(['/', '\\']).next()
                    {
                        log_files.push(json!({
                            "id": name,
                            "title": name,
                            "path": abs,
                        }));
                    }
                }
            }
            patch["logFiles"] = Value::Array(log_files);
        }
        Ok(Some(patch.to_string()))
    }

    fn open_webview_tab(&mut self, tab: &str, extra: Value, ctx: Option<&Invocation<'_>>) {
        let root = self
            .ensure_scanned(ctx, false)
            .unwrap_or_else(|| self.current_project_root());
        let payload = json!({
            "tab": tab,
            "extra": extra,
        });
        self.pending_panel_action = Some(payload);
        let _ = host::reveal_view("smart-tomcat-pro");
        let snapshot = self.build_snapshot_json(&root);
        let _ = host::post_view_message(
            "smart-tomcat-pro",
            &json!({
                "op": "open-tab",
                "tab": tab,
                "extra": extra,
                "locale": effective_locale(),
                "snapshot": snapshot,
            })
            .to_string(),
        );
    }

    fn build_snapshot_json(&self, root: &str) -> Value {
        let scan = self.scans.get(root).cloned().unwrap_or_else(|| ProjectScan {
            project_root: root.to_owned(),
            ..Default::default()
        });
        let configs = self.configs_for_root(root);
        let plugin_dir = host::fs::plugin_dir().unwrap_or_default();
        let tomcat_install_dir = if plugin_dir.is_empty() {
            String::new()
        } else {
            default_tomcat_install_dir(&plugin_dir)
        };

        let previews_with_fallback: BTreeMap<String, Value> = configs
            .iter()
            .map(|c| {
                let server = self.servers.iter().find(|s| s.id == c.server_id);
                let catalina_base = if plugin_dir.is_empty() {
                    c.catalina_base.clone()
                } else {
                    effective_catalina_base(&plugin_dir, c, &c.project_root)
                };
                if let Some(p) = self.previews.get(&c.id) {
                    (
                        c.id.clone(),
                        json!({
                            "serverXml": p.server_xml,
                            "tomcatUsersXml": p.tomcat_users_xml,
                            "contextXml": p.context_xml,
                            "contextFileName": p.context_file_name,
                            "catalinaBase": p.catalina_base,
                            "deployments": p.deployments,
                            "classesDirs": p.classes_dirs,
                            "jarFiles": p.jar_files,
                            "missingArtifacts": p.missing_artifacts,
                            "portsSummary": summarize_server_xml_ports(c),
                        }),
                    )
                } else {
                    let spec = self.build_launch_spec(
                        c,
                        server,
                        &catalina_base,
                        &scan,
                        None,
                        false,
                    );
                    let dep_previews: Vec<DeploymentPreview> = spec
                        .deployments
                        .iter()
                        .map(|d| DeploymentPreview {
                            id: d.id.clone(),
                            name: d.name.clone(),
                            kind: d.kind.clone(),
                            context_path: d.context_path.clone(),
                            context_file_name: context_xml_filename(&d.context_path),
                            doc_base: d.source_path.clone(),
                            context_xml: generate_context_xml_preview(&spec, d, &[], &[]),
                            classes_dirs: vec![],
                            jar_files: vec![],
                            missing_artifacts: vec![],
                        })
                        .collect();
                    let first_ctx = dep_previews
                        .first()
                        .map(|d| d.context_xml.clone())
                        .unwrap_or_default();
                    let first_name = dep_previews
                        .first()
                        .map(|d| d.context_file_name.clone())
                        .unwrap_or_else(|| "ROOT.xml".to_owned());
                    let users_xml = server
                        .map(|s| generate_tomcat_users_xml_preview(&s.imported_users, &s.managed_users))
                        .unwrap_or_default();
                    (
                        c.id.clone(),
                        json!({
                            "serverXml": "",
                            "tomcatUsersXml": users_xml,
                            "contextXml": first_ctx,
                            "contextFileName": first_name,
                            "catalinaBase": catalina_base,
                            "deployments": dep_previews,
                            "classesDirs": [],
                            "jarFiles": [],
                            "missingArtifacts": [],
                            "portsSummary": summarize_server_xml_ports(c),
                        }),
                    )
                }
            })
            .collect();

        json!({
            "projectRoot": root,
            "projectName": scan.project_name,
            "buildTool": scan.build_tool,
            "servers": self.servers,
            "jdks": self.jdks,
            "configs": configs,
            "sessions": self.sessions,
            "detectedArtifacts": scan.artifacts,
            "modulePaths": scan.module_paths,
            "previews": previews_with_fallback,
            "pluginDir": plugin_dir,
            "tomcatInstallDir": tomcat_install_dir,
            "configureTipDismissed": self.configure_tip_dismissed,
            "defaults": {
                "httpPort": host::setting_number("defaultHttpPort").map(|n| n as u16).unwrap_or(8080),
                "adminPort": host::setting_number("defaultAdminPort").map(|n| n as u16).unwrap_or(8005),
                "vmOptions": host::setting_string("defaultVmOptions").unwrap_or_else(|| "-Dfile.encoding=UTF-8".to_owned()),
                "openBrowser": host::setting_bool("autoOpenBrowser").unwrap_or(false),
                "beforeLaunchBuild": host::setting_string("defaultBeforeLaunchBuild").unwrap_or_else(|| "auto".to_owned()),
            }
        })
    }

    fn resolve_module_key(&self, scan: &ProjectScan, module_path: &str) -> Option<String> {
        scan.artifacts
            .iter()
            .find(|w| w.module_path == module_path && !w.module_key.is_empty())
            .map(|w| w.module_key.clone())
    }

    fn build_launch_spec(
        &self,
        cfg: &SmartTomcatProConfig,
        server: Option<&TomcatServer>,
        catalina_base: &str,
        scan: &ProjectScan,
        project: Option<&Project>,
        apply_env_in_child: bool,
    ) -> LaunchSpec {
        let (_, child_env_overrides) = filter_safe_launch_env(&cfg.env_vars);

        let mut dep_cache: BTreeMap<String, Vec<DependencyCoord>> = BTreeMap::new();
        let mut all_deps = Vec::new();
        let mut dep_specs = Vec::new();

        for dep in cfg.active_deployments() {
            let mod_path = if dep.module_path.trim().is_empty() {
                ".".to_owned()
            } else {
                dep.module_path.clone()
            };
            let deps = if let Some(cached) = dep_cache.get(&mod_path) {
                cached.clone()
            } else if let Some(p) = project
                && dep.kind == DeploymentKind::Directory
            {
                let mod_key = if !dep.module_key.is_empty() {
                    Some(dep.module_key.clone())
                } else {
                    self.resolve_module_key(scan, &mod_path)
                };
                let resolved = collect_build_dependencies(p, mod_key.as_deref(), &mod_path);
                dep_cache.insert(mod_path.clone(), resolved.clone());
                resolved
            } else {
                Vec::new()
            };
            if all_deps.is_empty() && !deps.is_empty() {
                all_deps = deps.clone();
            }
            dep_specs.push(DeploymentLaunchSpec {
                id: dep.id.clone(),
                active: dep.active,
                kind: dep.kind.as_str().to_owned(),
                name: dep.name.clone(),
                source_path: dep.source_path.clone(),
                context_path: normalize_context_path(&dep.context_path),
                module_path: mod_path,
                context_xml_path: dep.context_xml_path.clone(),
                dependencies: deps,
            });
        }

        let primary_mod_path = cfg
            .primary_deployment()
            .map(|d| d.module_path.clone())
            .unwrap_or_else(|| ".".to_owned());
        let sibling_modules: Vec<String> = scan
            .module_paths
            .iter()
            .filter(|m| *m != &primary_mod_path)
            .cloned()
            .collect();

        let task_specs: Vec<BeforeLaunchTaskSpec> = cfg
            .before_launch_tasks
            .iter()
            .map(|t| BeforeLaunchTaskSpec {
                id: t.id.clone(),
                enabled: t.enabled,
                kind: t.kind.as_str().to_owned(),
                label: t.label.clone(),
                module_path: if t.module_path.is_empty() {
                    primary_mod_path.clone()
                } else {
                    t.module_path.clone()
                },
                goal_or_task: t.goal_or_task.clone(),
            })
            .collect();

        let before_launch_mode = if cfg.before_launch_tasks.is_empty() {
            "none".to_owned()
        } else {
            match scan.build_tool.as_str() {
                "maven" => "maven-compile".to_owned(),
                "gradle" => "gradle-classes".to_owned(),
                _ => "auto".to_owned(),
            }
        };

        LaunchSpec {
            config_id: cfg.id.clone(),
            config_name: cfg.name.clone(),
            project_root: cfg.project_root.clone(),
            tomcat_home: server.map(|s| s.tomcat_home.clone()).unwrap_or_default(),
            major_version: server.map(|s| s.major_version).unwrap_or(10),
            catalina_base: catalina_base.to_owned(),
            module_path: primary_mod_path,
            http_port: cfg.http_port,
            admin_port: cfg.admin_port,
            ajp_enabled: cfg.ajp_enabled,
            ajp_port: cfg.ajp_port,
            ssl_port: cfg.ssl_port,
            ssl_enabled: cfg.ssl_enabled,
            ssl_keystore_path: cfg.ssl_keystore_path.clone(),
            ssl_keystore_pass: cfg.ssl_keystore_pass.clone(),
            ssl_keystore_alias: cfg.ssl_keystore_alias.clone(),
            uri_encoding: if cfg.uri_encoding.trim().is_empty() {
                "UTF-8".to_owned()
            } else {
                cfg.uri_encoding.trim().to_owned()
            },
            vm_options_list: crate::model::parse_vm_options(&cfg.vm_options),
            extra_classpath: cfg.extra_classpath.clone(),
            reloadable: cfg.reloadable,
            allow_linking: cfg.allow_linking,
            caching_allowed: cfg.caching_allowed,
            cache_max_size: if cfg.cache_max_size > 0 {
                cfg.cache_max_size
            } else {
                102400
            },
            deploy_tomcat_apps: cfg.deploy_tomcat_apps,
            preserve_sessions: cfg.preserve_sessions,
            clean_work_dir: cfg.clean_work_dir,
            include_provided: cfg.include_provided,
            preserve_custom_conf: cfg.preserve_custom_conf,
            jre_home: cfg.jre_home.clone(),
            before_launch_build: before_launch_mode,
            before_launch_tasks: task_specs,
            deployments: dep_specs,
            managed_users: server.map(|s| s.managed_users.clone()).unwrap_or_default(),
            dependencies: all_deps,
            sibling_modules,
            env_vars: cfg.env_vars.clone(),
            pass_parent_envs: cfg.pass_parent_envs,
            apply_env_in_child,
            debug_child: false,
            open_browser: cfg.open_browser,
            app_url: build_app_url(cfg),
            child_env_overrides,
        }
    }

    fn prepare_spec_for_config(
        &self,
        cfg: &SmartTomcatProConfig,
        project: Option<&Project>,
        root: &str,
        apply_env_in_child: bool,
    ) -> Result<(TomcatServer, String, LaunchSpec), Error> {
        let server = self
            .servers
            .iter()
            .find(|s| s.id == cfg.server_id)
            .or_else(|| self.default_server())
            .cloned()
            .ok_or_else(|| {
                Error::Failed(if is_zh() {
                    "请先添加、探测或下载一个 Apache Tomcat 服务器。".into()
                } else {
                    "Configure, auto-detect, or download an Apache Tomcat server first.".into()
                })
            })?;

        let plugin_dir = host::fs::plugin_dir()?;
        let eff_root = if cfg.project_root.is_empty() {
            root.to_owned()
        } else {
            cfg.project_root.clone()
        };
        let catalina_base = effective_catalina_base(&plugin_dir, cfg, &eff_root);
        let scan = self.scans.get(&eff_root).cloned().unwrap_or_default();
        let spec = self.build_launch_spec(
            cfg,
            Some(&server),
            &catalina_base,
            &scan,
            project,
            apply_env_in_child,
        );
        Ok((server, catalina_base, spec))
    }

    fn upsert_server_from_probe(
        &mut self,
        probe: crate::model::ProbeResult,
        managed_override: Option<bool>,
    ) -> TomcatServer {
        if let Some(existing) = self
            .servers
            .iter_mut()
            .find(|s| s.tomcat_home == probe.tomcat_home)
        {
            existing.version = probe.version;
            existing.major_version = probe.major_version;
            existing.is_tomee = probe.is_tomee;
            existing.default_http_port = probe.default_http_port;
            existing.default_admin_port = probe.default_admin_port;
            existing.imported_users = probe.imported_users;
            if let Some(m) = managed_override {
                existing.managed_install = m;
            } else if probe.managed_install {
                existing.managed_install = true;
            }
            let cloned = existing.clone();
            self.persist_servers();
            return cloned;
        }

        let is_first = self.servers.is_empty();
        let id = format!("srv-{}", &stable_hash_hex(&probe.tomcat_home)[..10]);
        let srv = TomcatServer {
            id,
            name: probe.name,
            tomcat_home: probe.tomcat_home,
            version: probe.version,
            major_version: probe.major_version,
            is_tomee: probe.is_tomee,
            default_http_port: probe.default_http_port,
            default_admin_port: probe.default_admin_port,
            is_default: is_first,
            managed_install: managed_override.unwrap_or(probe.managed_install),
            imported_users: probe.imported_users,
            managed_users: Vec::new(),
        };
        self.servers.push(srv.clone());
        self.persist_servers();
        srv
    }

    fn create_default_config_for_root(
        &mut self,
        root: &str,
        target_path: Option<&str>,
    ) -> SmartTomcatProConfig {
        let scan = self.scans.get(root).cloned().unwrap_or_default();
        let artifact = target_path
            .and_then(|p| find_artifact_for_path(&scan, p))
            .or_else(|| {
                scan.artifacts
                    .iter()
                    .find(|a| a.kind == DeploymentKind::Directory)
                    .cloned()
            })
            .or_else(|| scan.artifacts.first().cloned());

        let default_http = host::setting_number("defaultHttpPort")
            .map(|n| n as u16)
            .filter(|&p| p > 0)
            .unwrap_or(8080);
        let default_admin = host::setting_number("defaultAdminPort")
            .map(|n| n as u16)
            .unwrap_or(8005);
        let default_vm = host::setting_string("defaultVmOptions")
            .unwrap_or_else(|| "-Dfile.encoding=UTF-8".to_owned());
        let open_browser = host::setting_bool("autoOpenBrowser").unwrap_or(false);
        let before_raw = host::setting_string("defaultBeforeLaunchBuild")
            .unwrap_or_else(|| "auto".to_owned());

        let base_name = artifact
            .as_ref()
            .map(|w| w.name.clone())
            .filter(|s| !s.is_empty())
            .or_else(|| (!scan.project_name.is_empty()).then(|| scan.project_name.clone()))
            .unwrap_or_else(|| "Tomcat".to_owned());

        let mut candidate_name = format!("Tomcat: {base_name}");
        let mut idx = 2usize;
        while self
            .configs
            .iter()
            .any(|c| c.project_root == root && c.name == candidate_name)
        {
            candidate_name = format!("Tomcat: {base_name} ({idx})");
            idx += 1;
        }

        let id = self.next_id("cfg");
        let dep_id = self.next_id("dep");
        let task_id = self.next_id("task");
        let server_id = self
            .default_server()
            .map(|s| s.id.clone())
            .unwrap_or_default();

        let dep = match artifact {
            Some(art) => DeploymentSpec {
                id: dep_id,
                active: true,
                kind: art.kind,
                name: art.name,
                source_path: art.source_path,
                context_path: normalize_context_path(&art.suggested_context_path),
                module_path: art.module_path,
                module_key: art.module_key,
                artifact_id: art.id,
                context_xml_path: String::new(),
            },
            None => DeploymentSpec {
                id: dep_id,
                active: true,
                kind: DeploymentKind::Directory,
                name: base_name.clone(),
                source_path: "src/main/webapp".to_owned(),
                context_path: "/".to_owned(),
                module_path: ".".to_owned(),
                module_key: String::new(),
                artifact_id: String::new(),
                context_xml_path: String::new(),
            },
        };

        let before_launch_tasks = BeforeLaunchTaskKind::from_legacy_build(&before_raw)
            .map(|kind| {
                vec![BeforeLaunchTask {
                    id: task_id,
                    enabled: true,
                    kind: kind.clone(),
                    label: match kind {
                        BeforeLaunchTaskKind::AutoBuild => "Build".to_owned(),
                        BeforeLaunchTaskKind::MavenGoal => "Maven compile".to_owned(),
                        BeforeLaunchTaskKind::GradleTask => "Gradle classes".to_owned(),
                        BeforeLaunchTaskKind::CleanWork => "Clean work dir".to_owned(),
                    },
                    module_path: dep.module_path.clone(),
                    goal_or_task: match kind {
                        BeforeLaunchTaskKind::MavenGoal => "compile".to_owned(),
                        BeforeLaunchTaskKind::GradleTask => "classes".to_owned(),
                        _ => String::new(),
                    },
                }]
            })
            .unwrap_or_default();

        let cfg = SmartTomcatProConfig {
            id,
            name: candidate_name,
            project_root: root.to_owned(),
            server_id,
            jre_home: String::new(),
            catalina_base: String::new(),
            http_port: default_http,
            admin_port: default_admin,
            ajp_enabled: false,
            ajp_port: 8009,
            ssl_enabled: false,
            ssl_port: 8443,
            ssl_keystore_path: String::new(),
            ssl_keystore_pass: String::new(),
            ssl_keystore_alias: String::new(),
            uri_encoding: "UTF-8".to_owned(),
            vm_options: default_vm,
            env_vars: BTreeMap::new(),
            pass_parent_envs: true,
            extra_classpath: Vec::new(),
            reloadable: true,
            allow_linking: false,
            caching_allowed: true,
            cache_max_size: 102400,
            open_browser,
            deploy_tomcat_apps: false,
            preserve_sessions: false,
            allow_multiple_instances: false,
            clean_work_dir: false,
            include_provided: false,
            preserve_custom_conf: false,
            deployments: vec![dep],
            before_launch_tasks,
        };
        self.configs.push(cfg.clone());
        self.persist_configs();
        cfg
    }

    fn import_idea_configs_for_project(&mut self, project: &Project, root: &str) -> usize {
        let imported = import_idea_smart_tomcat_configs(project);
        let scan = self.scans.get(root).cloned().unwrap_or_default();
        let mut added = 0usize;

        for item in imported {
            if self
                .configs
                .iter()
                .any(|c| c.project_root == root && c.name == item.name)
            {
                continue;
            }

            let mut server_id = self
                .servers
                .iter()
                .find(|s| {
                    !item.server_hint.is_empty()
                        && (s.tomcat_home == item.server_hint || s.name == item.server_hint)
                })
                .map(|s| s.id.clone())
                .unwrap_or_default();

            if server_id.is_empty()
                && !item.server_hint.is_empty()
                && (item.server_hint.starts_with('/') || item.server_hint.contains('\\'))
                && let Ok(probe) = probe_server(&item.server_hint, Some(project))
            {
                server_id = self.upsert_server_from_probe(probe, None).id;
            }
            if server_id.is_empty() {
                server_id = self.default_server().map(|s| s.id.clone()).unwrap_or_default();
            }

            let mut deployments = Vec::new();
            for mut dep in item.deployments {
                dep.id = self.next_id("dep");
                if let Some(matched) = find_artifact_for_path(&scan, &dep.source_path) {
                    dep.module_path = matched.module_path;
                    dep.module_key = matched.module_key;
                }
                deployments.push(dep);
            }
            if deployments.is_empty()
                && let Some(first) = scan.artifacts.first()
            {
                deployments.push(DeploymentSpec {
                    id: self.next_id("dep"),
                    active: true,
                    kind: first.kind.clone(),
                    name: first.name.clone(),
                    source_path: first.source_path.clone(),
                    context_path: normalize_context_path(&first.suggested_context_path),
                    module_path: first.module_path.clone(),
                    module_key: first.module_key.clone(),
                    artifact_id: first.id.clone(),
                    context_xml_path: String::new(),
                });
            }

            let cfg = SmartTomcatProConfig {
                id: self.next_id("cfg"),
                name: item.name,
                project_root: root.to_owned(),
                server_id,
                jre_home: item.jre_home,
                catalina_base: item.catalina_base,
                http_port: item.http_port.unwrap_or(8080),
                admin_port: item.admin_port.unwrap_or(8005),
                ajp_enabled: item.ajp_port.is_some(),
                ajp_port: item.ajp_port.unwrap_or(8009),
                ssl_enabled: item.ssl_port.is_some(),
                ssl_port: item.ssl_port.unwrap_or(8443),
                ssl_keystore_path: String::new(),
                ssl_keystore_pass: String::new(),
                ssl_keystore_alias: String::new(),
                uri_encoding: "UTF-8".to_owned(),
                vm_options: if item.vm_options.is_empty() {
                    "-Dfile.encoding=UTF-8".to_owned()
                } else {
                    item.vm_options
                },
                env_vars: item.env_vars,
                pass_parent_envs: item.pass_parent_envs,
                extra_classpath: item.extra_classpath,
                reloadable: true,
                allow_linking: false,
                caching_allowed: true,
                cache_max_size: 102400,
                open_browser: host::setting_bool("autoOpenBrowser").unwrap_or(false),
                deploy_tomcat_apps: item.deploy_tomcat_apps,
                preserve_sessions: item.preserve_sessions,
                allow_multiple_instances: item.allow_multiple_instances,
                clean_work_dir: false,
                include_provided: false,
                preserve_custom_conf: false,
                deployments,
                before_launch_tasks: vec![BeforeLaunchTask {
                    id: self.next_id("task"),
                    enabled: true,
                    kind: BeforeLaunchTaskKind::AutoBuild,
                    label: "Build".to_owned(),
                    module_path: ".".to_owned(),
                    goal_or_task: String::new(),
                }],
            };
            self.configs.push(cfg);
            added += 1;
        }
        if added > 0 {
            self.persist_configs();
        }
        added
    }

    fn validate_catalina_base_not_home(&self, cfg: &SmartTomcatProConfig) -> Result<(), String> {
        let custom_base = cfg.catalina_base.trim().trim_end_matches(['/', '\\']);
        if custom_base.is_empty() {
            return Ok(());
        }
        let server = self
            .servers
            .iter()
            .find(|s| s.id == cfg.server_id)
            .or_else(|| self.default_server());
        if let Some(srv) = server {
            let home = srv.tomcat_home.trim().trim_end_matches(['/', '\\']);
            if !home.is_empty() && custom_base == home {
                return Err(if is_zh() {
                    "CATALINA_BASE 不能与 Tomcat 安装目录 (CATALINA_HOME) 相同，请使用独立目录或留空自动管理。".into()
                } else {
                    "CATALINA_BASE cannot be the same as CATALINA_HOME. Choose an isolated directory or leave it blank.".into()
                });
            }
        }
        Ok(())
    }

    fn resolve_target_config_id(
        &mut self,
        arg: Option<&str>,
        ctx: &Invocation<'_>,
        prompt_if_multiple: bool,
    ) -> Result<String, Error> {
        if let Some(raw) = arg.map(str::trim).filter(|s| !s.is_empty()) {
            let candidate = if raw.starts_with('{') {
                serde_json::from_str::<Value>(raw)
                    .ok()
                    .and_then(|v| {
                        v.get("configId")
                            .or_else(|| v.get("id"))
                            .and_then(Value::as_str)
                            .map(str::to_owned)
                    })
                    .unwrap_or_else(|| raw.to_owned())
            } else {
                raw.to_owned()
            };
            let cleaned = candidate
                .strip_prefix("config:")
                .or_else(|| candidate.strip_prefix("deploy:").and_then(|r| r.split(':').next()))
                .or_else(|| candidate.strip_prefix("plugin:ruyimg.smart-tomcat-pro:smart-tomcat-pro-config:"))
                .or_else(|| candidate.strip_prefix("plugin:ruyimg.smart-tomcat-pro:"))
                .unwrap_or(&candidate);
            let stripped_cfg = cleaned.strip_prefix("cfg-").unwrap_or(cleaned);
            if let Some(found) = self.configs.iter().find(|c| {
                c.id == cleaned
                    || c.id == stripped_cfg
                    || format!("cfg-{}", sanitize_config_id(&c.id)) == cleaned
            }) {
                return Ok(found.id.clone());
            }
        }
        let root = self
            .ensure_scanned(Some(ctx), false)
            .unwrap_or_else(|| self.current_project_root());
        let cfgs = self.configs_for_root(&root);
        if cfgs.is_empty() {
            return Err(Error::NotFound(if is_zh() {
                "尚未创建 SmartTomcat Pro 运行配置，请先新建一个配置。".into()
            } else {
                "No SmartTomcat Pro run configurations found. Create one first.".into()
            }));
        }
        if cfgs.len() == 1 || !prompt_if_multiple {
            return Ok(cfgs[0].id.clone());
        }
        let items: Vec<PickItem> = cfgs
            .iter()
            .map(|c| {
                PickItem::new(&c.id, &c.name)
                    .description(&format!(":{}{}", c.http_port, c.primary_context_path()))
            })
            .collect();
        let title = if is_zh() {
            "选择 SmartTomcat Pro 配置"
        } else {
            "Select SmartTomcat Pro Configuration"
        };
        let picked = host::pick(title, &items)?.ok_or(Error::Cancelled)?;
        Ok(picked)
    }

    fn launch_config(&mut self, config_id: &str, debug: bool, ctx: &Invocation<'_>) -> Result<String, Error> {
        let project = self.resolve_project(Some(ctx));
        let root = project
            .as_ref()
            .and_then(|p| p.root().ok())
            .unwrap_or_else(|| self.current_project_root());
        if let Some(p) = project.as_ref()
            && !self.scans.contains_key(&root)
            && has_call_budget(MIN_SCAN_BUDGET_MS)
        {
            let auto_detect = host::setting_bool("autoDetectWebapps").unwrap_or(true);
            self.scans.insert(root.clone(), scan_project_artifacts(p, auto_detect));
        }

        let cfg = self
            .configs
            .iter()
            .find(|c| c.id == config_id)
            .cloned()
            .ok_or_else(|| Error::NotFound(format!("SmartTomcat Pro configuration {config_id} not found")))?;

        let validate_preflight = || -> Result<(), Error> {
            validate_config(&cfg).map_err(Error::Invalid)?;
            self.validate_catalina_base_not_home(&cfg).map_err(Error::Invalid)?;
            Ok(())
        };
        if let Err(err) = validate_preflight() {
            let _ = host::message(
                NotificationLevel::Error,
                if is_zh() { "SmartTomcat Pro 配置无效" } else { "Invalid SmartTomcat Pro Configuration" },
                &err.to_string(),
            );
            return Err(err);
        }
        ensure_call_budget(MIN_PROBE_BUDGET_MS, "launch-config")?;

        if !cfg.allow_multiple_instances
            && self.sessions.iter().any(|s| s.config_id == cfg.id)
        {
            let _ = self.stop_config_instance(&cfg.id, project.as_ref());
        }

        let startup_task_id = Self::make_task_id("startup", &cfg.id);
        let startup_title = if is_zh() {
            format!("正在启动 Tomcat：{}", cfg.name)
        } else {
            format!("Starting Tomcat: {}", cfg.name)
        };
        let fallback_task = self.start_tracked_task(
            &startup_task_id,
            &startup_title,
            Some(root.clone()),
            Some(cfg.id.clone()),
        );
        if let Some(t) = fallback_task.as_ref() {
            t.report(1, Some(3), Some("Preparing Tomcat launch spec..."));
        } else {
            self.report_tracked_task(&startup_task_id, 1, Some(3), Some("Preparing Tomcat launch spec..."));
        }

        let (plugin_dir, launcher_jar) = match ensure_launcher_jar() {
            Ok(v) => v,
            Err(err) => {
                self.finish_tracked_task(&startup_task_id);
                return Err(err);
            }
        };
        let apply_env_in_child = !debug && (!cfg.env_vars.is_empty() || !cfg.pass_parent_envs);
        let (server, catalina_base, spec) =
            match self.prepare_spec_for_config(&cfg, project.as_ref(), &root, apply_env_in_child) {
                Ok(v) => v,
                Err(err) => {
                    self.finish_tracked_task(&startup_task_id);
                    let _ = host::message(
                        NotificationLevel::Error,
                        if is_zh() { "SmartTomcat Pro 启动检查失败" } else { "SmartTomcat Pro Preflight Failed" },
                        &err.to_string(),
                    );
                    return Err(err);
                }
            };
        let spec_path = match write_launch_spec(&plugin_dir, &spec) {
            Ok(p) => p,
            Err(err) => {
                self.finish_tracked_task(&startup_task_id);
                return Err(err);
            }
        };
        let is_cancelled = fallback_task
            .as_ref()
            .is_some_and(|t| t.is_cancelled())
            || self.is_tracked_task_cancelled(&startup_task_id);
        if is_cancelled {
            self.finish_tracked_task(&startup_task_id);
            return Err(Error::Cancelled);
        }
        if let Some(t) = fallback_task.as_ref() {
            t.report(2, Some(3), Some("Launching Tomcat JVM..."));
        } else {
            self.report_tracked_task(&startup_task_id, 2, Some(3), Some("Launching Tomcat JVM..."));
        }
        let add_opens = self.host_java_is_9_or_newer(project.as_ref());
        let boot_args = build_java_boot_args(
            &launcher_jar,
            &server,
            &cfg,
            &catalina_base,
            &spec_path,
            add_opens,
        );

        let op_res = if debug {
            let native_cfg_id = format!("cfg-{}", sanitize_config_id(&cfg.id));
            match host::start_run(&native_cfg_id, &[], true) {
                Ok(id) => Ok(id),
                Err(Error::NotFound(_)) => host::start_run(RUNNER_CONFIG_ID, &boot_args, true),
                Err(err) => Err(err),
            }
        } else {
            match host::start_run(RUNNER_CONFIG_ID, &boot_args, false) {
                Ok(id) => Ok(id),
                Err(Error::NotFound(_)) => {
                    host::open_terminal(&cfg.name, "java", &boot_args)
                        .map(|()| format!("term-{}", self.next_id("inst")))
                }
                Err(err) => Err(err),
            }
        };
        let op_id = match op_res {
            Ok(id) => id,
            Err(err) => {
                self.finish_tracked_task(&startup_task_id);
                return Err(err);
            }
        };

        let instance_index = (self
            .sessions
            .iter()
            .filter(|s| s.config_id == cfg.id)
            .map(|s| s.instance_index)
            .max()
            .unwrap_or(0))
            + 1;
        let urls = build_all_app_urls(&cfg);
        let url = urls.first().cloned().unwrap_or_else(|| build_app_url(&cfg));
        let eff_root = spec.project_root.clone();

        if let Some(entry) = self.active_tasks.get_mut(&startup_task_id) {
            entry.operation_id = Some(op_id.clone());
            entry.project_root = Some(eff_root.clone());
            entry.task.report(3, Some(3), Some("Waiting for Tomcat startup..."));
        }

        if !cfg.allow_multiple_instances {
            self.sessions.retain(|s| s.config_id != cfg.id);
        }
        self.sessions.push(RunningSession {
            operation_id: op_id.clone(),
            config_id: cfg.id.clone(),
            config_name: cfg.name.clone(),
            instance_index,
            project_root: eff_root.clone(),
            http_port: cfg.http_port,
            admin_port: cfg.admin_port,
            ssl_enabled: cfg.ssl_enabled,
            ssl_port: cfg.ssl_port,
            context_path: cfg.primary_context_path(),
            urls,
            debug,
            url,
        });

        self.sync_ui_surfaces(Some(&eff_root));
        Ok(op_id)
    }

    fn restart_config(&mut self, config_id: &str, ctx: &Invocation<'_>) -> Result<String, Error> {
        let proj = self.resolve_project(Some(ctx));
        let was_debug = self
            .sessions
            .iter()
            .find(|s| s.config_id == config_id)
            .is_some_and(|s| s.debug);
        let _ = self.stop_config_instance(config_id, proj.as_ref());
        self.launch_config(config_id, was_debug, ctx)
    }

    fn cmd_add_server(&mut self, ctx: &Invocation<'_>) -> Result<Option<String>, Error> {
        let proj = self.resolve_project(Some(ctx));
        let title = if is_zh() {
            "选择 Apache Tomcat 安装目录"
        } else {
            "Select Apache Tomcat Installation Directory"
        };
        let picked = host::pick_directory(title, None)?.ok_or(Error::Cancelled)?;
        let root = proj.as_ref().and_then(|p| p.root().ok());
        let probe = {
            let _task = host::begin_task("Probing Tomcat server...", true);
            probe_server(&picked, proj.as_ref())?
        };
        let srv = self.upsert_server_from_probe(probe, None);
        self.sync_ui_surfaces(root.as_deref());
        host::notify(
            NotificationLevel::Info,
            "SmartTomcat Pro",
            &if is_zh() {
                format!("已添加服务器：{} ({})", srv.name, srv.tomcat_home)
            } else {
                format!("Added server: {} ({})", srv.name, srv.tomcat_home)
            },
        );
        Ok(Some(srv.id))
    }

    fn cmd_detect_servers(&mut self, ctx: &Invocation<'_>) -> Result<Option<String>, Error> {
        let proj = self.resolve_project(Some(ctx));
        let root = proj.as_ref().and_then(|p| p.root().ok());
        let _task = host::begin_task("Detecting Tomcat servers...", true);
        let detected = detect_servers(proj.as_ref())?;
        let mut added = 0usize;
        for p in detected {
            let existed = self.servers.iter().any(|s| s.tomcat_home == p.tomcat_home);
            self.upsert_server_from_probe(p, None);
            if !existed {
                added += 1;
            }
        }
        self.ensure_jdks_loaded(proj.as_ref(), true);
        self.sync_ui_surfaces(root.as_deref());
        host::notify(
            NotificationLevel::Info,
            "SmartTomcat Pro",
            &if is_zh() {
                format!("探测完成：共 {} 个服务器（新增 {} 个）。", self.servers.len(), added)
            } else {
                format!("Detected {} Tomcat server(s) ({} new).", self.servers.len(), added)
            },
        );
        Ok(Some(self.servers.len().to_string()))
    }

    fn parse_gutter_arg(arg: Option<&str>) -> (Option<String>, Option<u32>) {
        let Some(raw) = arg.map(str::trim).filter(|s| !s.is_empty()) else {
            return (None, None);
        };
        if raw.starts_with('{')
            && let Ok(v) = serde_json::from_str::<Value>(raw)
        {
            let path = v
                .get("path")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned);
            let line = v.get("line").and_then(Value::as_u64).map(|l| l as u32);
            return (path, line);
        }
        (Some(raw.to_owned()), None)
    }

    fn active_gutter_session_for_path(&self, doc_path: &str) -> Option<ActiveGutterSession> {
        if self.sessions.is_empty() {
            return None;
        }
        let norm_doc = doc_path.replace('\\', "/");
        for sess in &self.sessions {
            let root = sess.project_root.replace('\\', "/");
            let root_trimmed = root.trim_end_matches('/');
            if !root_trimmed.is_empty()
                && norm_doc != root_trimmed
                && !norm_doc.starts_with(&format!("{root_trimmed}/"))
            {
                continue;
            }
            if let Some(scan) = self.scans.get(&sess.project_root) {
                if let Some(art) = find_artifact_for_path(scan, doc_path) {
                    if self.configs.iter().any(|c| {
                        c.id == sess.config_id
                            && c.deployments.iter().any(|d| d.source_path == art.source_path)
                    }) {
                        return Some(ActiveGutterSession {
                            config_id: sess.config_id.clone(),
                            config_name: sess.config_name.clone(),
                        });
                    }
                } else if scan.artifacts.len() <= 1 {
                    return Some(ActiveGutterSession {
                        config_id: sess.config_id.clone(),
                        config_name: sess.config_name.clone(),
                    });
                }
            } else {
                return Some(ActiveGutterSession {
                    config_id: sess.config_id.clone(),
                    config_name: sess.config_name.clone(),
                });
            }
        }
        None
    }

    fn cmd_quick_here(
        &mut self,
        ctx: &Invocation<'_>,
        arg: Option<&str>,
        launch_mode: Option<bool>,
    ) -> Result<Option<String>, Error> {
        let root = self
            .ensure_scanned(Some(ctx), true)
            .unwrap_or_else(|| self.current_project_root());
        let (parsed_path, parsed_line) = Self::parse_gutter_arg(arg);
        let hint_path = parsed_path
            .or_else(|| ctx.selected_paths().into_iter().next())
            .or_else(|| ctx.editor().map(|e| e.path()));

        let scan = self.scans.get(&root).cloned().unwrap_or_default();
        let target_art = hint_path
            .as_deref()
            .and_then(|p| find_artifact_for_path(&scan, p));

        let matching: Vec<SmartTomcatProConfig> = if let Some(art) = &target_art {
            self.configs
                .iter()
                .filter(|c| {
                    c.project_root == root
                        && c.deployments.iter().any(|d| d.source_path == art.source_path)
                })
                .cloned()
                .collect()
        } else {
            self.configs
                .iter()
                .filter(|c| c.project_root == root)
                .cloned()
                .collect()
        };

        let cfg_id = if matching.len() > 1 && launch_mode.is_some() {
            let zh = is_zh();
            let debug = launch_mode == Some(true);
            let title = if debug {
                if zh { "选择要调试的 SmartTomcat Pro 配置" } else { "Debug SmartTomcat Pro Configuration" }
            } else if zh {
                "选择要运行的 SmartTomcat Pro 配置"
            } else {
                "Run SmartTomcat Pro Configuration"
            };
            let items: Vec<PickItem> = matching
                .iter()
                .map(|c| {
                    let port = if c.ssl_enabled { c.ssl_port } else { c.http_port };
                    let running = self.sessions.iter().any(|s| s.config_id == c.id);
                    let desc = if running {
                        format!(":{port}{} [running]", c.primary_context_path())
                    } else {
                        format!(":{port}{}", c.primary_context_path())
                    };
                    PickItem::new(&c.id, &c.name).description(&desc)
                })
                .collect();
            let pick_path = hint_path.clone().or_else(|| ctx.editor().map(|e| e.path()));
            let pick_line = parsed_line.unwrap_or_else(|| {
                ctx.editor()
                    .and_then(|e| e.selections().ok())
                    .and_then(|s| s.into_iter().next())
                    .map(|r| r.start.line)
                    .unwrap_or(0)
            });
            let chosen = if let Some(ref p) = pick_path {
                match host::pick_at(title, p, pick_line, &items) {
                    Ok(v) => v,
                    Err(Error::Cancelled) => return Ok(None),
                    Err(Error::Invalid(_)) => host::pick(title, &items)?,
                    Err(err) => return Err(err),
                }
            } else {
                host::pick(title, &items)?
            };
            let Some(id) = chosen else {
                return Ok(None);
            };
            id
        } else if let Some(first) = matching.first() {
            first.id.clone()
        } else {
            self.create_default_config_for_root(&root, hint_path.as_deref()).id
        };

        match launch_mode {
            Some(debug) => {
                let op = self.launch_config(&cfg_id, debug, ctx)?;
                Ok(Some(op))
            }
            None => {
                self.open_webview_tab("config", json!({ "configId": cfg_id }), Some(ctx));
                Ok(Some(cfg_id))
            }
        }
    }

    fn handle_webview_rpc(
        &mut self,
        reply_view: &str,
        id: Value,
        method: &str,
        params: &Value,
        ctx: &Invocation<'_>,
    ) {
        let res: Result<Value, String> = match method {
            "getSnapshot" => {
                let proj = self.resolve_project(Some(ctx));
                let root = self
                    .ensure_scanned(Some(ctx), false)
                    .unwrap_or_else(|| self.current_project_root());
                self.ensure_jdks_loaded(proj.as_ref(), false);
                Ok(self.build_snapshot_json(&root))
            }
            "refreshAll" => {
                let proj = self.resolve_project(Some(ctx));
                let root = self
                    .ensure_scanned(Some(ctx), true)
                    .unwrap_or_else(|| self.current_project_root());
                self.ensure_jdks_loaded(proj.as_ref(), true);
                self.sync_ui_surfaces(Some(&root));
                Ok(self.build_snapshot_json(&root))
            }
            "detectServers" => {
                let proj = self.resolve_project(Some(ctx));
                let root = proj
                    .as_ref()
                    .and_then(|p| p.root().ok())
                    .unwrap_or_else(|| self.current_project_root());
                let _task = host::begin_task("Detecting Tomcat servers...", true);
                match detect_servers(proj.as_ref()) {
                    Ok(list) => {
                        for p in list {
                            self.upsert_server_from_probe(p, None);
                        }
                        self.ensure_jdks_loaded(proj.as_ref(), true);
                        self.sync_ui_surfaces(Some(&root));
                        Ok(self.build_snapshot_json(&root))
                    }
                    Err(e) => Err(e.to_string()),
                }
            }
            "detectJdks" => {
                let proj = self.resolve_project(Some(ctx));
                match detect_jdks(proj.as_ref()) {
                    Ok(list) => {
                        self.jdks = list;
                        let root = self.current_project_root();
                        Ok(self.build_snapshot_json(&root))
                    }
                    Err(e) => Err(e.to_string()),
                }
            }
            "addServer" => {
                let path = params.get("path").and_then(Value::as_str).unwrap_or("").trim();
                let proj = self.resolve_project(Some(ctx));
                let chosen = if path.is_empty() {
                    host::pick_directory(
                        if is_zh() {
                            "选择 Apache Tomcat 安装目录"
                        } else {
                            "Select Apache Tomcat Installation Directory"
                        },
                        None,
                    )
                    .map_err(|e| e.to_string())
                    .and_then(|opt| opt.ok_or_else(|| "Cancelled".to_owned()))
                } else {
                    Ok(path.to_owned())
                };
                match chosen.and_then(|dir| {
                    let _task = host::begin_task("Probing Tomcat server...", true);
                    probe_server(&dir, proj.as_ref()).map_err(|e| e.to_string())
                }) {
                    Ok(probe) => {
                        let srv = self.upsert_server_from_probe(probe, None);
                        let root = proj
                            .as_ref()
                            .and_then(|p| p.root().ok())
                            .unwrap_or_else(|| self.current_project_root());
                        self.sync_ui_surfaces(Some(&root));
                        Ok(json!({ "server": srv, "snapshot": self.build_snapshot_json(&root) }))
                    }
                    Err(e) => Err(e),
                }
            }
            "updateServer" => {
                let server_id = params.get("serverId").and_then(Value::as_str).unwrap_or("");
                let name = params.get("name").and_then(Value::as_str).unwrap_or("").trim();
                if let Some(srv) = self.servers.iter_mut().find(|s| s.id == server_id) {
                    if !name.is_empty() {
                        srv.name = name.to_owned();
                    }
                    self.persist_servers();
                    let root = self.current_project_root();
                    self.sync_ui_surfaces(Some(&root));
                    Ok(self.build_snapshot_json(&root))
                } else {
                    Err("Server not found".into())
                }
            }
            "reloadServerUsers" => {
                let server_id = params.get("serverId").and_then(Value::as_str).unwrap_or("");
                let proj = self.resolve_project(Some(ctx));
                if let Some(home) = self
                    .servers
                    .iter()
                    .find(|s| s.id == server_id)
                    .map(|s| s.tomcat_home.clone())
                {
                    match read_tomcat_users(&home, proj.as_ref()) {
                        Ok(users) => {
                            if let Some(srv) = self.servers.iter_mut().find(|s| s.id == server_id) {
                                srv.imported_users = users;
                            }
                            self.persist_servers();
                            let root = self.current_project_root();
                            self.sync_ui_surfaces(Some(&root));
                            Ok(self.build_snapshot_json(&root))
                        }
                        Err(e) => Err(e.to_string()),
                    }
                } else {
                    Err("Server not found".into())
                }
            }
            "saveServerUsers" => {
                let server_id = params.get("serverId").and_then(Value::as_str).unwrap_or("");
                match serde_json::from_value::<Vec<TomcatUser>>(
                    params.get("managedUsers").cloned().unwrap_or_else(|| json!([])),
                ) {
                    Ok(users) => {
                        let mut seen = BTreeSet::new();
                        let mut dup = None;
                        for u in &users {
                            let uname = u.username.trim();
                            if uname.is_empty() {
                                dup = Some("Username cannot be empty".to_owned());
                                break;
                            }
                            if !seen.insert(uname.to_owned()) {
                                dup = Some(format!("Duplicate managed username: {uname}"));
                                break;
                            }
                        }
                        if let Some(err) = dup {
                            Err(err)
                        } else if let Some(srv) = self.servers.iter_mut().find(|s| s.id == server_id) {
                            srv.managed_users = users
                                .into_iter()
                                .map(|mut u| {
                                    u.username = u.username.trim().to_owned();
                                    u.roles = u.roles.trim().to_owned();
                                    u
                                })
                                .collect();
                            self.persist_servers();
                            let root = self.current_project_root();
                            self.sync_ui_surfaces(Some(&root));
                            Ok(self.build_snapshot_json(&root))
                        } else {
                            Err("Server not found".into())
                        }
                    }
                    Err(e) => Err(format!("Invalid users payload: {e}")),
                }
            }
            "setDefaultServer" => {
                let server_id = params.get("serverId").and_then(Value::as_str).unwrap_or("");
                if self.servers.iter().any(|s| s.id == server_id) {
                    for s in &mut self.servers {
                        s.is_default = s.id == server_id;
                    }
                    self.persist_servers();
                    let root = self.current_project_root();
                    self.sync_ui_surfaces(Some(&root));
                    Ok(self.build_snapshot_json(&root))
                } else {
                    Err("Server not found".into())
                }
            }
            "deleteServer" => {
                let server_id = params.get("serverId").and_then(Value::as_str).unwrap_or("");
                self.servers.retain(|s| s.id != server_id);
                if !self.servers.is_empty() && !self.servers.iter().any(|s| s.is_default) {
                    self.servers[0].is_default = true;
                }
                self.persist_servers();
                let root = self.current_project_root();
                self.sync_ui_surfaces(Some(&root));
                Ok(self.build_snapshot_json(&root))
            }
            "listTomcatVersions" => {
                let proj = self.resolve_project(Some(ctx));
                list_tomcat_versions(proj.as_ref())
                    .map(|versions| json!({ "versions": versions }))
                    .map_err(|e| e.to_string())
            }
            "downloadTomcat" => {
                let version = params.get("version").and_then(Value::as_str).unwrap_or("").trim();
                let install_dir = params.get("installDir").and_then(Value::as_str);
                let proj = self.resolve_project(Some(ctx));
                let _task = host::begin_task(
                    &format!("Downloading Apache Tomcat {version}..."),
                    true,
                );
                match download_tomcat(version, install_dir, proj.as_ref()) {
                    Ok(dl) => {
                        let srv = self.upsert_server_from_probe(dl.server.clone(), Some(true));
                        let root = self.current_project_root();
                        self.sync_ui_surfaces(Some(&root));
                        Ok(json!({
                            "download": dl,
                            "server": srv,
                            "snapshot": self.build_snapshot_json(&root),
                        }))
                    }
                    Err(e) => Err(e.to_string()),
                }
            }
            "httpsStatus" => {
                let keystore = params.get("keystorePath").and_then(Value::as_str).unwrap_or("");
                let proj = self.resolve_project(Some(ctx));
                https_status(keystore, proj.as_ref())
                    .map(|status| json!({ "status": status }))
                    .map_err(|e| e.to_string())
            }
            "httpsSetup" => {
                let mode = params.get("mode").and_then(Value::as_str).unwrap_or("local-ca");
                let keystore = params.get("keystorePath").and_then(Value::as_str).unwrap_or("");
                let password = params.get("password").and_then(Value::as_str).unwrap_or("changeit");
                let proj = self.resolve_project(Some(ctx));
                https_setup(mode, keystore, password, proj.as_ref())
                    .map(|setup| json!({ "setup": setup }))
                    .map_err(|e| e.to_string())
            }
            "dismissConfigureTip" => {
                self.configure_tip_dismissed = true;
                let _ = host::storage::set(STORAGE_CONFIGURE_TIP_DISMISSED_KEY, "true");
                Ok(json!({ "dismissed": true }))
            }
            "createConfig" => {
                let root = self
                    .ensure_scanned(Some(ctx), false)
                    .unwrap_or_else(|| self.current_project_root());
                let hint = params.get("sourcePath").and_then(Value::as_str);
                let cfg = self.create_default_config_for_root(&root, hint);
                self.sync_ui_surfaces(Some(&root));
                Ok(json!({ "config": cfg, "snapshot": self.build_snapshot_json(&root) }))
            }
            "importIdeaConfigs" => {
                let proj = self.resolve_project(Some(ctx));
                let root = self
                    .ensure_scanned(Some(ctx), true)
                    .unwrap_or_else(|| self.current_project_root());
                let imported = proj
                    .as_ref()
                    .map(|p| self.import_idea_configs_for_project(p, &root))
                    .unwrap_or(0);
                self.sync_ui_surfaces(Some(&root));
                Ok(json!({ "imported": imported, "snapshot": self.build_snapshot_json(&root) }))
            }
            "saveConfig" => {
                match serde_json::from_value::<SmartTomcatProConfig>(
                    params.get("config").cloned().unwrap_or(Value::Null),
                ) {
                    Ok(mut incoming) => {
                        if let Err(msg) = validate_config(&incoming).and_then(|()| self.validate_catalina_base_not_home(&incoming)) {
                            Err(msg)
                        } else {
                            if incoming.cache_max_size == 0 {
                                incoming.cache_max_size = 102400;
                            }
                            for dep in &mut incoming.deployments {
                                dep.context_path = normalize_context_path(&dep.context_path);
                                if dep.id.trim().is_empty() {
                                    dep.id = self.next_id("dep");
                                }
                            }
                            for t in &mut incoming.before_launch_tasks {
                                if t.id.trim().is_empty() {
                                    t.id = self.next_id("task");
                                }
                            }
                            if incoming.project_root.is_empty() {
                                incoming.project_root = self.current_project_root();
                            }
                            if let Some(pos) = self.configs.iter().position(|c| c.id == incoming.id) {
                                self.configs[pos] = incoming.clone();
                            } else {
                                if incoming.id.trim().is_empty() {
                                    incoming.id = self.next_id("cfg");
                                }
                                self.configs.push(incoming.clone());
                            }
                            self.persist_configs();
                            let root = incoming.project_root.clone();
                            self.sync_ui_surfaces(Some(&root));
                            Ok(json!({ "config": incoming, "snapshot": self.build_snapshot_json(&root) }))
                        }
                    }
                    Err(e) => Err(format!("Invalid config payload: {e}")),
                }
            }
            "deleteConfig" => {
                let cfg_id = params.get("configId").and_then(Value::as_str).unwrap_or("");
                self.configs.retain(|c| c.id != cfg_id);
                self.previews.remove(cfg_id);
                self.persist_configs();
                let root = self.current_project_root();
                self.sync_ui_surfaces(Some(&root));
                Ok(self.build_snapshot_json(&root))
            }
            "duplicateConfig" => {
                let cfg_id = params.get("configId").and_then(Value::as_str).unwrap_or("");
                if let Some(orig) = self.configs.iter().find(|c| c.id == cfg_id).cloned() {
                    let mut copy = orig.clone();
                    copy.id = self.next_id("cfg");
                    let base_name = format!("{} (Copy)", orig.name.trim());
                    let mut candidate = base_name.clone();
                    let mut idx = 2usize;
                    while self
                        .configs
                        .iter()
                        .any(|c| c.project_root == orig.project_root && c.name == candidate)
                    {
                        candidate = format!("{base_name} {idx}");
                        idx += 1;
                    }
                    copy.name = candidate;
                    while self
                        .configs
                        .iter()
                        .any(|c| c.project_root == orig.project_root && c.http_port == copy.http_port)
                        && copy.http_port < 65535
                    {
                        copy.http_port += 1;
                    }
                    if copy.admin_port > 0 {
                        while self
                            .configs
                            .iter()
                            .any(|c| c.project_root == orig.project_root && c.admin_port == copy.admin_port)
                            && copy.admin_port < 65535
                        {
                            copy.admin_port += 1;
                        }
                    }
                    self.configs.push(copy.clone());
                    self.persist_configs();
                    let root = copy.project_root.clone();
                    self.sync_ui_surfaces(Some(&root));
                    Ok(json!({ "config": copy, "snapshot": self.build_snapshot_json(&root) }))
                } else {
                    Err("Configuration not found".into())
                }
            }
            "toggleConsoleHighlight" => {
                let next = !self.is_console_highlighting_enabled();
                self.console_highlight_override = Some(next);
                self.persist_console_override();
                self.sync_console_rules();
                Ok(json!({ "enabled": next }))
            }
            "browseDirectory" => {
                let initial = params
                    .get("initial")
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty());
                let title = params
                    .get("title")
                    .and_then(Value::as_str)
                    .unwrap_or("Select Directory");
                match host::pick_directory(title, initial) {
                    Ok(Some(path)) => {
                        let root = self.current_project_root();
                        let rel = if params.get("relative").and_then(Value::as_bool) == Some(true)
                            && !root.is_empty()
                        {
                            relative_path(&root, &path)
                        } else {
                            path
                        };
                        Ok(json!({ "path": rel }))
                    }
                    Ok(None) => Ok(json!({ "path": Value::Null })),
                    Err(e) => Err(e.to_string()),
                }
            }
            "browseFile" => {
                let title = params
                    .get("title")
                    .and_then(Value::as_str)
                    .unwrap_or("Select File");
                let extensions: Vec<String> = params
                    .get("extensions")
                    .and_then(Value::as_array)
                    .map(|arr| {
                        arr.iter()
                            .filter_map(Value::as_str)
                            .map(str::to_owned)
                            .collect()
                    })
                    .unwrap_or_default();
                let filter_name = params
                    .get("filterName")
                    .and_then(Value::as_str)
                    .unwrap_or("Files")
                    .to_owned();
                let filters = if extensions.is_empty() {
                    Vec::new()
                } else {
                    vec![FileFilter {
                        name: filter_name,
                        extensions,
                    }]
                };
                let dialog = FileDialog {
                    save: false,
                    name: None,
                    filters,
                };
                match host::pick_file(title, &dialog) {
                    Ok(Some(path)) => {
                        let root = self.current_project_root();
                        let rel = if params.get("relative").and_then(Value::as_bool) == Some(true)
                            && !root.is_empty()
                        {
                            relative_path(&root, &path)
                        } else {
                            path
                        };
                        Ok(json!({ "path": rel }))
                    }
                    Ok(None) => Ok(json!({ "path": Value::Null })),
                    Err(e) => Err(e.to_string()),
                }
            }
            "openSettings" => host::open_settings(None)
                .map(|_| json!({ "opened": true }))
                .map_err(|e| e.to_string()),
            "openPermissions" => host::open_permissions()
                .map(|_| json!({ "opened": true }))
                .map_err(|e| e.to_string()),
            "openInRunConfigs" => {
                let cfg_id = params.get("configId").and_then(Value::as_str).unwrap_or("");
                if let Some(cfg) = self.configs.iter().find(|c| c.id == cfg_id).cloned() {
                    self.upsert_native_run_config(&cfg)
                        .map_err(|e| e.to_string())
                        .and_then(|saved_id| {
                            host::open_edit_configurations(Some(&saved_id))
                                .map(|_| json!({ "id": saved_id }))
                                .map_err(|e| e.to_string())
                        })
                } else {
                    Err("Configuration not found".into())
                }
            }
            "listFilesInDir" => {
                let dir = params.get("dir").and_then(Value::as_str).unwrap_or("").trim();
                let ext = params.get("ext").and_then(Value::as_str);
                let proj = self.resolve_project(Some(ctx));
                let target_dir = if dir.is_empty() {
                    self.current_project_root()
                } else {
                    dir.to_owned()
                };
                list_files_in_dir(&target_dir, ext, proj.as_ref())
                    .map(|res| json!(res))
                    .map_err(|e| e.to_string())
            }
            "runConfig" => {
                let cfg_id = params.get("configId").and_then(Value::as_str).unwrap_or("");
                let debug = params.get("debug").and_then(Value::as_bool).unwrap_or(false);
                self.launch_config(cfg_id, debug, ctx)
                    .map(|op| {
                        json!({
                            "operationId": op,
                            "snapshot": self.build_snapshot_json(&self.current_project_root())
                        })
                    })
                    .map_err(|e| e.to_string())
            }
            "stopConfig" => {
                let cfg_id = params.get("configId").and_then(Value::as_str).unwrap_or("");
                let proj = self.resolve_project(Some(ctx));
                if self.configs.iter().any(|c| c.id == cfg_id) {
                    match self.stop_config_instance(cfg_id, proj.as_ref()) {
                        Ok(()) => {
                            let root = self.current_project_root();
                            self.sync_ui_surfaces(Some(&root));
                            Ok(self.build_snapshot_json(&root))
                        }
                        Err(e) => Err(e.to_string()),
                    }
                } else {
                    Err("Configuration not found".into())
                }
            }
            "restartConfig" => {
                let cfg_id = params.get("configId").and_then(Value::as_str).unwrap_or("");
                self.restart_config(cfg_id, ctx)
                    .map(|op| {
                        json!({
                            "operationId": op,
                            "snapshot": self.build_snapshot_json(&self.current_project_root())
                        })
                    })
                    .map_err(|e| e.to_string())
            }
            "buildBeforeLaunch" => {
                let cfg_id = params.get("configId").and_then(Value::as_str).unwrap_or("");
                let proj = self.resolve_project(Some(ctx));
                let root = proj
                    .as_ref()
                    .and_then(|p| p.root().ok())
                    .unwrap_or_else(|| self.current_project_root());
                if let Some(cfg) = self.configs.iter().find(|c| c.id == cfg_id).cloned() {
                    let build_res = ensure_call_budget(MIN_BUILD_BUDGET_MS, "build-before-launch")
                        .and_then(|()| {
                            let _task = host::begin_task(
                                &format!("Building before launch: {}", cfg.name),
                                true,
                            );
                            self.prepare_spec_for_config(&cfg, proj.as_ref(), &root, false)
                                .and_then(|(_, _, spec)| build_before_launch(&spec, proj.as_ref()))
                        });
                    match build_res {
                        Ok(res) => Ok(json!({ "build": res })),
                        Err(e) => Err(e.to_string()),
                    }
                } else {
                    Err("Configuration not found".into())
                }
            }
            "openBrowser" => {
                let cfg_id = params.get("configId").and_then(Value::as_str).unwrap_or("");
                let explicit_ctx = params.get("contextPath").and_then(Value::as_str);
                if let Some(cfg) = self.configs.iter().find(|c| c.id == cfg_id) {
                    let url = match explicit_ctx {
                        Some(cp) => build_deployment_url(cfg, cp),
                        None => build_app_url(cfg),
                    };
                    host::open_url(&url)
                        .map(|_| json!({ "url": url }))
                        .map_err(|e| e.to_string())
                } else {
                    Err("Configuration not found".into())
                }
            }
            "previewConfig" => {
                let cfg_id = params.get("configId").and_then(Value::as_str).unwrap_or("");
                let proj = self.resolve_project(Some(ctx));
                let root = proj
                    .as_ref()
                    .and_then(|p| p.root().ok())
                    .unwrap_or_else(|| self.current_project_root());
                if let Some(cfg) = self.configs.iter().find(|c| c.id == cfg_id).cloned() {
                    match self
                        .prepare_spec_for_config(&cfg, proj.as_ref(), &root, false)
                        .and_then(|(_, _, spec)| preview_config(&spec, proj.as_ref()))
                    {
                        Ok(prev) => {
                            self.previews.insert(cfg_id.to_owned(), prev.clone());
                            host::refresh_view("smart-tomcat-pro-services");
                            Ok(json!({
                                "preview": prev,
                                "portsSummary": summarize_server_xml_ports(&cfg),
                            }))
                        }
                        Err(e) => Err(e.to_string()),
                    }
                } else {
                    Err("Configuration not found".into())
                }
            }
            "openConfigFile" => {
                let cfg_id = params.get("configId").and_then(Value::as_str).unwrap_or("");
                let target = params
                    .get("target")
                    .and_then(Value::as_str)
                    .unwrap_or("server.xml");
                let context_file = params.get("contextFileName").and_then(Value::as_str);
                let proj = self.resolve_project(Some(ctx));
                let root = proj
                    .as_ref()
                    .and_then(|p| p.root().ok())
                    .unwrap_or_else(|| self.current_project_root());
                if let Some(cfg) = self.configs.iter().find(|c| c.id == cfg_id).cloned() {
                    match self
                        .prepare_spec_for_config(&cfg, proj.as_ref(), &root, false)
                        .and_then(|(_, _, spec)| materialize_config(&spec, proj.as_ref()))
                    {
                        Ok(mat) => {
                            let file_path = match target {
                                "context.xml" => {
                                    if let Some(cf) = context_file.filter(|s| !s.trim().is_empty()) {
                                        crate::launcher::join_host_path(
                                            &crate::launcher::join_host_path(
                                                &mat.catalina_base,
                                                "conf/Catalina/localhost",
                                            ),
                                            cf,
                                        )
                                    } else {
                                        mat.context_xml_path
                                    }
                                }
                                "tomcat-users.xml" => mat.tomcat_users_xml_path,
                                _ => mat.server_xml_path,
                            };
                            host::open_location(&file_path, 0, 0)
                                .map(|_| json!({ "path": file_path }))
                                .map_err(|e| e.to_string())
                        }
                        Err(e) => Err(e.to_string()),
                    }
                } else {
                    Err("Configuration not found".into())
                }
            }
            "cleanCache" => {
                let cfg_id = params.get("configId").and_then(Value::as_str).unwrap_or("");
                let proj = self.resolve_project(Some(ctx));
                if let Some(cfg) = self.configs.iter().find(|c| c.id == cfg_id).cloned() {
                    let plugin_dir = host::fs::plugin_dir().map_err(|e| e.to_string());
                    match plugin_dir.and_then(|dir| {
                        let base = effective_catalina_base(&dir, &cfg, &cfg.project_root);
                        clean_cache(&base, proj.as_ref()).map_err(|e| e.to_string())
                    }) {
                        Ok(()) => {
                            self.logs_cache.remove(cfg_id);
                            host::refresh_view("smart-tomcat-pro-services");
                            Ok(json!({ "cleaned": true }))
                        }
                        Err(e) => Err(e),
                    }
                } else {
                    Err("Configuration not found".into())
                }
            }
            "readLogs" => {
                let cfg_id = params.get("configId").and_then(Value::as_str).unwrap_or("");
                let file = params.get("file").and_then(Value::as_str);
                let tail = params.get("tail").and_then(Value::as_u64).unwrap_or(300) as u32;
                let clear = params.get("clear").and_then(Value::as_bool).unwrap_or(false);
                let proj = self.resolve_project(Some(ctx));
                let target_cfg = self
                    .configs
                    .iter()
                    .find(|c| c.id == cfg_id)
                    .cloned()
                    .or_else(|| {
                        params
                            .get("config")
                            .cloned()
                            .and_then(|v| serde_json::from_value::<SmartTomcatProConfig>(v).ok())
                    });
                if let Some(cfg) = target_cfg {
                    let eff_root = if cfg.project_root.is_empty() {
                        self.current_project_root()
                    } else {
                        cfg.project_root.clone()
                    };
                    match host::fs::plugin_dir()
                        .map(|dir| effective_catalina_base(&dir, &cfg, &eff_root))
                        .and_then(|base| read_logs(&base, file, tail, clear, proj.as_ref()))
                    {
                        Ok(logs) => {
                            if !cfg_id.is_empty() {
                                self.logs_cache.insert(cfg_id.to_owned(), logs.content.clone());
                                host::refresh_view(VIEW_SERVICES_ID);
                            }
                            Ok(json!({ "logs": logs }))
                        }
                        Err(e) => Err(e.to_string()),
                    }
                } else {
                    Err("Configuration not found".into())
                }
            }
            "openServersPanel" => {
                self.open_webview_tab("servers", json!({}), Some(ctx));
                Ok(json!({ "opened": true }))
            }
            "openLogFile" => {
                let path = params.get("path").and_then(Value::as_str).unwrap_or("");
                if path.trim().is_empty() {
                    Err("No log file selected".into())
                } else {
                    host::open_location(path, 0, 0)
                        .map(|_| json!({ "path": path }))
                        .map_err(|e| e.to_string())
                }
            }
            "copyText" => {
                let text = params.get("text").and_then(Value::as_str).unwrap_or("");
                host::copy_to_clipboard(text)
                    .map(|_| json!({ "copied": true }))
                    .map_err(|e| e.to_string())
            }
            _ => Err(format!("Unknown RPC method: {method}")),
        };

        let msg = match res {
            Ok(data) => json!({ "op": "rpc-result", "id": id, "ok": true, "data": data }),
            Err(err) => json!({ "op": "rpc-result", "id": id, "ok": false, "error": err }),
        };
        let _ = host::post_view_message(reply_view, &msg.to_string());
    }
}

impl Plugin for SmartTomcatProPlugin {
    fn activate(&mut self, ctx: &Context) -> Result<(), Error> {
        if ctx.has("storage") {
            self.ensure_storage_loaded();
        } else {
            self.storage_loaded = true;
        }
        if ctx.has("events") {
            let _ = host::subscribe(EventKind::RunStarted);
            let _ = host::subscribe(EventKind::RunExited);
            let _ = host::subscribe(EventKind::BuildSynced);
            let _ = host::subscribe(EventKind::JavaClassesRedefined);
            let _ = host::subscribe(EventKind::SettingsChanged);
            let _ = host::subscribe(EventKind::ProjectClosed);
            let _ = host::subscribe_paths_with_options(
                "files-changed",
                &SubscriptionOptions {
                    globs: vec![
                        "**/pom.xml".to_owned(),
                        "**/build.gradle*".to_owned(),
                        "**/WEB-INF/web.xml".to_owned(),
                        "**/*.war".to_owned(),
                        ".idea/artifacts/*.xml".to_owned(),
                        ".idea/runConfigurations/*.xml".to_owned(),
                        ".run/*.run.xml".to_owned(),
                    ],
                    debounce_ms: Some(350),
                },
            );
        }
        self.sync_console_rules();
        let root = if ctx.has("project.read") {
            self.resolve_project(None)
                .and_then(|p| p.root().ok())
                .unwrap_or_default()
        } else {
            String::new()
        };
        self.sync_ui_surfaces(Some(&root));
        Ok(())
    }

    fn deactivate(&mut self) {
        self.active_tasks.clear();
        let _ = host::set_console_rules(&[]);
        let _ = host::set_console_links(&[]);
    }

    fn run_command(
        &mut self,
        id: &str,
        ctx: &Invocation,
        arg: Option<&str>,
    ) -> Result<Option<String>, Error> {
        self.ensure_storage_loaded();
        match id {
            "open" => {
                self.open_webview_tab("config", json!({}), Some(ctx));
                Ok(None)
            }
            "open-servers" => {
                if host::reveal_view(VIEW_SERVER_MANAGER_ID).is_err() {
                    self.open_webview_tab("servers", json!({}), Some(ctx));
                }
                Ok(None)
            }
            "download-tomcat" => {
                self.open_webview_tab("servers", json!({ "openDownloadModal": true }), Some(ctx));
                Ok(None)
            }
            "https-setup" => {
                if host::reveal_view(VIEW_HTTPS_WIZARD_ID).is_err() {
                    self.open_webview_tab("config", json!({ "openHttpsWizard": true }), Some(ctx));
                }
                Ok(None)
            }
            "add-server" => self.cmd_add_server(ctx),
            "detect-servers" => self.cmd_detect_servers(ctx),
            "new-config" => {
                let root = self
                    .ensure_scanned(Some(ctx), true)
                    .unwrap_or_else(|| self.current_project_root());
                let cfg = self.create_default_config_for_root(&root, None);
                self.sync_ui_surfaces(Some(&root));
                self.open_webview_tab("config", json!({ "configId": cfg.id }), Some(ctx));
                Ok(Some(cfg.id))
            }
            "import-idea-configs" => {
                let proj = self
                    .resolve_project(Some(ctx))
                    .ok_or_else(|| Error::NotFound("No open project".into()))?;
                let root = self
                    .ensure_scanned(Some(ctx), true)
                    .unwrap_or_else(|| self.current_project_root());
                let added = self.import_idea_configs_for_project(&proj, &root);
                self.sync_ui_surfaces(Some(&root));
                host::notify(
                    NotificationLevel::Info,
                    "SmartTomcat Pro",
                    &if is_zh() {
                        format!("已从 IntelliJ IDEA 配置中导入 {added} 个运行配置。")
                    } else {
                        format!("Imported {added} SmartTomcat configuration(s) from IDEA files.")
                    },
                );
                Ok(Some(added.to_string()))
            }
            "build-before-launch" => {
                let cfg_id = self.resolve_target_config_id(arg, ctx, true)?;
                let proj = self.resolve_project(Some(ctx));
                let root = proj
                    .as_ref()
                    .and_then(|p| p.root().ok())
                    .unwrap_or_else(|| self.current_project_root());
                let cfg = self
                    .configs
                    .iter()
                    .find(|c| c.id == cfg_id)
                    .cloned()
                    .ok_or_else(|| Error::NotFound("Configuration not found".into()))?;
                ensure_call_budget(MIN_BUILD_BUDGET_MS, "build-before-launch")?;
                let _task = host::begin_task(
                    &format!("Building before launch: {}", cfg.name),
                    true,
                );
                let res = self
                    .prepare_spec_for_config(&cfg, proj.as_ref(), &root, false)
                    .and_then(|(_, _, spec)| build_before_launch(&spec, proj.as_ref()))?;
                host::notify(
                    NotificationLevel::Info,
                    "SmartTomcat Pro",
                    &if is_zh() {
                        format!("启动前构建完成：{}", cfg.name)
                    } else {
                        format!("Before-launch build succeeded: {}", cfg.name)
                    },
                );
                Ok(Some(res.command))
            }
            "run-config" => {
                let cfg_id = self.resolve_target_config_id(arg, ctx, true)?;
                let op = self.launch_config(&cfg_id, false, ctx)?;
                Ok(Some(op))
            }
            "debug-config" => {
                let cfg_id = self.resolve_target_config_id(arg, ctx, true)?;
                let op = self.launch_config(&cfg_id, true, ctx)?;
                Ok(Some(op))
            }
            "stop-config" => {
                let cfg_id = self.resolve_target_config_id(arg, ctx, true)?;
                let proj = self.resolve_project(Some(ctx));
                if !self.configs.iter().any(|c| c.id == cfg_id) {
                    return Err(Error::NotFound("Configuration not found".into()));
                }
                self.stop_config_instance(&cfg_id, proj.as_ref())?;
                let root = self.current_project_root();
                self.sync_ui_surfaces(Some(&root));
                Ok(None)
            }
            "restart-config" => {
                let cfg_id = self.resolve_target_config_id(arg, ctx, true)?;
                let op = self.restart_config(&cfg_id, ctx)?;
                Ok(Some(op))
            }
            "open-browser" => {
                if let Some(link_url) = arg
                    .and_then(|a| serde_json::from_str::<Value>(a.trim()).ok())
                    .and_then(|v| v.get("text").and_then(Value::as_str).map(str::trim).map(str::to_owned))
                    .filter(|u| u.starts_with("http://") || u.starts_with("https://"))
                {
                    host::open_url(&link_url)?;
                    return Ok(Some(link_url));
                }
                let cfg_id = self.resolve_target_config_id(arg, ctx, true)?;
                let cfg = self
                    .configs
                    .iter()
                    .find(|c| c.id == cfg_id)
                    .ok_or_else(|| Error::NotFound("Configuration not found".into()))?;
                let url = build_app_url(cfg);
                host::open_url(&url)?;
                Ok(Some(url))
            }
            "clean-cache" => {
                let cfg_id = self.resolve_target_config_id(arg, ctx, true)?;
                let proj = self.resolve_project(Some(ctx));
                let cfg = self
                    .configs
                    .iter()
                    .find(|c| c.id == cfg_id)
                    .cloned()
                    .ok_or_else(|| Error::NotFound("Configuration not found".into()))?;
                let plugin_dir = host::fs::plugin_dir()?;
                let base = effective_catalina_base(&plugin_dir, &cfg, &cfg.project_root);
                clean_cache(&base, proj.as_ref())?;
                self.logs_cache.remove(&cfg_id);
                host::notify(
                    NotificationLevel::Info,
                    "SmartTomcat Pro",
                    &if is_zh() {
                        format!("已清理缓存：{}", cfg.name)
                    } else {
                        format!("Cleaned work/temp/logs cache for {}", cfg.name)
                    },
                );
                Ok(None)
            }
            "refresh" => {
                let root = self
                    .ensure_scanned(Some(ctx), true)
                    .unwrap_or_else(|| self.current_project_root());
                self.sync_ui_surfaces(Some(&root));
                Ok(None)
            }
            "toggle-console-highlight" => {
                let next = !self.is_console_highlighting_enabled();
                self.console_highlight_override = Some(next);
                self.persist_console_override();
                self.sync_console_rules();
                Ok(Some(next.to_string()))
            }
            "quick-run-here" => self.cmd_quick_here(ctx, arg, Some(false)),
            "quick-debug-here" => self.cmd_quick_here(ctx, arg, Some(true)),
            "create-config-here" => self.cmd_quick_here(ctx, arg, None),
            "prepare-run-config" => self.cmd_prepare_run_config(ctx, arg),
            "open-settings" => {
                host::open_settings(None)?;
                Ok(None)
            }
            "open-in-edit-configs" => {
                let cfg_id = self.resolve_target_config_id(arg, ctx, true)?;
                let cfg = self
                    .configs
                    .iter()
                    .find(|c| c.id == cfg_id)
                    .cloned()
                    .ok_or_else(|| Error::NotFound("Configuration not found".into()))?;
                let saved_id = self.upsert_native_run_config(&cfg)?;
                host::open_edit_configurations(Some(&saved_id))?;
                Ok(Some(saved_id))
            }
            _ => Err(Error::NotFound(format!("Unknown command: {id}"))),
        }
    }

    fn handle_events(&mut self, events: &[Event], ctx: &Invocation) {
        self.ensure_storage_loaded();
        let mut settings_dirty = false;
        let mut files_dirty = false;
        let mut sessions_dirty = false;
        let mut build_synced_ok = false;

        for event in events {
            if let Some(started) = event.run_started() {
                self.finish_tasks_for_operation(&started.id);
                let raw_cfg = started
                    .config
                    .strip_prefix("plugin:ruyimg.smart-tomcat-pro:smart-tomcat-pro-config:")
                    .or_else(|| started.config.strip_prefix("plugin:ruyimg.smart-tomcat-pro:"))
                    .unwrap_or(&started.config);
                let stripped_cfg = raw_cfg.strip_prefix("cfg-").unwrap_or(raw_cfg);
                if let Some(cfg) = self
                    .configs
                    .iter()
                    .find(|c| {
                        c.id == started.config
                            || c.id == raw_cfg
                            || c.id == stripped_cfg
                            || format!("cfg-{}", sanitize_config_id(&c.id)) == raw_cfg
                    })
                    .cloned()
                {
                    self.finish_tasks_for_config(&cfg.id);
                    if !self
                        .sessions
                        .iter()
                        .any(|s| s.operation_id == started.id && s.config_id == cfg.id)
                    {
                        let instance_index = (self
                            .sessions
                            .iter()
                            .filter(|s| s.config_id == cfg.id)
                            .map(|s| s.instance_index)
                            .max()
                            .unwrap_or(0))
                            + 1;
                        let urls = build_all_app_urls(&cfg);
                        let url = urls.first().cloned().unwrap_or_else(|| build_app_url(&cfg));
                        if !cfg.allow_multiple_instances {
                            self.sessions.retain(|s| s.config_id != cfg.id);
                        }
                        self.sessions.push(RunningSession {
                            operation_id: started.id,
                            config_id: cfg.id.clone(),
                            config_name: cfg.name.clone(),
                            instance_index,
                            project_root: cfg.project_root.clone(),
                            http_port: cfg.http_port,
                            admin_port: cfg.admin_port,
                            ssl_enabled: cfg.ssl_enabled,
                            ssl_port: cfg.ssl_port,
                            context_path: cfg.primary_context_path(),
                            urls,
                            debug: started.debug,
                            url,
                        });
                        sessions_dirty = true;
                    }
                }
                continue;
            }
            if let Some(exited) = event.run_exited() {
                self.finish_tasks_for_operation(&exited.id);
                let exited_cfg_ids: Vec<String> = self
                    .sessions
                    .iter()
                    .filter(|s| s.operation_id == exited.id)
                    .map(|s| s.config_id.clone())
                    .collect();
                for cfg_id in exited_cfg_ids {
                    self.finish_tasks_for_config(&cfg_id);
                }
                let before = self.sessions.len();
                self.sessions.retain(|s| s.operation_id != exited.id);
                if self.sessions.len() != before {
                    sessions_dirty = true;
                }
                continue;
            }
            match event {
                Event::ProjectClosed(closed_root) => {
                    self.scans.remove(closed_root);
                    self.finish_tasks_for_project(closed_root);
                    if self.last_project_root.as_deref() == Some(closed_root.as_str()) {
                        self.last_project_root = None;
                    }
                    let before = self.sessions.len();
                    self.sessions.retain(|s| s.project_root != *closed_root);
                    if self.sessions.len() != before {
                        sessions_dirty = true;
                    }
                }
                Event::Other { kind, data } if kind == "task-cancelled" => {
                    if let Some(task_id) = Self::parse_cancelled_task_id(data)
                        && let Some(entry) = self.active_tasks.remove(&task_id)
                    {
                        if let Some(op_id) = entry.operation_id.as_deref() {
                            let _ = host::stop_run(op_id);
                            let before = self.sessions.len();
                            self.sessions.retain(|s| s.operation_id != op_id);
                            if self.sessions.len() != before {
                                sessions_dirty = true;
                            }
                        } else if let Some(cfg_id) = entry.config_id.as_deref() {
                            let proj = self.resolve_project(Some(ctx));
                            let _ = self.stop_config_instance(cfg_id, proj.as_ref());
                            sessions_dirty = true;
                        }
                    }
                }
                Event::Other { kind, data } if kind == "build-synced" => {
                    let sync_failed = serde_json::from_str::<Value>(data)
                        .ok()
                        .and_then(|v| v.get("ok").and_then(Value::as_bool))
                        == Some(false);
                    if !sync_failed {
                        files_dirty = true;
                        build_synced_ok = true;
                    }
                }
                Event::Other { kind, data } if kind == "java-classes-redefined" => {
                    if !self.sessions.is_empty()
                        && let Ok(val) = serde_json::from_str::<Value>(data)
                    {
                        let event_session = val.get("session").and_then(Value::as_str).filter(|s| !s.is_empty());
                        let matches_tomcat = match event_session {
                            Some(sid) => self.sessions.iter().any(|s| s.operation_id == sid),
                            None => self.sessions.iter().any(|s| s.debug),
                        };
                        if matches_tomcat {
                            if let Some(err) = val.get("error").and_then(Value::as_str).filter(|s| !s.is_empty()) {
                                host::notify(
                                    NotificationLevel::Warning,
                                    "SmartTomcat Pro HotSwap",
                                    err,
                                );
                            } else if let Some(classes) = val.get("classes").and_then(Value::as_array)
                                && !classes.is_empty()
                            {
                                host::notify(
                                    NotificationLevel::Info,
                                    "SmartTomcat Pro HotSwap",
                                    &format!("Redefined {} class(es) in running JVM", classes.len()),
                                );
                            }
                            sessions_dirty = true;
                        }
                    }
                }
                Event::Other { kind, .. } if kind == "settings-changed" => {
                    settings_dirty = true;
                }
                Event::FilesChanged(_) => {
                    files_dirty = true;
                }
                _ => {}
            }
        }

        if settings_dirty {
            self.sync_console_rules();
        }
        if files_dirty {
            let _ = self.ensure_scanned(Some(ctx), true);
        }
        if build_synced_ok {
            let proj = self.resolve_project(Some(ctx));
            Self::notify_run_configs_changed(proj.as_ref());
        }
        if settings_dirty || files_dirty || sessions_dirty {
            let root = self
                .resolve_project(Some(ctx))
                .and_then(|p| p.root().ok())
                .unwrap_or_else(|| self.current_project_root());
            self.sync_ui_surfaces(Some(&root));
        }
    }
}

impl LaunchConfigurations for SmartTomcatProPlugin {
    fn launch_configurations(&mut self, project_root: &str) -> Vec<PluginLaunchConfiguration> {
        self.ensure_storage_loaded();
        let mut out = vec![PluginLaunchConfiguration {
            config: PluginRunConfiguration {
                id: RUNNER_CONFIG_ID.to_owned(),
                name: "SmartTomcat Pro Runner".to_owned(),
                program: "java".to_owned(),
                args: Vec::new(),
                cwd: None,
                test: false,
                framework: None,
            },
            env: Vec::new(),
            debugger: Some(Debugger::Launch {
                language: "java".to_owned(),
            }),
        }];

        let Ok((plugin_dir, launcher_jar)) = ensure_launcher_jar() else {
            return out;
        };
        let add_opens = self.host_java_is_9_or_newer(None);

        for cfg in self.configs_for_root(project_root) {
            let Some(server) = self
                .servers
                .iter()
                .find(|s| s.id == cfg.server_id)
                .or_else(|| self.default_server())
            else {
                continue;
            };
            let eff_root = if cfg.project_root.is_empty() {
                project_root.to_owned()
            } else {
                cfg.project_root.clone()
            };
            let catalina_base = effective_catalina_base(&plugin_dir, &cfg, &eff_root);
            let spec_path = launch_spec_path(&plugin_dir, &eff_root, &cfg.id);
            let args = build_java_boot_args(
                &launcher_jar,
                server,
                &cfg,
                &catalina_base,
                &spec_path,
                add_opens,
            );
            let (safe_env, _) = filter_safe_launch_env(&cfg.env_vars);
            let safe_id = format!("cfg-{}", sanitize_config_id(&cfg.id));
            let display_name = cfg
                .name
                .replace(['\r', '\n'], " ")
                .chars()
                .take(120)
                .collect::<String>();
            if out.iter().any(|c| c.config.id == safe_id) {
                continue;
            }
            out.push(PluginLaunchConfiguration {
                config: PluginRunConfiguration {
                    id: safe_id,
                    name: if display_name.is_empty() {
                        "SmartTomcat Pro".to_owned()
                    } else {
                        display_name
                    },
                    program: "java".to_owned(),
                    args,
                    cwd: None,
                    test: false,
                    framework: None,
                },
                env: safe_env,
                debugger: Some(Debugger::Launch {
                    language: "java".to_owned(),
                }),
            });
        }
        out
    }
}

impl Views for SmartTomcatProPlugin {
    fn render(
        &mut self,
        view: &str,
        _viewport: Option<Viewport>,
        ctx: &Invocation,
    ) -> Result<View, Error> {
        self.ensure_storage_loaded();
        match view {
            VIEW_PANEL_ID
            | VIEW_RUN_CONFIG_ID
            | VIEW_SERVER_MANAGER_ID
            | VIEW_HTTPS_WIZARD_ID => Ok(View::message("SmartTomcat Pro")),
            VIEW_SERVICES_ID => {
                let root = self
                    .ensure_scanned(Some(ctx), false)
                    .unwrap_or_else(|| self.current_project_root());
                let cfgs = self.configs_for_root(&root);
                let detected = self
                    .scans
                    .get(&root)
                    .map(|s| s.artifacts.as_slice())
                    .unwrap_or(&[]);
                Ok(render_services_view(
                    &cfgs,
                    &self.servers,
                    &self.sessions,
                    detected,
                    is_zh(),
                ))
            }
            _ => Err(Error::NotFound(format!("Unknown view: {view}"))),
        }
    }

    fn handle(&mut self, view: &str, event: ViewEvent, ctx: &Invocation) -> Result<(), Error> {
        self.ensure_storage_loaded();
        match view {
            "smart-tomcat-pro-services" => match event {
                ViewEvent::Button(ref id) if id == "refresh" => {
                    let root = self
                        .ensure_scanned(Some(ctx), true)
                        .unwrap_or_else(|| self.current_project_root());
                    self.sync_ui_surfaces(Some(&root));
                    Ok(())
                }
                ViewEvent::Button(ref id) if id == "open-panel" => {
                    self.open_webview_tab("config", json!({}), Some(ctx));
                    Ok(())
                }
                ViewEvent::Button(ref id) if id == "new-config" => {
                    let root = self
                        .ensure_scanned(Some(ctx), true)
                        .unwrap_or_else(|| self.current_project_root());
                    let cfg = self.create_default_config_for_root(&root, None);
                    self.sync_ui_surfaces(Some(&root));
                    self.open_webview_tab("config", json!({ "configId": cfg.id }), Some(ctx));
                    Ok(())
                }
                ViewEvent::Activate(key) => {
                    if let Some(cfg_id) = key.strip_prefix("config:") {
                        self.open_webview_tab("config", json!({ "configId": cfg_id }), Some(ctx));
                    } else if let Some(rest) = key.strip_prefix("deploy:") {
                        if let Some((cfg_id, _)) = rest.split_once(':') {
                            self.open_webview_tab("config", json!({ "configId": cfg_id }), Some(ctx));
                        }
                    } else if let Some(srv_id) = key.strip_prefix("server:") {
                        self.open_webview_tab("servers", json!({ "serverId": srv_id }), Some(ctx));
                    } else if let Some(art_id) = key.strip_prefix("webapp:") {
                        let root = self
                            .ensure_scanned(Some(ctx), false)
                            .unwrap_or_else(|| self.current_project_root());
                        let source = self
                            .scans
                            .get(&root)
                            .and_then(|s| s.artifacts.iter().find(|a| a.id == art_id))
                            .map(|a| a.source_path.clone());
                        let cfg = self.create_default_config_for_root(&root, source.as_deref());
                        self.sync_ui_surfaces(Some(&root));
                        self.open_webview_tab("config", json!({ "configId": cfg.id }), Some(ctx));
                    }
                    Ok(())
                }
                _ => Ok(()),
            },
            v if v == VIEW_PANEL_ID
                || v == VIEW_RUN_CONFIG_ID
                || v == VIEW_SERVER_MANAGER_ID
                || v == VIEW_HTTPS_WIZARD_ID =>
            {
                if let ViewEvent::Message(raw) = event
                    && let Ok(msg) = serde_json::from_str::<Value>(&raw)
                {
                    match msg.get("op").and_then(Value::as_str) {
                        Some("ready") => {
                            let proj = self.resolve_project(Some(ctx));
                            let root = self
                                .ensure_scanned(Some(ctx), false)
                                .unwrap_or_else(|| self.current_project_root());
                            self.ensure_jdks_loaded(proj.as_ref(), false);
                            let pending = if v == VIEW_PANEL_ID {
                                self.pending_panel_action.take()
                            } else {
                                None
                            };
                            let snapshot = self.build_snapshot_json(&root);
                            let init = json!({
                                "op": "init",
                                "view": v,
                                "locale": effective_locale(),
                                "pending": pending,
                                "snapshot": snapshot,
                            });
                            let _ = host::post_view_message(v, &init.to_string());
                        }
                        Some("rpc") => {
                            let id = msg.get("id").cloned().unwrap_or(json!(0));
                            let method = msg.get("method").and_then(Value::as_str).unwrap_or("");
                            let params = msg.get("params").cloned().unwrap_or(json!({}));
                            self.handle_webview_rpc(v, id, method, &params, ctx);
                        }
                        _ => {}
                    }
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }
}

impl Details for SmartTomcatProPlugin {
    fn detail(&mut self, view: &str, key: &str, ctx: &Invocation) -> Result<Vec<Tab>, Error> {
        self.ensure_storage_loaded();
        if view != "smart-tomcat-pro-services" {
            return Ok(Vec::new());
        }
        let root = self
            .ensure_scanned(Some(ctx), false)
            .unwrap_or_else(|| self.current_project_root());
        let cfgs = self.configs_for_root(&root);
        let detected = self
            .scans
            .get(&root)
            .map(|s| s.artifacts.as_slice())
            .unwrap_or(&[]);
        let plugin_dir = host::fs::plugin_dir().unwrap_or_default();
        Ok(render_service_details(
            key,
            &cfgs,
            &self.servers,
            &self.sessions,
            detected,
            &self.previews,
            &self.logs_cache,
            &plugin_dir,
            is_zh(),
        ))
    }
}

impl LanguageFeatures for SmartTomcatProPlugin {
    fn gutter_actions(&mut self, doc: &LangDoc) -> Vec<GutterAction> {
        let active = self.active_gutter_session_for_path(&doc.path);
        compute_gutter_actions_with_state(doc, is_zh(), active.as_ref())
    }
}

impl RunAnything for SmartTomcatProPlugin {
    fn suggest(&mut self, project: &str, prefix: &str, text: &str) -> Vec<RunAnythingItem> {
        self.ensure_storage_loaded();
        let trimmed = text.trim();
        let query = trimmed
            .strip_prefix(prefix)
            .unwrap_or(trimmed)
            .trim()
            .to_ascii_lowercase();
        let mut items = Vec::new();
        for cfg in self.configs_for_root(project) {
            let port = if cfg.ssl_enabled { cfg.ssl_port } else { cfg.http_port };
            let detail = format!(":{port}{}", cfg.primary_context_path());
            let run_line = format!("{prefix} run {}", cfg.name);
            if query.is_empty() || run_line.to_ascii_lowercase().contains(&query) {
                items.push(RunAnythingItem {
                    label: format!("run {}", cfg.name),
                    detail: Some(format!("Run SmartTomcat Pro {detail}")),
                    line: Some(run_line),
                });
            }
            let dbg_line = format!("{prefix} debug {}", cfg.name);
            if query.is_empty() || dbg_line.to_ascii_lowercase().contains(&query) {
                items.push(RunAnythingItem {
                    label: format!("debug {}", cfg.name),
                    detail: Some(format!("Debug SmartTomcat Pro {detail}")),
                    line: Some(dbg_line),
                });
            }
            if self.sessions.iter().any(|s| s.config_id == cfg.id) {
                let stop_line = format!("{prefix} stop {}", cfg.name);
                if query.is_empty() || stop_line.to_ascii_lowercase().contains(&query) {
                    items.push(RunAnythingItem {
                        label: format!("stop {}", cfg.name),
                        detail: Some(format!("Stop active Tomcat Pro {detail}")),
                        line: Some(stop_line),
                    });
                }
            }
        }
        for (cmd, desc) in [
            ("open", "Open SmartTomcat Pro Panel"),
            ("servers", "Manage Tomcat Servers & Downloads"),
            ("https", "Trusted Localhost HTTPS Setup"),
            ("detect", "Auto-Detect Tomcat Servers"),
            ("new", "New SmartTomcat Pro Configuration"),
        ] {
            let line = format!("{prefix} {cmd}");
            if query.is_empty() || line.to_ascii_lowercase().contains(&query) {
                items.push(RunAnythingItem {
                    label: cmd.to_owned(),
                    detail: Some(desc.to_owned()),
                    line: Some(line),
                });
            }
        }
        items
    }

    fn run(&mut self, project: &str, prefix: &str, line: &str) -> bool {
        self.ensure_storage_loaded();
        let trimmed = line.trim();
        let rest = trimmed.strip_prefix(prefix).unwrap_or(trimmed).trim();
        let (verb, target_name) = if let Some((v, n)) = rest.split_once(char::is_whitespace) {
            (v.trim().to_ascii_lowercase(), n.trim())
        } else {
            (rest.to_ascii_lowercase(), "")
        };
        match verb.as_str() {
            "" | "open" => {
                self.open_webview_tab("config", json!({}), None);
                true
            }
            "servers" => {
                if host::reveal_view(VIEW_SERVER_MANAGER_ID).is_err() {
                    self.open_webview_tab("servers", json!({}), None);
                }
                true
            }
            "https" => {
                if host::reveal_view(VIEW_HTTPS_WIZARD_ID).is_err() {
                    self.open_webview_tab("config", json!({ "openHttpsWizard": true }), None);
                }
                true
            }
            "detect" => {
                let proj = host::invoking_project().or_else(|| host::project_of(project));
                if let Ok(found) = detect_servers(proj.as_ref()) {
                    for p in found {
                        self.upsert_server_from_probe(p, None);
                    }
                    self.sync_ui_surfaces(Some(project));
                }
                true
            }
            "new" => {
                let cfg = self.create_default_config_for_root(project, None);
                self.sync_ui_surfaces(Some(project));
                self.open_webview_tab("config", json!({ "configId": cfg.id }), None);
                true
            }
            "run" | "debug" => {
                let is_debug = verb == "debug";
                let cfgs = self.configs_for_root(project);
                let target = cfgs
                    .iter()
                    .find(|c| {
                        c.name.eq_ignore_ascii_case(target_name)
                            || c.id == target_name
                            || (!target_name.is_empty()
                                && c.name
                                    .to_ascii_lowercase()
                                    .contains(&target_name.to_ascii_lowercase()))
                    })
                    .or_else(|| cfgs.first())
                    .cloned();
                if let Some(cfg) = target {
                    let native_id = format!("cfg-{}", sanitize_config_id(&cfg.id));
                    let _ = host::start_run(&native_id, &[], is_debug);
                    return true;
                }
                false
            }
            "stop" => {
                let cfgs = self.configs_for_root(project);
                let target = cfgs
                    .iter()
                    .find(|c| {
                        c.name.eq_ignore_ascii_case(target_name)
                            || c.id == target_name
                            || (!target_name.is_empty()
                                && c.name
                                    .to_ascii_lowercase()
                                    .contains(&target_name.to_ascii_lowercase()))
                    })
                    .or_else(|| cfgs.first())
                    .cloned();
                if let Some(cfg) = target {
                    let proj = host::invoking_project().or_else(|| host::project_of(project));
                    let _ = self.stop_config_instance(&cfg.id, proj.as_ref());
                    self.sync_ui_surfaces(Some(project));
                    return true;
                }
                false
            }
            _ => {
                self.open_webview_tab("config", json!({}), None);
                true
            }
        }
    }
}

register_plugin!(
    SmartTomcatProPlugin,
    launch_configurations,
    views,
    details,
    language_features,
    run_anything
);

#[cfg(test)]
mod tests {
    use super::*;
    use openidea_plugin::ProcessOutput;
    use openidea_plugin::mock::MockHost;

    #[test]
    fn mock_host_pro_multi_deployment_managed_users_and_multiple_instances() {
        let mock = MockHost::install().with_capabilities(&[
            "project.read",
            "storage",
            "events",
            "process:java",
            "build.read",
        ]);
        mock.set_project_root(Some("/tmp/pro-shop"));
        mock.add_file(
            "/tmp/pro-shop/pom.xml",
            "<project><groupId>com.example</groupId><artifactId>pro-shop</artifactId><packaging>war</packaging></project>",
        );
        mock.add_file(
            "/tmp/pro-shop/src/main/webapp/WEB-INF/web.xml",
            "<web-app version=\"6.0\"></web-app>",
        );

        let detected_json = r#"[{
            "name": "Tomcat 10.1.52",
            "tomcatHome": "/opt/tomcat10",
            "serverInfo": "Apache Tomcat/10.1.52",
            "version": "10.1.52",
            "majorVersion": 10,
            "isTomee": false,
            "managedInstall": false,
            "defaultHttpPort": 8080,
            "defaultAdminPort": 8005,
            "importedUsers": [{"username": "admin", "password": "secret", "roles": "manager-gui"}]
        }]"#;
        mock.on_process("java", move |args, _| {
            let stdout = if args.iter().any(|a| a == "detect-jdks") {
                "[]".to_owned()
            } else {
                detected_json.to_owned()
            };
            Ok(ProcessOutput {
                status: Some(0),
                stdout,
                stderr: String::new(),
            })
        });

        let mut plugin = SmartTomcatProPlugin::default();
        let ctx = mock.context("ruyimg.smart-tomcat-pro");
        plugin.activate(&ctx).unwrap();
        plugin.cmd_detect_servers(&mock.invocation()).unwrap();
        assert_eq!(plugin.servers.len(), 1);
        assert_eq!(plugin.servers[0].imported_users.len(), 1);

        // Save managed Tomcat users
        let srv_id = plugin.servers[0].id.clone();
        plugin
            .handle(
                "smart-tomcat-pro",
                ViewEvent::Message(
                    json!({
                        "op": "rpc",
                        "id": 1,
                        "method": "saveServerUsers",
                        "params": {
                            "serverId": srv_id,
                            "managedUsers": [{"username": "tomcat", "password": "pw", "roles": "manager-gui,manager-jmx"}]
                        }
                    })
                    .to_string(),
                ),
                &mock.invocation(),
            )
            .unwrap();
        assert_eq!(plugin.servers[0].managed_users.len(), 1);

        let root = plugin.ensure_scanned(Some(&mock.invocation()), true).unwrap();
        let mut cfg = plugin.create_default_config_for_root(&root, None);
        cfg.allow_multiple_instances = true;
        cfg.deployments.push(DeploymentSpec {
            id: "dep-2".into(),
            active: true,
            kind: DeploymentKind::War,
            name: "admin.war".into(),
            source_path: "admin/target/admin.war".into(),
            context_path: "/admin".into(),
            module_path: "admin".into(),
            module_key: String::new(),
            artifact_id: String::new(),
            context_xml_path: String::new(),
        });
        plugin.configs[0] = cfg.clone();

        let launch_configs = plugin.launch_configurations(&root);
        mock.set_run_configurations(launch_configs.into_iter().map(|c| c.config).collect());

        // Launch twice with allow_multiple_instances = true
        let op1 = plugin.launch_config(&cfg.id, false, &mock.invocation()).unwrap();
        let op2 = plugin.launch_config(&cfg.id, false, &mock.invocation()).unwrap();
        assert_ne!(op1, op2);
        assert_eq!(plugin.sessions.len(), 2);
        assert_eq!(plugin.sessions[0].instance_index, 1);
        assert_eq!(plugin.sessions[1].instance_index, 2);

        // Services view & details include deployments & tomcat-users tabs
        let view = plugin
            .render("smart-tomcat-pro-services", None, &mock.invocation())
            .unwrap();
        assert!(view.status.is_some());
        let tabs = plugin
            .detail(
                "smart-tomcat-pro-services",
                &format!("config:{}", cfg.id),
                &mock.invocation(),
            )
            .unwrap();
        assert_eq!(tabs.len(), 6);
    }

    #[test]
    fn mock_host_download_tomcat_and_import_idea_pro() {
        let mock = MockHost::install().with_capabilities(&[
            "project.read",
            "storage",
            "events",
            "process:java",
        ]);
        mock.set_project_root(Some("/tmp/idea-pro"));
        mock.add_file(
            "/tmp/idea-pro/.idea/runConfigurations/TomcatPro.xml",
            r#"<component name="ProjectRunConfigurationManager">
                <configuration name="Pro App" type="com.github.yuezk.tomcat" factoryName="Smart Tomcat Pro">
                    <option name="httpPort" value="8088" />
                    <option name="httpsPort" value="8445" />
                    <option name="preserveSessions" value="true" />
                    <Deployment type="directory" name="web" path="$PROJECT_DIR$/src/main/webapp" contextPath="/web" />
                </configuration>
            </component>"#,
        );

        mock.on_process("java", move |args, _| {
            let stdout = if args.iter().any(|a| a == "download-tomcat") {
                r#"{
                    "installedPath": "/tmp/tomcats/apache-tomcat-10.1.34",
                    "alreadyInstalled": false,
                    "sourceUrl": "https://dlcdn.apache.org/tomcat/tomcat-10/v10.1.34/bin/apache-tomcat-10.1.34.zip",
                    "server": {
                        "name": "Tomcat 10.1.34",
                        "tomcatHome": "/tmp/tomcats/apache-tomcat-10.1.34",
                        "serverInfo": "Apache Tomcat/10.1.34",
                        "version": "10.1.34",
                        "majorVersion": 10,
                        "isTomee": false,
                        "managedInstall": true,
                        "defaultHttpPort": 8080,
                        "defaultAdminPort": 8005,
                        "importedUsers": []
                    }
                }"#
                .to_owned()
            } else {
                "[]".to_owned()
            };
            Ok(ProcessOutput {
                status: Some(0),
                stdout,
                stderr: String::new(),
            })
        });

        let mut plugin = SmartTomcatProPlugin::default();
        let ctx = mock.context("ruyimg.smart-tomcat-pro");
        plugin.activate(&ctx).unwrap();

        plugin
            .handle(
                "smart-tomcat-pro",
                ViewEvent::Message(
                    json!({
                        "op": "rpc",
                        "id": 1,
                        "method": "downloadTomcat",
                        "params": { "version": "10.1.34" }
                    })
                    .to_string(),
                ),
                &mock.invocation(),
            )
            .unwrap();
        assert_eq!(plugin.servers.len(), 1);
        assert!(plugin.servers[0].managed_install);

        plugin
            .handle(
                "smart-tomcat-pro",
                ViewEvent::Message(
                    json!({
                        "op": "rpc",
                        "id": 2,
                        "method": "importIdeaConfigs",
                        "params": {}
                    })
                    .to_string(),
                ),
                &mock.invocation(),
            )
            .unwrap();
        assert_eq!(plugin.configs.len(), 1);
        assert_eq!(plugin.configs[0].http_port, 8088);
        assert!(plugin.configs[0].ssl_enabled);
        assert_eq!(plugin.configs[0].ssl_port, 8445);
        assert!(plugin.configs[0].preserve_sessions);
    }

    #[test]
    fn mock_host_prepare_run_config_and_multi_view_rpc() {
        let mock = MockHost::install().with_capabilities(&[
            "project.read",
            "storage",
            "events",
            "process:java",
        ]);
        mock.set_project_root(Some("/tmp/native-app"));
        mock.add_file(
            "/tmp/native-app/pom.xml",
            "<project><groupId>com.example</groupId><artifactId>native-app</artifactId><packaging>war</packaging></project>",
        );
        mock.add_file(
            "/tmp/native-app/src/main/webapp/WEB-INF/web.xml",
            "<web-app version=\"6.0\"></web-app>",
        );
        mock.on_process("java", move |args, _| {
            let stdout = if args.iter().any(|a| a == "detect") {
                r#"[{
                    "name": "Tomcat 10.1.52",
                    "tomcatHome": "/opt/tomcat10",
                    "serverInfo": "Apache Tomcat/10.1.52",
                    "version": "10.1.52",
                    "majorVersion": 10,
                    "isTomee": false,
                    "managedInstall": false,
                    "defaultHttpPort": 8080,
                    "defaultAdminPort": 8005,
                    "importedUsers": []
                }]"#
                .to_owned()
            } else {
                "[]".to_owned()
            };
            Ok(ProcessOutput {
                status: Some(0),
                stdout,
                stderr: String::new(),
            })
        });

        let mut plugin = SmartTomcatProPlugin::default();
        let ctx = mock.context("ruyimg.smart-tomcat-pro");
        plugin.activate(&ctx).unwrap();
        plugin.cmd_detect_servers(&mock.invocation()).unwrap();

        let root = plugin.ensure_scanned(Some(&mock.invocation()), true).unwrap();
        let mut cfg = plugin.create_default_config_for_root(&root, None);
        cfg.http_port = 8091;
        cfg.admin_port = 8015;
        cfg.allow_multiple_instances = true;
        cfg.env_vars.insert("APP_ENV".into(), "dev".into());
        cfg.env_vars.insert("LD_PRELOAD".into(), "/tmp/evil.so".into());
        plugin.configs[0] = cfg.clone();

        // 1. launch_configurations() must be side-effect-free (do not write spec-*.json on enumerate).
        let launch_configs = plugin.launch_configurations(&root);
        let cfg_entry = launch_configs
            .iter()
            .find(|c| c.config.id == format!("cfg-{}", sanitize_config_id(&cfg.id)))
            .expect("detected cfg entry");
        let spec_arg_pos = cfg_entry
            .config
            .args
            .iter()
            .position(|a| a == "--spec")
            .expect("--spec flag");
        let expected_spec_path = &cfg_entry.config.args[spec_arg_pos + 1];
        assert!(host::fs::stat(expected_spec_path).is_err());

        // 2. Native run config view renders and accepts RPC messages.
        assert!(plugin.render(VIEW_RUN_CONFIG_ID, None, &mock.invocation()).is_ok());
        plugin
            .handle(
                VIEW_RUN_CONFIG_ID,
                ViewEvent::Message(
                    json!({
                        "op": "rpc",
                        "id": 10,
                        "method": "getSnapshot",
                        "params": {}
                    })
                    .to_string(),
                ),
                &mock.invocation(),
            )
            .unwrap();

        // 3. prepare-run-config returns valid patch with boot args, safe env, debugAdapter, and stopCommand, and materializes spec json.
        let snapshot_arg = json!({
            "id": format!("plugin:ruyimg.smart-tomcat-pro:cfg-{}", sanitize_config_id(&cfg.id)),
            "name": cfg.name,
            "kind": "plugin:ruyimg.smart-tomcat-pro:smart-tomcat-pro-config",
            "typeId": "smart-tomcat-pro-config",
            "command": "java",
            "args": [],
            "cwd": null,
            "env": {},
            "params": {
                "configJson": serde_json::to_string(&cfg).unwrap(),
                "configId": cfg.id,
            },
            "debugAdapter": "java-debug",
            "isTest": false,
            "allowParallel": true,
            "emulateTerminal": false,
            "stopCommand": null,
            "detected": false,
            "template": false,
            "projectRoot": root,
        })
        .to_string();

        let reply = plugin
            .run_command("prepare-run-config", &mock.invocation(), Some(&snapshot_arg))
            .unwrap()
            .expect("prepareCommand JSON patch");
        let patch: Value = serde_json::from_str(&reply).unwrap();
        assert_eq!(patch["command"], "java");
        assert_eq!(patch["debugAdapter"], "java-debug");
        assert_eq!(patch["allowParallel"], true);
        assert_eq!(patch["env"]["APP_ENV"], "dev");
        assert!(patch["env"].get("LD_PRELOAD").is_none());
        let stop = patch["stopCommand"].as_str().expect("stopCommand present");
        assert!(stop.contains("--action stop --admin-port 8015 --wait-port 8091"));
        assert!(host::fs::stat(expected_spec_path).is_ok());

        // 4. Invalid config (e.g. duplicate context path) returns an error from prepare-run-config.
        let mut bad_cfg = cfg.clone();
        bad_cfg.http_port = 0;
        let bad_arg = json!({
            "id": "user:bad",
            "name": "Bad",
            "kind": "plugin:ruyimg.smart-tomcat-pro:smart-tomcat-pro-config",
            "params": { "configJson": serde_json::to_string(&bad_cfg).unwrap() },
            "projectRoot": root,
        })
        .to_string();
        assert!(plugin
            .run_command("prepare-run-config", &mock.invocation(), Some(&bad_arg))
            .is_err());
    }

    #[test]
    fn mock_host_pro_api21_debug_child_log_files_run_anything_and_project_closed() {
        let mock = MockHost::install().with_capabilities(&[
            "project.read",
            "storage",
            "events",
            "process:java",
            "build.read",
        ]);
        mock.set_project_root(Some("/tmp/pro-api21"));
        mock.add_file(
            "/tmp/pro-api21/pom.xml",
            "<project><groupId>com.example</groupId><artifactId>pro-api21</artifactId><packaging>war</packaging></project>",
        );
        mock.add_file(
            "/tmp/pro-api21/src/main/webapp/WEB-INF/web.xml",
            "<web-app/>",
        );
        mock.on_process("java", |args, _| {
            if args.iter().any(|a| a == "-version") {
                Ok(ProcessOutput {
                    status: Some(0),
                    stdout: String::new(),
                    stderr: "openjdk version \"21.0.5\"\n".to_owned(),
                })
            } else {
                Ok(ProcessOutput {
                    status: Some(0),
                    stdout: "[]".to_owned(),
                    stderr: String::new(),
                })
            }
        });

        let mut plugin = SmartTomcatProPlugin::default();
        let ctx = mock.context("ruyimg.smart-tomcat-pro");
        plugin.activate(&ctx).unwrap();
        plugin.servers.push(TomcatServer {
            id: "srv-pro-10".into(),
            name: "Tomcat Pro 10".into(),
            tomcat_home: "/opt/tomcat10".into(),
            version: "10.1.57".into(),
            major_version: 10,
            is_tomee: false,
            managed_install: false,
            default_http_port: 8080,
            default_admin_port: 8005,
            is_default: true,
            imported_users: Vec::new(),
            managed_users: Vec::new(),
        });

        let root = plugin.ensure_scanned(Some(&mock.invocation()), true).unwrap();
        let mut cfg = plugin.create_default_config_for_root(&root, None);
        cfg.jre_home = "/synthetic/jdk-21".into();
        cfg.catalina_base = format!("{root}/.smart-tomcat-pro-base");
        plugin.configs[0] = cfg.clone();

        // 1. Debug mode with custom JDK & project-local catalinaBase emits javaDebug + debugChild + logFiles
        let dbg_snap = json!({
            "id": format!("plugin:ruyimg.smart-tomcat-pro:cfg-{}", sanitize_config_id(&cfg.id)),
            "name": cfg.name,
            "kind": "plugin:ruyimg.smart-tomcat-pro:smart-tomcat-pro-config",
            "mode": "debug",
            "params": {
                "configJson": serde_json::to_string(&cfg).unwrap(),
                "configId": cfg.id,
            },
            "projectRoot": root,
        });
        let reply = plugin
            .run_command("prepare-run-config", &mock.invocation(), Some(&dbg_snap.to_string()))
            .unwrap()
            .unwrap();
        let patch: Value = serde_json::from_str(&reply).unwrap();
        let java_debug = patch.get("javaDebug").expect("javaDebug present");
        assert_eq!(java_debug.get("host").and_then(Value::as_str), Some("127.0.0.1"));
        assert!(java_debug.get("port").is_none());
        let log_files = patch.get("logFiles").and_then(Value::as_array).expect("logFiles present");
        assert!(!log_files.is_empty());

        let args: Vec<&str> = patch
            .get("args")
            .and_then(Value::as_array)
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        let spec_idx = args.iter().position(|a| *a == "--spec").unwrap();
        let spec_json: Value =
            serde_json::from_str(&host::fs::read_file(args[spec_idx + 1]).unwrap()).unwrap();
        assert_eq!(spec_json.get("debugChild").and_then(Value::as_bool), Some(true));

        // 2. run-started + admin_port==0 stopConfig cleanup + runConsole.toolbar JSON resolution
        plugin.handle_events(
            &[Event::Other {
                kind: "run-started".to_owned(),
                data: json!({
                    "id": "pro-run-7",
                    "config": format!("cfg-{}", sanitize_config_id(&cfg.id)),
                    "debug": true
                })
                .to_string(),
            }],
            &mock.invocation(),
        );
        assert_eq!(plugin.sessions.len(), 1);
        assert_eq!(plugin.sessions[0].operation_id, "pro-run-7");
        let resolved = plugin
            .resolve_target_config_id(
                Some(&json!({ "id": "pro-run-7", "configId": cfg.id }).to_string()),
                &mock.invocation(),
                false,
            )
            .unwrap();
        assert_eq!(resolved, cfg.id);

        // 3. RunAnything + ProjectClosed
        let suggestions = plugin.suggest(&root, "tomcat-pro", "tomcat-pro run");
        assert!(suggestions.iter().any(|item| item.line.as_deref() == Some(&format!("tomcat-pro run {}", cfg.name))));

        plugin.handle_events(
            &[Event::ProjectClosed(root.clone())],
            &mock.invocation(),
        );
        assert!(!plugin.scans.contains_key(&root));
        assert!(plugin.sessions.is_empty());
    }

    #[test]
    fn api_0158_console_links_and_view_badge_work() {
        let mock = MockHost::install().with_capabilities(&[
            "project.read",
            "storage",
            "events",
            "process:java",
        ]);
        mock.on_own_command("open-browser", |_| Ok(None));
        let mut plugin = SmartTomcatProPlugin::default();
        plugin.activate(&mock.context("ruyimg.smart-tomcat-pro")).unwrap();
        assert!(!mock.console_links().is_empty());

        let opened = plugin
            .run_command(
                "open-browser",
                &mock.invocation(),
                Some(r#"{"text":"https://localhost:8443/app","line":"https://localhost:8443/app"}"#),
            )
            .unwrap();
        assert_eq!(opened.as_deref(), Some("https://localhost:8443/app"));
    }

    #[test]
    fn api_123_build_synced_redefined_and_preflight_validation() {
        let mock = MockHost::install().with_capabilities(&[
            "project.read",
            "storage",
            "events",
            "process:java",
        ]);
        let mut plugin = SmartTomcatProPlugin::default();
        plugin.activate(&mock.context("ruyimg.smart-tomcat-pro")).unwrap();
        assert!(mock.subscriptions().contains(&EventKind::BuildSynced));
        assert!(mock.subscriptions().contains(&EventKind::JavaClassesRedefined));

        let mut cfg = plugin.create_default_config_for_root("/tmp/bad-pro", None);
        cfg.id = "bad-port-pro".into();
        cfg.name = "BadPortPro".into();
        cfg.http_port = 0;
        plugin.configs.push(cfg);
        let err = plugin.launch_config("bad-port-pro", false, &mock.invocation());
        assert!(matches!(err, Err(Error::Invalid(_))));

        plugin.handle_events(
            &[
                Event::Other { kind: "build-synced".into(), data: "{}".into() },
                Event::Other {
                    kind: "java-classes-redefined".into(),
                    data: r#"{"classes":["com.example.ProServlet"]}"#.into(),
                },
            ],
            &mock.invocation(),
        );
    }

    #[test]
    fn api_124_refreshes_dynamic_run_configurations_on_persist_and_build_sync() {
        let mock = MockHost::install().with_capabilities(&[
            "project.read",
            "storage",
            "events",
            "process:java",
        ]);
        mock.set_project_root(Some("/tmp/smart-tomcat-pro-demo"));
        let mut plugin = SmartTomcatProPlugin::default();
        plugin.activate(&mock.context("ruyimg.smart-tomcat-pro")).unwrap();
        assert!(mock.refreshed_run_configurations().is_empty());

        plugin.persist_servers();
        plugin.persist_configs();
        assert_eq!(mock.refreshed_run_configurations().len(), 2);

        plugin.handle_events(
            &[Event::Other { kind: "build-synced".into(), data: r#"{"ok":false}"#.into() }],
            &mock.invocation(),
        );
        assert_eq!(mock.refreshed_run_configurations().len(), 2);

        plugin.handle_events(
            &[Event::Other { kind: "build-synced".into(), data: r#"{"ok":true}"#.into() }],
            &mock.invocation(),
        );
        assert_eq!(
            mock.refreshed_run_configurations(),
            vec![None, None, Some("/tmp/smart-tomcat-pro-demo".to_owned())]
        );
    }

    #[test]
    fn api_124_gutter_live_session_pick_at_and_project_generator() {
        let manifest = include_str!("../plugin.toml");
        let gen_toml = include_str!("../generators/smart-tomcat-pro-webapp.toml");
        assert!(manifest.contains("path = \"generators/smart-tomcat-pro-webapp.toml\""));
        assert!(gen_toml.contains("id = \"smart-tomcat-pro-webapp\""));
        assert!(gen_toml.contains("icon = \"icons/tomcat_pro.svg\""));

        let mock = MockHost::install().with_capabilities(&[
            "project.read",
            "storage",
            "events",
            "process:java",
        ]);
        mock.set_project_root(Some("/tmp/stp-gutter"));
        let web_xml = "/tmp/stp-gutter/src/main/webapp/WEB-INF/web.xml";
        let web_xml_src = "<web-app version=\"6.0\">\n</web-app>\n";
        mock.add_file(web_xml, web_xml_src);
        mock.open_editor(web_xml, "xml", web_xml_src, &[(0, 0, 0, 0)]);

        let mut plugin = SmartTomcatProPlugin::default();
        plugin.activate(&mock.context("ruyimg.smart-tomcat-pro")).unwrap();

        let mut cfg1 = plugin.create_default_config_for_root("/tmp/stp-gutter", Some(web_xml));
        cfg1.id = "cfg-1".into();
        cfg1.name = "Pro 8080".into();
        cfg1.http_port = 8080;
        let mut cfg2 = cfg1.clone();
        cfg2.id = "cfg-2".into();
        cfg2.name = "Pro 9090".into();
        cfg2.http_port = 9090;
        plugin.configs = vec![cfg1.clone(), cfg2.clone()];

        plugin.sessions.push(RunningSession {
            operation_id: "op-pro-1".into(),
            config_id: "cfg-1".into(),
            config_name: "Pro 8080".into(),
            instance_index: 1,
            project_root: "/tmp/stp-gutter".into(),
            http_port: 8080,
            admin_port: 8005,
            ssl_enabled: false,
            ssl_port: 8443,
            context_path: "/".into(),
            urls: vec!["http://localhost:8080/".into()],
            debug: false,
            url: "http://localhost:8080/".into(),
        });

        let gutter = plugin.gutter_actions(&LangDoc {
            path: web_xml.into(),
            language: "xml".into(),
            version: 1,
            text: web_xml_src.into(),
        });
        assert!(gutter.iter().any(|a| a.command == "restart-config" && a.argument.as_deref() == Some("cfg-1")));
        assert!(gutter.iter().any(|a| a.command == "stop-config" && a.argument.as_deref() == Some("cfg-1")));

        mock.answer_next_prompt(None);
        let arg = gutter.iter().find(|a| a.command == "quick-run-here").unwrap().argument.clone();
        let res = plugin.run_command("quick-run-here", &mock.invocation(), arg.as_deref()).unwrap();
        assert!(res.is_none());
        assert_eq!(mock.pick_at_calls().len(), 1);
        assert_eq!(mock.pick_at_calls()[0].path, web_xml);
        assert_eq!(mock.pick_at_calls()[0].line, 0);
    }

    #[test]
    fn quick_here_and_gutter_session_respect_module_and_root_boundaries() {
        let mock = MockHost::install().with_capabilities(&[
            "project.read",
            "storage",
            "events",
            "process:java",
        ]);
        mock.set_project_root(Some("/tmp/pro-app"));
        mock.add_file(
            "/tmp/pro-app/mod-a/src/main/webapp/WEB-INF/web.xml",
            "<web-app/>",
        );
        mock.add_file(
            "/tmp/pro-app/mod-b/src/main/webapp/WEB-INF/web.xml",
            "<web-app/>",
        );
        mock.add_file("/tmp/pro-app2/src/main/webapp/WEB-INF/web.xml", "<web-app/>");

        let mut plugin = SmartTomcatProPlugin::default();
        plugin
            .activate(&mock.context("ruyimg.smart-tomcat-pro"))
            .unwrap();
        let inv = mock.invocation();
        plugin.ensure_scanned(Some(&inv), true);

        let cfg_a = plugin.create_default_config_for_root(
            "/tmp/pro-app",
            Some("/tmp/pro-app/mod-a/src/main/webapp/WEB-INF/web.xml"),
        );
        plugin.configs = vec![cfg_a.clone()];
        plugin.sessions.push(RunningSession {
            operation_id: "op-pro-a".into(),
            config_id: cfg_a.id.clone(),
            config_name: cfg_a.name.clone(),
            instance_index: 1,
            project_root: "/tmp/pro-app".into(),
            http_port: cfg_a.http_port,
            admin_port: cfg_a.admin_port,
            ssl_enabled: false,
            ssl_port: cfg_a.ssl_port,
            context_path: cfg_a.primary_context_path(),
            urls: vec!["http://localhost:8080/".into()],
            debug: false,
            url: "http://localhost:8080/".into(),
        });

        // `/tmp/pro-app2/...` must NOT match a running session from `/tmp/pro-app`.
        assert!(plugin
            .active_gutter_session_for_path("/tmp/pro-app2/src/main/webapp/WEB-INF/web.xml")
            .is_none());
        // Module B must NOT inherit Module A's running gutter session.
        assert!(plugin
            .active_gutter_session_for_path("/tmp/pro-app/mod-b/src/main/webapp/WEB-INF/web.xml")
            .is_none());

        // `create-config-here` on Module B must create a new config for Module B instead of reusing Module A.
        plugin
            .run_command(
                "create-config-here",
                &inv,
                Some("/tmp/pro-app/mod-b/src/main/webapp/WEB-INF/web.xml"),
            )
            .unwrap();
        assert_eq!(plugin.configs.len(), 2);
        assert!(plugin
            .configs
            .iter()
            .any(|c| c.deployments.iter().any(|d| d.source_path.contains("mod-b"))));
    }

    #[test]
    fn api_126_call_budget_guards_probes_builds_and_scans() {
        let mock = MockHost::install().with_capabilities(&[
            "project.read",
            "storage",
            "events",
            "process:java",
        ]);
        mock.set_project_root(Some("/tmp/budget-demo"));
        mock.add_file(
            "/tmp/budget-demo/src/main/webapp/WEB-INF/web.xml",
            "<web-app/>",
        );

        let mut plugin = SmartTomcatProPlugin::default();
        plugin
            .activate(&mock.context("ruyimg.smart-tomcat-pro"))
            .unwrap();
        plugin.servers.push(TomcatServer {
            id: "srv-budget".into(),
            name: "Tomcat 10".into(),
            tomcat_home: "/opt/tomcat10".into(),
            version: "10.1.34".into(),
            major_version: 10,
            is_tomee: false,
            is_default: true,
            managed_install: false,
            default_http_port: 8080,
            default_admin_port: 8005,
            imported_users: vec![],
            managed_users: vec![],
        });
        let mut cfg = plugin.create_default_config_for_root("/tmp/budget-demo", None);
        cfg.id = "cfg-budget".into();
        cfg.server_id = "srv-budget".into();
        plugin.configs = vec![cfg.clone()];

        // Low interrupt_ms budget must yield/fail cleanly without running commands or full scans.
        mock.set_call_budget(None, 100);
        let inv = mock.invocation();
        let proj = inv.project().unwrap();
        let scan = scan_project_artifacts(&proj, true);
        assert!(scan.artifacts.is_empty());
        assert!(!plugin.host_java_is_9_or_newer(Some(&proj)));
        assert!(matches!(
            probe_server("/opt/tomcat10", Some(&proj)),
            Err(Error::Failed(msg)) if msg.contains("Insufficient call budget")
        ));
        let (_, _, spec) = plugin
            .prepare_spec_for_config(&cfg, Some(&proj), "/tmp/budget-demo", false)
            .unwrap();
        assert!(matches!(
            build_before_launch(&spec, Some(&proj)),
            Err(Error::Failed(msg)) if msg.contains("Insufficient call budget")
        ));
        assert!(matches!(
            plugin.launch_config("cfg-budget", false, &inv),
            Err(Error::Failed(msg)) if msg.contains("Insufficient call budget")
        ));

        // Low answer_ms with high interrupt_ms must also guard cleanly.
        mock.set_call_budget(Some(50), 5000);
        assert!(matches!(
            probe_server("/opt/tomcat10", Some(&proj)),
            Err(Error::Failed(msg)) if msg.contains("Insufficient call budget")
        ));
        assert!(matches!(
            plugin.run_command(
                "prepare-run-config",
                &inv,
                Some(&json!({ "id": "cfg-budget", "projectRoot": "/tmp/budget-demo" }).to_string())
            ),
            Err(Error::Failed(msg)) if msg.contains("Insufficient call budget")
        ));

        // Sufficient budget allows scanning to succeed normally.
        mock.set_call_budget(Some(4000), 5000);
        let scan_ok = scan_project_artifacts(&proj, true);
        assert!(!scan_ok.artifacts.is_empty());
    }

    #[test]
    fn api_126_detached_task_lifecycle_fallback_and_task_cancelled() {
        let mock = MockHost::install().with_capabilities(&[
            "project.read",
            "storage",
            "events",
            "process:java",
        ]);
        mock.set_project_root(Some("/tmp/detached-demo"));
        mock.add_file(
            "/tmp/detached-demo/src/main/webapp/WEB-INF/web.xml",
            "<web-app/>",
        );

        let mut plugin = SmartTomcatProPlugin::default();
        plugin
            .activate(&mock.context("ruyimg.smart-tomcat-pro"))
            .unwrap();
        plugin.servers.push(TomcatServer {
            id: "srv-detached".into(),
            name: "Tomcat 10".into(),
            tomcat_home: "/opt/tomcat10".into(),
            version: "10.1.34".into(),
            major_version: 10,
            is_tomee: false,
            is_default: true,
            managed_install: false,
            default_http_port: 8080,
            default_admin_port: 8005,
            imported_users: vec![],
            managed_users: vec![],
        });
        let mut cfg = plugin.create_default_config_for_root("/tmp/detached-demo", None);
        cfg.id = "cfg-detached".into();
        cfg.name = "Detached Demo".into();
        cfg.server_id = "srv-detached".into();
        plugin.configs = vec![cfg];

        let inv = mock.invocation();

        // 1. launch_config keeps a detached task open until task-cancelled arrives.
        let op_id = plugin.launch_config("cfg-detached", false, &inv).unwrap();
        assert!(!op_id.is_empty());
        assert!(plugin.active_tasks.contains_key("startup:cfg-detached"));
        assert!(mock.tasks().iter().any(|t| t.detached_id.as_deref() == Some("startup:cfg-detached") && !t.ended));

        plugin.handle_events(
            &[Event::Other {
                kind: "task-cancelled".into(),
                data: "\"startup:cfg-detached\"".into(),
            }],
            &inv,
        );
        assert!(!plugin.active_tasks.contains_key("startup:cfg-detached"));
        assert!(plugin.sessions.is_empty());
        assert!(mock.tasks().iter().all(|t| t.ended));

        // 2. launch_config detached task is also dropped cleanly on ProjectClosed.
        let _ = plugin.launch_config("cfg-detached", false, &inv).unwrap();
        assert!(plugin.active_tasks.contains_key("startup:cfg-detached"));
        plugin.handle_events(&[Event::ProjectClosed("/tmp/detached-demo".into())], &inv);
        assert!(plugin.active_tasks.is_empty());
        assert!(mock.tasks().iter().all(|t| t.ended));

        // 3. When 4 detached tasks are already open, fallback to begin_task works and finishes cleanly.
        let t1 = host::begin_detached_task("ext-1", "Ext 1").unwrap();
        let t2 = host::begin_detached_task("ext-2", "Ext 2").unwrap();
        let t3 = host::begin_detached_task("ext-3", "Ext 3").unwrap();
        let t4 = host::begin_detached_task("ext-4", "Ext 4").unwrap();

        let op_id2 = plugin.launch_config("cfg-detached", false, &inv).unwrap();
        assert!(!op_id2.is_empty());
        // Fallback task is call-scoped and must already be dropped after launch_config returns.
        assert!(!plugin.active_tasks.contains_key("startup:cfg-detached"));
        assert!(mock
            .tasks()
            .iter()
            .any(|t| t.detached_id.is_none() && t.title.contains("Detached Demo") && t.ended));

        drop((t1, t2, t3, t4));
    }
}
