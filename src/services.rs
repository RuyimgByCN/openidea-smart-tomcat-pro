use crate::launcher::effective_catalina_base;
use crate::model::{
    DeploymentLaunchSpec, DetectedArtifact, LaunchSpec, PreviewResult, RunningSession,
    SmartTomcatProConfig, TomcatServer, build_all_app_urls, build_app_url, context_xml_filename,
    normalize_context_path,
};
use crate::xml_gen::{
    generate_context_xml_preview, generate_tomcat_users_xml_preview, summarize_server_xml_ports,
};
use openidea_plugin::details::{Pane, Tab};
use openidea_plugin::views::{Body, Button, TreeItem, View};
use openidea_plugin::{StatusItem, StatusMenuEntry};
use std::collections::BTreeMap;

pub fn render_services_view(
    configs: &[SmartTomcatProConfig],
    servers: &[TomcatServer],
    sessions: &[RunningSession],
    detected: &[DetectedArtifact],
    zh: bool,
) -> View {
    if configs.is_empty() && detected.is_empty() {
        return View::message(if zh {
            "当前项目尚未配置 SmartTomcat Pro。点击“打开面板”或右键 WEB-INF/web.xml 创建运行配置。"
        } else {
            "No SmartTomcat Pro configurations yet. Open the panel or right-click WEB-INF/web.xml to create one."
        })
        .button(Button::new("open-panel", if zh { "打开面板" } else { "Open Panel" }).icon("settings"))
        .button(Button::new("new-config", if zh { "新建配置" } else { "New Config" }).icon("add"))
        .button(Button::new("refresh", if zh { "刷新" } else { "Refresh" }).icon("refresh"));
    }

    let mut items = Vec::new();
    let servers_by_id: BTreeMap<&str, &TomcatServer> =
        servers.iter().map(|s| (s.id.as_str(), s)).collect();

    if !configs.is_empty() {
        items.push(
            TreeItem::new("group:configs", if zh { "运行配置" } else { "Configurations" })
                .icon("folder")
                .detail(&configs.len().to_string())
                .expandable(true),
        );
        for cfg in configs {
            let active_sessions: Vec<&RunningSession> =
                sessions.iter().filter(|s| s.config_id == cfg.id).collect();
            let server_name = servers_by_id
                .get(cfg.server_id.as_str())
                .map(|s| s.name.as_str())
                .unwrap_or(if zh { "未选择服务器" } else { "No server" });
            let port = if cfg.ssl_enabled {
                cfg.ssl_port
            } else {
                cfg.http_port
            };
            let status_badge = if active_sessions.is_empty() {
                "STOPPED".to_owned()
            } else if active_sessions.len() > 1 {
                format!("{} RUNNING", active_sessions.len())
            } else if active_sessions[0].debug {
                "DEBUG".to_owned()
            } else {
                "RUNNING".to_owned()
            };
            let dep_count = cfg.active_deployments().len();
            let icon = if active_sessions.is_empty() { "server" } else { "run" };
            let detail = format!(
                "{status_badge} · :{port} · {dep_count} app(s) · {server_name}"
            );
            let cfg_node_id = format!("config:{}", cfg.id);
            items.push(
                TreeItem::new(&cfg_node_id, &cfg.name)
                    .parent("group:configs")
                    .icon(icon)
                    .detail(&detail)
                    .expandable(!cfg.deployments.is_empty()),
            );
            for dep in &cfg.deployments {
                let ctx = normalize_context_path(&dep.context_path);
                let state = if dep.active { "" } else { " [disabled]" };
                items.push(
                    TreeItem::new(
                        &format!("deploy:{}:{}", cfg.id, dep.id),
                        &format!("{} ({ctx})", dep.name),
                    )
                    .parent(&cfg_node_id)
                    .icon(if dep.active { "globe" } else { "file" })
                    .detail(&format!("{}{} · {}", dep.kind.as_str(), state, dep.source_path)),
                );
            }
        }
    }

    if !servers.is_empty() {
        items.push(
            TreeItem::new("group:servers", if zh { "Tomcat 服务器" } else { "Tomcat Servers" })
                .icon("server")
                .detail(&servers.len().to_string())
                .expandable(true),
        );
        for srv in servers {
            let kind = if srv.is_tomee { "TomEE" } else { "Tomcat" };
            let badge = if srv.is_default {
                if zh { "默认" } else { "default" }
            } else {
                ""
            };
            let users_count = srv.imported_users.len() + srv.managed_users.len();
            let detail = if badge.is_empty() {
                format!("{kind} {} · {} users · {}", srv.version, users_count, srv.tomcat_home)
            } else {
                format!("{kind} {} · {badge} · {} users · {}", srv.version, users_count, srv.tomcat_home)
            };
            items.push(
                TreeItem::new(&format!("server:{}", srv.id), &srv.name)
                    .parent("group:servers")
                    .icon("server")
                    .detail(&detail),
            );
        }
    }

    if !detected.is_empty() {
        items.push(
            TreeItem::new("group:webapps", if zh { "探测到的部署源" } else { "Detected Deployments" })
                .icon("globe")
                .detail(&detected.len().to_string())
                .expandable(false),
        );
        for w in detected {
            items.push(
                TreeItem::new(&format!("webapp:{}", w.id), &w.name)
                    .parent("group:webapps")
                    .icon("globe")
                    .detail(&format!("[{}] {} ({})", w.kind.as_str(), w.suggested_context_path, w.source_path)),
            );
        }
    }

    let status_line = if sessions.is_empty() {
        if zh {
            format!("{} 个配置 · {} 个服务器", configs.len(), servers.len())
        } else {
            format!("{} config(s) · {} server(s)", configs.len(), servers.len())
        }
    } else if zh {
        format!("{} 个正在运行", sessions.len())
    } else {
        format!("{} running", sessions.len())
    };

    View::new(Body::Tree(items))
        .button(Button::new("new-config", if zh { "新建配置" } else { "New Config" }).icon("add"))
        .button(Button::new("open-panel", if zh { "打开面板" } else { "Open Panel" }).icon("settings"))
        .button(Button::new("refresh", if zh { "刷新" } else { "Refresh" }).icon("refresh"))
        .status(&status_line)
}

pub fn render_service_details(
    key: &str,
    configs: &[SmartTomcatProConfig],
    servers: &[TomcatServer],
    sessions: &[RunningSession],
    detected: &[DetectedArtifact],
    previews: &BTreeMap<String, PreviewResult>,
    logs_cache: &BTreeMap<String, String>,
    plugin_dir: &str,
    zh: bool,
) -> Vec<Tab> {
    let resolved_cfg_id = key
        .strip_prefix("config:")
        .or_else(|| key.strip_prefix("deploy:").and_then(|rest| rest.split(':').next()));

    if let Some(cfg_id) = resolved_cfg_id
        && let Some(cfg) = configs.iter().find(|c| c.id == cfg_id)
    {
        let server = servers.iter().find(|s| s.id == cfg.server_id);
        let active_sessions: Vec<&RunningSession> =
            sessions.iter().filter(|s| s.config_id == cfg.id).collect();
        let catalina_base = effective_catalina_base(plugin_dir, cfg, &cfg.project_root);
        let urls = build_all_app_urls(cfg);

        let overview = format!(
            "Name: {}\nStatus: {}\nURLs: {}\nServer: {}\nCATALINA_HOME: {}\nCATALINA_BASE: {}\nJDK: {}\nAllow Multiple Instances: {}\nPreserve Sessions: {}\nDeploy Tomcat webapps/: {}\nPorts: HTTP={}, Admin={}, AJP={}, HTTPS={}\nURI Encoding: {}\nVM Options: {}",
            cfg.name,
            if active_sessions.is_empty() {
                "Stopped".to_owned()
            } else {
                format!("Running ({} instance(s))", active_sessions.len())
            },
            urls.join(", "),
            server.map(|s| s.name.as_str()).unwrap_or("<not selected>"),
            server.map(|s| s.tomcat_home.as_str()).unwrap_or("<not selected>"),
            catalina_base,
            if cfg.jre_home.is_empty() { "Project / Default JDK" } else { cfg.jre_home.as_str() },
            cfg.allow_multiple_instances,
            cfg.preserve_sessions,
            cfg.deploy_tomcat_apps,
            cfg.http_port,
            if cfg.admin_port == 0 { "disabled".to_owned() } else { cfg.admin_port.to_string() },
            if cfg.ajp_enabled { cfg.ajp_port.to_string() } else { "disabled".to_owned() },
            if cfg.ssl_enabled { cfg.ssl_port.to_string() } else { "disabled".to_owned() },
            cfg.uri_encoding,
            cfg.vm_options,
        );

        let deployments_text = if cfg.deployments.is_empty() {
            "(none)".to_owned()
        } else {
            cfg.deployments
                .iter()
                .map(|d| {
                    format!(
                        "[{}] ({}) {} -> {} | {}",
                        if d.active { "ACTIVE" } else { "DISABLED" },
                        d.kind.as_str(),
                        d.name,
                        normalize_context_path(&d.context_path),
                        d.source_path
                    )
                })
                .collect::<Vec<_>>()
                .join("\n")
        };

        let preview = previews.get(&cfg.id);
        let context_xml_text = if let Some(p) = preview {
            let mut parts = Vec::new();
            for dp in &p.deployments {
                parts.push(format!(
                    "// Target: conf/Catalina/localhost/{} ({})\n{}",
                    dp.context_file_name, dp.kind, dp.context_xml
                ));
            }
            if parts.is_empty() && !p.context_xml.is_empty() {
                parts.push(format!(
                    "// Target: conf/Catalina/localhost/{}\n{}",
                    p.context_file_name, p.context_xml
                ));
            }
            parts.push(format!("// --- server.xml ports ---\n{}", summarize_server_xml_ports(cfg)));
            parts.join("\n\n")
        } else {
            let mut parts = Vec::new();
            let dummy_spec = LaunchSpec {
                config_id: cfg.id.clone(),
                config_name: cfg.name.clone(),
                project_root: cfg.project_root.clone(),
                tomcat_home: server.map(|s| s.tomcat_home.clone()).unwrap_or_default(),
                major_version: server.map(|s| s.major_version).unwrap_or(10),
                catalina_base: catalina_base.clone(),
                module_path: ".".into(),
                http_port: cfg.http_port,
                admin_port: cfg.admin_port,
                ajp_enabled: cfg.ajp_enabled,
                ajp_port: cfg.ajp_port,
                ssl_port: cfg.ssl_port,
                ssl_enabled: cfg.ssl_enabled,
                ssl_keystore_path: cfg.ssl_keystore_path.clone(),
                ssl_keystore_pass: cfg.ssl_keystore_pass.clone(),
                ssl_keystore_alias: cfg.ssl_keystore_alias.clone(),
                uri_encoding: cfg.uri_encoding.clone(),
                vm_options_list: vec![],
                extra_classpath: cfg.extra_classpath.clone(),
                reloadable: cfg.reloadable,
                allow_linking: cfg.allow_linking,
                caching_allowed: cfg.caching_allowed,
                cache_max_size: cfg.cache_max_size,
                deploy_tomcat_apps: cfg.deploy_tomcat_apps,
                preserve_sessions: cfg.preserve_sessions,
                clean_work_dir: cfg.clean_work_dir,
                include_provided: cfg.include_provided,
                preserve_custom_conf: cfg.preserve_custom_conf,
                jre_home: cfg.jre_home.clone(),
                before_launch_build: "auto".into(),
                before_launch_tasks: vec![],
                deployments: vec![],
                managed_users: server.map(|s| s.managed_users.clone()).unwrap_or_default(),
                dependencies: vec![],
                sibling_modules: vec![],
                env_vars: cfg.env_vars.clone(),
                pass_parent_envs: cfg.pass_parent_envs,
                apply_env_in_child: false,
                open_browser: cfg.open_browser,
                app_url: build_app_url(cfg),
                child_env_overrides: BTreeMap::new(),
            };
            for dep in cfg.active_deployments() {
                let dspec = DeploymentLaunchSpec {
                    id: dep.id.clone(),
                    active: dep.active,
                    kind: dep.kind.as_str().to_owned(),
                    name: dep.name.clone(),
                    source_path: dep.source_path.clone(),
                    context_path: normalize_context_path(&dep.context_path),
                    module_path: dep.module_path.clone(),
                    context_xml_path: dep.context_xml_path.clone(),
                    dependencies: vec![],
                };
                parts.push(format!(
                    "// Target: conf/Catalina/localhost/{}\n{}",
                    context_xml_filename(&dep.context_path),
                    generate_context_xml_preview(&dummy_spec, &dspec, &[], &[])
                ));
            }
            parts.push(summarize_server_xml_ports(cfg));
            parts.join("\n\n")
        };

        let users_text = if let Some(srv) = server {
            generate_tomcat_users_xml_preview(&srv.imported_users, &srv.managed_users)
        } else {
            "(No Tomcat server selected)".to_owned()
        };

        let classpath_text = if let Some(p) = preview {
            let mut lines = Vec::new();
            lines.push(format!("=== /WEB-INF/classes ({}) ===", p.classes_dirs.len()));
            for d in &p.classes_dirs {
                lines.push(format!("  {d}"));
            }
            lines.push(String::new());
            lines.push(format!("=== /WEB-INF/lib ({}) ===", p.jar_files.len()));
            for j in &p.jar_files {
                lines.push(format!("  {j}"));
            }
            if !p.missing_artifacts.is_empty() {
                lines.push(String::new());
                lines.push(format!("=== Missing ({}) ===", p.missing_artifacts.len()));
                for m in &p.missing_artifacts {
                    lines.push(format!("  {m}"));
                }
            }
            lines.join("\n")
        } else if zh {
            "暂无类路径缓存。请在 SmartTomcat Pro 面板的“预览”页刷新或启动一次后查看完整类路径。".to_owned()
        } else {
            "No cached classpath yet. Open the Preview tab in SmartTomcat Pro or launch once to inspect mounted classes and JARs.".to_owned()
        };

        let logs_text = logs_cache.get(&cfg.id).cloned().unwrap_or_else(|| {
            if zh {
                "暂无日志输出。启动服务器后可在“日志”标签页查看 catalina/localhost 日志。".to_owned()
            } else {
                "No logs captured yet. Start the server or open the Logs tab in the SmartTomcat Pro panel.".to_owned()
            }
        });

        return vec![
            Tab::new("overview", if zh { "概览" } else { "Overview" }, Pane::Text(overview)),
            Tab::new("deployments", if zh { "部署列表" } else { "Deployments" }, Pane::Text(deployments_text)),
            Tab::new("context", "Context XML", Pane::Text(context_xml_text)),
            Tab::new("users", "Tomcat Users", Pane::Text(users_text)),
            Tab::new("classpath", if zh { "类路径" } else { "Classpath" }, Pane::Text(classpath_text)),
            Tab::new("logs", if zh { "日志" } else { "Logs" }, Pane::Text(logs_text)),
        ];
    }

    if let Some(srv_id) = key.strip_prefix("server:")
        && let Some(srv) = servers.iter().find(|s| s.id == srv_id)
    {
        let text = format!(
            "Name: {}\nType: {}\nVersion: {} (major {})\nCATALINA_HOME: {}\nManaged Install: {}\nDefault HTTP Port: {}\nDefault Admin Port: {}\nDefault Server: {}\nImported Users: {}\nManaged Users: {}",
            srv.name,
            if srv.is_tomee { "Apache TomEE" } else { "Apache Tomcat" },
            srv.version,
            srv.major_version,
            srv.tomcat_home,
            srv.managed_install,
            srv.default_http_port,
            srv.default_admin_port,
            srv.is_default,
            srv.imported_users.len(),
            srv.managed_users.len(),
        );
        return vec![
            Tab::new("server", if zh { "服务器详情" } else { "Server Info" }, Pane::Text(text)),
            Tab::new(
                "users",
                "Tomcat Users",
                Pane::Text(generate_tomcat_users_xml_preview(&srv.imported_users, &srv.managed_users)),
            ),
        ];
    }

    if let Some(art_id) = key.strip_prefix("webapp:")
        && let Some(w) = detected.iter().find(|d| d.id == art_id)
    {
        let text = format!(
            "Name: {}\nKind: {}\nModule Path: {}\nSource Path: {}\nSuggested Context Path: {}\nBuild Tool: {}\nPackaging: {}\nHas WEB-INF/web.xml: {}",
            w.name,
            w.kind.as_str(),
            w.module_path,
            w.source_path,
            w.suggested_context_path,
            w.build_tool,
            w.packaging,
            w.has_web_xml,
        );
        return vec![Tab::new("webapp", if zh { "部署源详情" } else { "Artifact Info" }, Pane::Text(text))];
    }

    vec![Tab::new(
        "empty",
        if zh { "详情" } else { "Details" },
        Pane::Message(if zh {
            "请选择一个 SmartTomcat Pro 配置、服务器或部署节点。"
        } else {
            "Select a SmartTomcat Pro configuration, server, or deployment node."
        }.to_owned()),
    )]
}

pub fn build_status_bar(
    configs: &[SmartTomcatProConfig],
    sessions: &[RunningSession],
    zh: bool,
) -> (StatusItem, Vec<StatusMenuEntry>) {
    let text = match sessions.len() {
        0 => "SmartTomcat Pro".to_owned(),
        1 => {
            let s = &sessions[0];
            let port = if s.ssl_enabled { s.ssl_port } else { s.http_port };
            format!("Tomcat Pro :{port}")
        }
        n => format!("Tomcat Pro ({n})"),
    };
    let tooltip = if sessions.is_empty() {
        if zh {
            format!("SmartTomcat Pro · {} 个配置", configs.len())
        } else {
            format!("SmartTomcat Pro · {} configuration(s)", configs.len())
        }
    } else {
        sessions
            .iter()
            .map(|s| format!("{} ({})", s.config_name, s.url))
            .collect::<Vec<_>>()
            .join(" | ")
    };

    let item = StatusItem {
        text,
        tooltip: Some(tooltip),
        command: Some("open".to_owned()),
    };

    let mut menu = Vec::new();
    if !sessions.is_empty() {
        menu.push(StatusMenuEntry::Header(
            if zh { "正在运行" } else { "Running" }.to_owned(),
        ));
        for s in sessions {
            menu.push(
                StatusMenuEntry::action(
                    format!("{} — {}", if zh { "打开浏览器" } else { "Open Browser" }, s.config_name),
                    "open-browser",
                )
                .with_description(&s.url)
                .with_argument(&s.config_id),
            );
            menu.push(
                StatusMenuEntry::action(
                    format!("{} — {}", if zh { "停止" } else { "Stop" }, s.config_name),
                    "stop-config",
                )
                .with_argument(&s.config_id),
            );
        }
        menu.push(StatusMenuEntry::Separator);
    }

    if !configs.is_empty() {
        menu.push(StatusMenuEntry::Header(
            if zh { "配置" } else { "Configurations" }.to_owned(),
        ));
        for cfg in configs.iter().take(12) {
            let port = if cfg.ssl_enabled { cfg.ssl_port } else { cfg.http_port };
            menu.push(
                StatusMenuEntry::action(
                    format!("{} — {}", if zh { "运行" } else { "Run" }, cfg.name),
                    "run-config",
                )
                .with_description(&format!(":{port}{}", cfg.primary_context_path()))
                .with_argument(&cfg.id),
            );
            menu.push(
                StatusMenuEntry::action(
                    format!("{} — {}", if zh { "调试" } else { "Debug" }, cfg.name),
                    "debug-config",
                )
                .with_argument(&cfg.id),
            );
        }
        menu.push(StatusMenuEntry::Separator);
    }

    menu.push(StatusMenuEntry::action(
        if zh { "打开 SmartTomcat Pro 面板" } else { "Open SmartTomcat Pro Panel" },
        "open",
    ));
    menu.push(StatusMenuEntry::action(
        if zh { "管理 Tomcat 服务器 / 下载" } else { "Tomcat Servers & Downloads" },
        "open-servers",
    ));
    menu.push(StatusMenuEntry::action(
        if zh { "受信任本地 HTTPS 向导" } else { "Trusted Localhost HTTPS Setup" },
        "https-setup",
    ));
    menu.push(StatusMenuEntry::action(
        if zh { "新建运行配置" } else { "New Configuration" },
        "new-config",
    ));
    menu.push(StatusMenuEntry::action(
        if zh { "自动探测 Tomcat" } else { "Auto-Detect Tomcat" },
        "detect-servers",
    ));

    (item, menu)
}
