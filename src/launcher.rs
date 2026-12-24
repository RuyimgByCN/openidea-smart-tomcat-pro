use crate::model::{
    BuildResult, ClasspathResult, DownloadTomcatResult, HttpsSetupResult, HttpsStatus, JdkInfo,
    LaunchSpec, ListFilesResult, LogsResult, MaterializeResult, PreviewResult, ProbeResult,
    RunningSession, SmartTomcatProConfig, TomcatReleaseEntry, TomcatServer, TomcatUser,
    parse_vm_options, sanitize_config_id, stable_hash_hex,
};
use openidea_plugin::host::{Command, ProcessOptions};
use openidea_plugin::{Error, Project, host};

pub static LAUNCHER_JAR: &[u8] = include_bytes!("../launcher/smart-tomcat-pro-launcher.jar");
const LAUNCHER_JAR_NAME: &str = "smart-tomcat-pro-launcher-0.2.0.jar";

pub const MIN_SCAN_BUDGET_MS: u32 = 250;
pub const MIN_PROBE_BUDGET_MS: u32 = 300;
pub const MIN_BUILD_BUDGET_MS: u32 = 800;

pub fn has_call_budget(min_ms: u32) -> bool {
    let budget = host::call_budget();
    if budget.interrupt_ms < min_ms {
        return false;
    }
    if let Some(answer_ms) = budget.answer_ms
        && answer_ms < min_ms
    {
        return false;
    }
    true
}

pub fn ensure_call_budget(min_ms: u32, operation: &str) -> Result<(), Error> {
    if has_call_budget(min_ms) {
        return Ok(());
    }
    let budget = host::call_budget();
    Err(Error::Failed(format!(
        "Insufficient call budget for {operation} (interrupt={}ms, answer={:?}ms, required={}ms)",
        budget.interrupt_ms, budget.answer_ms, min_ms
    )))
}

pub fn join_host_path(dir: &str, name: &str) -> String {
    let sep = if is_windows_path(dir) { '\\' } else { '/' };
    let trimmed = dir.trim_end_matches(['/', '\\']);
    format!("{trimmed}{sep}{name}")
}

pub fn is_windows_path(path: &str) -> bool {
    path.contains('\\')
        || (path.as_bytes().len() >= 2
            && path.as_bytes()[0].is_ascii_alphabetic()
            && path.as_bytes()[1] == b':')
}

pub fn default_catalina_base(plugin_dir: &str, project_root: &str, config_id: &str) -> String {
    let sep = if is_windows_path(plugin_dir) { '\\' } else { '/' };
    let trimmed = plugin_dir.trim_end_matches(['/', '\\']);
    let hash = stable_hash_hex(project_root);
    let safe_id = sanitize_config_id(config_id);
    format!("{trimmed}{sep}catalina-base{sep}{hash}-{safe_id}")
}

pub fn effective_catalina_base(
    plugin_dir: &str,
    cfg: &SmartTomcatProConfig,
    project_root: &str,
) -> String {
    let custom = cfg.catalina_base.trim();
    if custom.is_empty() {
        default_catalina_base(plugin_dir, project_root, &cfg.id)
    } else if is_absolute_path(custom) || project_root.is_empty() {
        custom.to_owned()
    } else {
        join_host_path(project_root, custom)
    }
}

pub fn default_tomcat_install_dir(plugin_dir: &str) -> String {
    let custom = host::setting_string("tomcatInstallDir").unwrap_or_default();
    if !custom.trim().is_empty() {
        return custom.trim().to_owned();
    }
    join_host_path(plugin_dir, "tomcats")
}

pub fn default_https_ca_dir(plugin_dir: &str) -> String {
    join_host_path(plugin_dir, "https-ca")
}

pub fn is_path_inside_project(path: &str, project_root: &str) -> bool {
    let norm_p = path.trim().replace('\\', "/").trim_end_matches('/').to_owned();
    let norm_r = project_root
        .trim()
        .replace('\\', "/")
        .trim_end_matches('/')
        .to_owned();
    if norm_p.is_empty() || norm_r.is_empty() {
        return false;
    }
    if norm_p == norm_r {
        return true;
    }
    norm_p
        .strip_prefix(&norm_r)
        .is_some_and(|rest| rest.starts_with('/'))
}

pub fn detect_ide_jdks(project: &Project) -> Vec<JdkInfo> {
    let mut out = Vec::new();
    if let Ok(sdks) = project.sdks(Some("jdk")) {
        for (idx, sdk) in sdks.into_iter().enumerate() {
            let home = sdk
                .home
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| sdk.path.trim());
            if home.is_empty() {
                continue;
            }
            let version = sdk.version.unwrap_or_default();
            let major = parse_java_major_version(&version).unwrap_or(0);
            let name = if sdk.name.trim().is_empty() {
                if major > 0 {
                    format!("JDK {major}")
                } else {
                    "Project JDK".to_owned()
                }
            } else {
                sdk.name.trim().to_owned()
            };
            out.push(JdkInfo {
                id: if sdk.active {
                    "ide-project-default".to_owned()
                } else {
                    format!("ide-jdk-{idx}")
                },
                name,
                home: home.to_owned(),
                version,
                major_version: major,
                vendor: if sdk.source.trim().is_empty() {
                    "OpenIDEA".to_owned()
                } else {
                    sdk.source
                },
            });
        }
    }
    out
}

pub fn parse_java_major_version(raw: &str) -> Option<u32> {
    for line in raw.lines() {
        if let Some(q1) = line.find('"')
            && let Some(q2) = line[q1 + 1..].find('"')
        {
            let ver = &line[q1 + 1..q1 + 1 + q2];
            if let Some(m) = parse_version_prefix(ver) {
                return Some(m);
            }
        }
    }
    parse_version_prefix(raw.trim())
}

fn parse_version_prefix(ver: &str) -> Option<u32> {
    let cleaned = ver.trim_start_matches(['v', 'V']);
    if let Some(rest) = cleaned.strip_prefix("1.") {
        let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        return digits.parse::<u32>().ok().filter(|&n| n > 0);
    }
    let digits: String = cleaned.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse::<u32>().ok().filter(|&n| n > 0)
}

fn is_absolute_path(path: &str) -> bool {
    path.starts_with('/') || is_windows_path(path)
}

pub fn ensure_launcher_jar() -> Result<(String, String), Error> {
    let dir = host::fs::plugin_dir()?;
    let jar_path = join_host_path(&dir, LAUNCHER_JAR_NAME);
    let needs_write = match host::fs::stat(&jar_path) {
        Ok(stat) => stat.size != LAUNCHER_JAR.len() as u64,
        Err(_) => true,
    };
    if needs_write {
        host::fs::write_bytes(&jar_path, LAUNCHER_JAR)?;
    }
    Ok((dir, jar_path))
}

pub fn launch_spec_path(plugin_dir: &str, project_root: &str, config_id: &str) -> String {
    let hash = stable_hash_hex(project_root);
    let safe_id = sanitize_config_id(config_id);
    let file_name = format!("spec-{hash}-{safe_id}.json");
    join_host_path(plugin_dir, &file_name)
}

pub fn write_launch_spec(plugin_dir: &str, spec: &LaunchSpec) -> Result<String, Error> {
    let spec_path = launch_spec_path(plugin_dir, &spec.project_root, &spec.config_id);
    let payload = serde_json::to_string_pretty(spec)
        .map_err(|e| Error::Failed(format!("Failed to serialize launch spec: {e}")))?;
    host::fs::write_file(&spec_path, &payload)?;
    Ok(spec_path)
}

fn quote_stop_arg(arg: &str) -> String {
    if !arg.is_empty()
        && arg
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_./:=@,+".contains(c))
    {
        return arg.to_owned();
    }
    format!("'{}'", arg.replace('\'', "'\\''"))
}

pub fn format_plugin_stop_command(
    launcher_jar: &str,
    admin_port: u16,
    wait_port: Option<u16>,
) -> Option<String> {
    let jar = launcher_jar.trim();
    if jar.is_empty() || admin_port == 0 {
        return None;
    }
    let mut cmd = format!(
        "java -cp {} io.openidea.smarttomcatpro.SmartTomcatProLauncher --action stop --admin-port {}",
        quote_stop_arg(jar),
        admin_port
    );
    if let Some(wp) = wait_port.filter(|&p| p > 0) {
        cmd.push_str(&format!(" --wait-port {wp}"));
    }
    Some(cmd)
}

pub fn build_java_boot_args(
    launcher_jar: &str,
    server: &TomcatServer,
    cfg: &SmartTomcatProConfig,
    catalina_base: &str,
    spec_path: &str,
    add_opens: bool,
) -> Vec<String> {
    let cp_sep = if is_windows_path(launcher_jar) || is_windows_path(&server.tomcat_home) {
        ";"
    } else {
        ":"
    };
    let bootstrap_jar = join_host_path(&join_host_path(&server.tomcat_home, "bin"), "bootstrap.jar");
    let juli_jar = join_host_path(&join_host_path(&server.tomcat_home, "bin"), "tomcat-juli.jar");
    let classpath = format!("{launcher_jar}{cp_sep}{bootstrap_jar}{cp_sep}{juli_jar}");

    let temp_dir = join_host_path(catalina_base, "temp");
    let logging_props = join_host_path(&join_host_path(catalina_base, "conf"), "logging.properties");

    let mut args = vec!["-XX:+IgnoreUnrecognizedVMOptions".to_owned()];
    if add_opens {
        args.push("--add-opens=java.base/java.lang=ALL-UNNAMED".to_owned());
        args.push("--add-opens=java.base/java.io=ALL-UNNAMED".to_owned());
        args.push("--add-opens=java.base/java.util=ALL-UNNAMED".to_owned());
        args.push("--add-opens=java.base/java.util.concurrent=ALL-UNNAMED".to_owned());
        args.push("--add-opens=java.rmi/sun.rmi.transport=ALL-UNNAMED".to_owned());
    }

    let mut vm_opts = parse_vm_options(&cfg.vm_options);
    if vm_opts.len() > 160 {
        vm_opts.truncate(160);
    }
    for opt in vm_opts {
        if !opt.is_empty() && opt.len() <= 4096 && !opt.contains('\0') {
            args.push(opt);
        }
    }

    args.push(format!("-Dcatalina.home={}", server.tomcat_home));
    args.push(format!("-Dcatalina.base={catalina_base}"));
    args.push(format!("-Djava.io.tmpdir={temp_dir}"));
    args.push(format!("-Djava.util.logging.config.file={logging_props}"));
    args.push("-Djava.util.logging.manager=org.apache.juli.ClassLoaderLogManager".to_owned());
    args.push("-cp".to_owned());
    args.push(classpath);
    args.push("io.openidea.smarttomcatpro.SmartTomcatProLauncher".to_owned());
    args.push("--action".to_owned());
    args.push("boot".to_owned());
    args.push("--spec".to_owned());
    args.push(spec_path.to_owned());
    args
}

fn run_launcher_action(
    action: &str,
    extra_args: &[(&str, &str)],
    project: Option<&Project>,
    fallback_err: &str,
) -> Result<String, Error> {
    ensure_call_budget(MIN_PROBE_BUDGET_MS, action)?;
    let (_, jar_path) = ensure_launcher_jar()?;
    let mut cmd = Command::new("java")
        .arg("-cp")
        .arg(&jar_path)
        .arg("io.openidea.smarttomcatpro.SmartTomcatProLauncher")
        .arg("--action")
        .arg(action);
    for (k, v) in extra_args {
        cmd = cmd.arg(k).arg(v);
    }
    let out = host::run_command(&cmd, project, None)?;
    if out.status != Some(0) {
        return Err(Error::Failed(non_empty_error(&out.stderr, &out.stdout, fallback_err)));
    }
    Ok(out.stdout.trim().to_owned())
}

pub fn probe_server(tomcat_home: &str, project: Option<&Project>) -> Result<ProbeResult, Error> {
    let raw = run_launcher_action(
        "probe",
        &[("--tomcat-home", tomcat_home)],
        project,
        "Failed to probe Tomcat directory",
    )?;
    serde_json::from_str::<ProbeResult>(&raw)
        .map_err(|e| Error::Failed(format!("Invalid probe JSON: {e}")))
}

pub fn detect_servers(project: Option<&Project>) -> Result<Vec<ProbeResult>, Error> {
    let (plugin_dir, _) = ensure_launcher_jar()?;
    let managed_dir = default_tomcat_install_dir(&plugin_dir);
    let raw = run_launcher_action(
        "detect",
        &[("--managed-dir", &managed_dir)],
        project,
        "Failed to detect Tomcat servers",
    )?;
    serde_json::from_str::<Vec<ProbeResult>>(&raw)
        .map_err(|e| Error::Failed(format!("Invalid detect JSON: {e}")))
}

fn run_launcher_action_captured(
    action: &str,
    extra_args: &[(&str, &str)],
    project: Option<&Project>,
    fallback_err: &str,
    max_bytes: u32,
) -> Result<String, Error> {
    let min_budget = if matches!(action, "build" | "download-tomcat") {
        MIN_BUILD_BUDGET_MS
    } else {
        MIN_PROBE_BUDGET_MS
    };
    ensure_call_budget(min_budget, action)?;
    let (_, jar_path) = ensure_launcher_jar()?;
    let mut cmd = Command::new("java")
        .arg("-cp")
        .arg(&jar_path)
        .arg("io.openidea.smarttomcatpro.SmartTomcatProLauncher")
        .arg("--action")
        .arg(action);
    for (k, v) in extra_args {
        cmd = cmd.arg(k).arg(v);
    }
    let out = host::run_captured(
        &cmd,
        project,
        None,
        Some(ProcessOptions {
            max_output_bytes: Some(max_bytes),
            buffer_bytes: None,
        }),
    )?;
    if out.status != Some(0) {
        return Err(Error::Failed(non_empty_error(&out.stderr, &out.stdout, fallback_err)));
    }
    Ok(out.stdout.trim().to_owned())
}

pub fn detect_jdks(project: Option<&Project>) -> Result<Vec<JdkInfo>, Error> {
    let mut merged = project.map(detect_ide_jdks).unwrap_or_default();
    if let Ok(raw) = run_launcher_action("detect-jdks", &[], project, "Failed to detect JDKs")
        && let Ok(list) = serde_json::from_str::<Vec<JdkInfo>>(&raw)
    {
        for item in list {
            if !merged.iter().any(|existing| existing.home == item.home) {
                merged.push(item);
            }
        }
    }
    Ok(merged)
}

pub fn read_tomcat_users(tomcat_home: &str, project: Option<&Project>) -> Result<Vec<TomcatUser>, Error> {
    let raw = run_launcher_action(
        "read-tomcat-users",
        &[("--tomcat-home", tomcat_home)],
        project,
        "Failed to read tomcat-users.xml",
    )?;
    let parsed: serde_json::Value = serde_json::from_str(&raw)
        .map_err(|e| Error::Failed(format!("Invalid tomcat-users JSON: {e}")))?;
    let users = parsed
        .get("users")
        .cloned()
        .unwrap_or_else(|| serde_json::Value::Array(Vec::new()));
    serde_json::from_value::<Vec<TomcatUser>>(users)
        .map_err(|e| Error::Failed(format!("Invalid users array: {e}")))
}

pub fn list_tomcat_versions(project: Option<&Project>) -> Result<Vec<TomcatReleaseEntry>, Error> {
    let (plugin_dir, _) = ensure_launcher_jar()?;
    let install_dir = default_tomcat_install_dir(&plugin_dir);
    let raw = run_launcher_action(
        "list-tomcat-versions",
        &[("--install-dir", &install_dir)],
        project,
        "Failed to list Apache Tomcat versions",
    )?;
    serde_json::from_str::<Vec<TomcatReleaseEntry>>(&raw)
        .map_err(|e| Error::Failed(format!("Invalid Tomcat versions JSON: {e}")))
}

pub fn download_tomcat(
    version: &str,
    install_dir: Option<&str>,
    project: Option<&Project>,
) -> Result<DownloadTomcatResult, Error> {
    let (plugin_dir, _) = ensure_launcher_jar()?;
    let eff_dir = install_dir
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| default_tomcat_install_dir(&plugin_dir));
    let raw = run_launcher_action_captured(
        "download-tomcat",
        &[("--version", version), ("--install-dir", &eff_dir)],
        project,
        "Failed to download Apache Tomcat",
        16 << 20,
    )?;
    serde_json::from_str::<DownloadTomcatResult>(&raw)
        .map_err(|e| Error::Failed(format!("Invalid download result JSON: {e}")))
}

pub fn https_status(keystore_path: &str, project: Option<&Project>) -> Result<HttpsStatus, Error> {
    let (plugin_dir, _) = ensure_launcher_jar()?;
    let ca_dir = default_https_ca_dir(&plugin_dir);
    let mut args = vec![("--ca-dir", ca_dir.as_str())];
    if !keystore_path.trim().is_empty() {
        args.push(("--keystore", keystore_path.trim()));
    }
    let raw = run_launcher_action("https-status", &args, project, "Failed to inspect HTTPS status")?;
    serde_json::from_str::<HttpsStatus>(&raw)
        .map_err(|e| Error::Failed(format!("Invalid HTTPS status JSON: {e}")))
}

pub fn https_setup(
    mode: &str,
    keystore_path: &str,
    password: &str,
    project: Option<&Project>,
) -> Result<HttpsSetupResult, Error> {
    let (plugin_dir, _) = ensure_launcher_jar()?;
    let ca_dir = default_https_ca_dir(&plugin_dir);
    let eff_ks = if keystore_path.trim().is_empty() {
        join_host_path(&ca_dir, "localhost-trusted.p12")
    } else {
        keystore_path.trim().to_owned()
    };
    let eff_pass = if password.is_empty() { "changeit" } else { password };
    let raw = run_launcher_action(
        "https-setup",
        &[
            ("--mode", mode),
            ("--ca-dir", &ca_dir),
            ("--keystore", &eff_ks),
            ("--password", eff_pass),
        ],
        project,
        "Failed to configure trusted localhost HTTPS",
    )?;
    serde_json::from_str::<HttpsSetupResult>(&raw)
        .map_err(|e| Error::Failed(format!("Invalid HTTPS setup JSON: {e}")))
}

pub fn list_files_in_dir(
    dir: &str,
    ext: Option<&str>,
    project: Option<&Project>,
) -> Result<ListFilesResult, Error> {
    let mut args = vec![("--dir", dir)];
    if let Some(e) = ext.filter(|s| !s.trim().is_empty()) {
        args.push(("--ext", e));
    }
    let raw = run_launcher_action("list-files", &args, project, "Failed to list directory")?;
    serde_json::from_str::<ListFilesResult>(&raw)
        .map_err(|e| Error::Failed(format!("Invalid list-files JSON: {e}")))
}

pub fn resolve_classpath(spec: &LaunchSpec, project: Option<&Project>) -> Result<ClasspathResult, Error> {
    let (plugin_dir, _) = ensure_launcher_jar()?;
    let spec_path = write_launch_spec(&plugin_dir, spec)?;
    let raw = run_launcher_action(
        "resolve-classpath",
        &[("--spec", &spec_path)],
        project,
        "Failed to resolve classpath",
    )?;
    serde_json::from_str::<ClasspathResult>(&raw)
        .map_err(|e| Error::Failed(format!("Invalid classpath JSON: {e}")))
}

pub fn preview_config(spec: &LaunchSpec, project: Option<&Project>) -> Result<PreviewResult, Error> {
    let (plugin_dir, _) = ensure_launcher_jar()?;
    let spec_path = write_launch_spec(&plugin_dir, spec)?;
    let raw = run_launcher_action(
        "preview",
        &[("--spec", &spec_path)],
        project,
        "Failed to generate Tomcat preview",
    )?;
    serde_json::from_str::<PreviewResult>(&raw)
        .map_err(|e| Error::Failed(format!("Invalid preview JSON: {e}")))
}

pub fn materialize_config(spec: &LaunchSpec, project: Option<&Project>) -> Result<MaterializeResult, Error> {
    let (plugin_dir, _) = ensure_launcher_jar()?;
    let spec_path = write_launch_spec(&plugin_dir, spec)?;
    let raw = run_launcher_action(
        "materialize",
        &[("--spec", &spec_path)],
        project,
        "Failed to materialize CATALINA_BASE",
    )?;
    serde_json::from_str::<MaterializeResult>(&raw)
        .map_err(|e| Error::Failed(format!("Invalid materialize JSON: {e}")))
}

pub fn build_before_launch(spec: &LaunchSpec, project: Option<&Project>) -> Result<BuildResult, Error> {
    let (plugin_dir, _) = ensure_launcher_jar()?;
    let spec_path = write_launch_spec(&plugin_dir, spec)?;
    let raw = run_launcher_action_captured(
        "build",
        &[("--spec", &spec_path)],
        project,
        "Before-launch build failed",
        32 << 20,
    )?;
    serde_json::from_str::<BuildResult>(&raw)
        .map_err(|e| Error::Failed(format!("Invalid build JSON: {e}")))
}

pub fn stop_server(
    admin_port: u16,
    wait_port: Option<u16>,
    project: Option<&Project>,
) -> Result<(), Error> {
    let admin_str = admin_port.to_string();
    let wait_str = wait_port.filter(|&p| p > 0).map(|p| p.to_string());
    let mut args = vec![("--admin-port", admin_str.as_str())];
    if let Some(ref ws) = wait_str {
        args.push(("--wait-port", ws.as_str()));
    }
    let _ = run_launcher_action("stop", &args, project, "Failed to send Tomcat SHUTDOWN")?;
    Ok(())
}

pub fn clean_cache(catalina_base: &str, project: Option<&Project>) -> Result<(), Error> {
    let _ = run_launcher_action(
        "clean",
        &[("--catalina-base", catalina_base)],
        project,
        "Failed to clean Tomcat cache",
    )?;
    Ok(())
}

pub fn read_logs(
    catalina_base: &str,
    file: Option<&str>,
    tail: u32,
    clear: bool,
    project: Option<&Project>,
) -> Result<LogsResult, Error> {
    let tail_str = tail.to_string();
    let mut args = vec![("--catalina-base", catalina_base), ("--tail", &tail_str)];
    if let Some(f) = file.filter(|s| !s.trim().is_empty()) {
        args.push(("--file", f));
    }
    if clear {
        args.push(("--clear", "true"));
    }
    let raw = run_launcher_action_captured(
        "read-logs",
        &args,
        project,
        "Failed to read Tomcat logs",
        16 << 20,
    )?;
    serde_json::from_str::<LogsResult>(&raw)
        .map_err(|e| Error::Failed(format!("Invalid logs JSON: {e}")))
}

pub fn format_running_status_summary(sessions: &[RunningSession]) -> String {
    match sessions.len() {
        0 => "SmartTomcat Pro".to_owned(),
        1 => {
            let s = &sessions[0];
            let port = if s.ssl_enabled { s.ssl_port } else { s.http_port };
            format!("Tomcat Pro :{port}")
        }
        n => format!("Tomcat Pro ({n} running)"),
    }
}

fn non_empty_error(stderr: &str, stdout: &str, fallback: &str) -> String {
    let err = stderr.trim();
    if !err.is_empty() {
        return err.to_owned();
    }
    let out = stdout.trim();
    if !out.is_empty() {
        return out.to_owned();
    }
    fallback.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_shell_free_plugin_stop_command_and_skips_when_admin_disabled() {
        assert_eq!(
            format_plugin_stop_command("/opt/plugin dir/launcher's.jar", 8005, Some(8080)),
            Some(
                "java -cp '/opt/plugin dir/launcher'\\''s.jar' io.openidea.smarttomcatpro.SmartTomcatProLauncher --action stop --admin-port 8005 --wait-port 8080".to_owned()
            )
        );
        assert_eq!(
            format_plugin_stop_command("/opt/plugin/launcher.jar", 8005, None),
            Some(
                "java -cp /opt/plugin/launcher.jar io.openidea.smarttomcatpro.SmartTomcatProLauncher --action stop --admin-port 8005".to_owned()
            )
        );
        assert_eq!(
            format_plugin_stop_command("/opt/plugin/launcher.jar", 0, Some(8080)),
            None
        );
    }
}
