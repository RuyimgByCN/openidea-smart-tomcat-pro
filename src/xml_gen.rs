use crate::model::{DeploymentLaunchSpec, LaunchSpec, SmartTomcatProConfig, TomcatUser};
use std::collections::BTreeSet;

pub fn escape_xml_attr(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c => out.push(c),
        }
    }
    out
}

/// Offline Rust preview of a deployment's Tomcat context.xml.
pub fn generate_context_xml_preview(
    spec: &LaunchSpec,
    dep: &DeploymentLaunchSpec,
    classes_dirs: &[String],
    jar_files: &[String],
) -> String {
    let doc_base = escape_xml_attr(&dep.source_path);
    let reload = if spec.reloadable { "true" } else { "false" };
    let caching = if spec.caching_allowed { "true" } else { "false" };
    let cache_max = if spec.cache_max_size > 0 {
        spec.cache_max_size
    } else {
        102400
    };
    let allow_linking_attr = if spec.allow_linking {
        r#" allowLinking="true""#
    } else {
        ""
    };

    let is_war_or_exploded = dep.kind == "war" || dep.kind == "exploded";
    let has_virtual = !classes_dirs.is_empty() || !jar_files.is_empty();

    let mut lines = Vec::new();
    if spec.major_version > 0 && spec.major_version <= 7 {
        lines.push(format!(
            r#"<Context docBase="{doc_base}" reloadable="{reload}"{allow_linking_attr}>"#
        ));
        if !spec.preserve_sessions {
            lines.push(r#"  <Manager pathname="" />"#.to_owned());
        }
        if !is_war_or_exploded || has_virtual {
            let mut virtual_cp = Vec::new();
            virtual_cp.extend(classes_dirs.iter().cloned());
            virtual_cp.extend(jar_files.iter().cloned());
            if !virtual_cp.is_empty() {
                lines.push(format!(
                    r#"  <Loader className="org.apache.catalina.loader.VirtualWebappLoader" virtualClasspath="{}" />"#,
                    escape_xml_attr(&virtual_cp.join(";"))
                ));
            }
            let extra_attr = if classes_dirs.is_empty() {
                String::new()
            } else {
                let extra_paths: Vec<String> = classes_dirs
                    .iter()
                    .map(|d| format!("/WEB-INF/classes={d}"))
                    .collect();
                format!(r#" extraResourcePaths="{}""#, escape_xml_attr(&extra_paths.join(",")))
            };
            lines.push(format!(
                r#"  <Resources className="org.apache.naming.resources.VirtualDirContext" cachingAllowed="{caching}" cacheMaxSize="{cache_max}"{extra_attr} />"#
            ));
        }
        lines.push("</Context>".to_owned());
        return lines.join("\n");
    }

    lines.push(format!(r#"<Context docBase="{doc_base}" reloadable="{reload}">"#));
    if !spec.preserve_sessions {
        lines.push(r#"  <Manager pathname="" />"#.to_owned());
    }
    if !is_war_or_exploded || has_virtual {
        lines.push(format!(
            r#"  <Resources className="org.apache.catalina.webresources.StandardRoot" cachingAllowed="{caching}" cacheMaxSize="{cache_max}"{allow_linking_attr}>"#
        ));
        for dir in classes_dirs {
            lines.push(format!(
                r#"    <PreResources className="org.apache.catalina.webresources.DirResourceSet" base="{}" webAppMount="/WEB-INF/classes" />"#,
                escape_xml_attr(dir)
            ));
        }
        for jar in jar_files {
            let name = jar
                .rsplit(['/', '\\'])
                .next()
                .filter(|s| !s.is_empty())
                .unwrap_or("lib.jar");
            lines.push(format!(
                r#"    <PostResources className="org.apache.catalina.webresources.FileResourceSet" base="{}" webAppMount="/WEB-INF/lib/{}" />"#,
                escape_xml_attr(jar),
                escape_xml_attr(name)
            ));
        }
        lines.push("  </Resources>".to_owned());
    } else if spec.allow_linking {
        lines.push(r#"  <Resources allowLinking="true" />"#.to_owned());
    }
    lines.push("</Context>".to_owned());
    lines.join("\n")
}

pub fn generate_tomcat_users_xml_preview(
    imported_users: &[TomcatUser],
    managed_users: &[TomcatUser],
) -> String {
    let mut roles = BTreeSet::new();
    for u in imported_users.iter().chain(managed_users.iter()) {
        for r in u.roles.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            roles.insert(r.to_owned());
        }
    }

    let mut lines = vec![
        r#"<?xml version="1.0" encoding="UTF-8"?>"#.to_owned(),
        "<tomcat-users>".to_owned(),
    ];
    for role in &roles {
        lines.push(format!(r#"  <role rolename="{}"/>"#, escape_xml_attr(role)));
    }
    for u in imported_users {
        if managed_users.iter().any(|m| m.username == u.username) {
            continue;
        }
        lines.push(format!(
            r#"  <user username="{}" password="******" roles="{}"/> <!-- imported -->"#,
            escape_xml_attr(&u.username),
            escape_xml_attr(&u.roles)
        ));
    }
    for u in managed_users {
        lines.push(format!(
            r#"  <user username="{}" password="{}" roles="{}"/> <!-- managed -->"#,
            escape_xml_attr(&u.username),
            escape_xml_attr(&u.password),
            escape_xml_attr(&u.roles)
        ));
    }
    lines.push("</tomcat-users>".to_owned());
    lines.join("\n")
}

pub fn summarize_server_xml_ports(cfg: &SmartTomcatProConfig) -> String {
    let admin_str = if cfg.admin_port == 0 {
        "-1 (disabled)".to_owned()
    } else {
        format!("{} (command=\"SHUTDOWN\")", cfg.admin_port)
    };
    let mut lines = vec![
        format!("Admin Shutdown Port: {admin_str}"),
        format!(
            "HTTP Connector Port: {} (URIEncoding=\"{}\")",
            cfg.http_port,
            if cfg.uri_encoding.trim().is_empty() {
                "UTF-8"
            } else {
                cfg.uri_encoding.trim()
            }
        ),
    ];
    if cfg.ajp_enabled {
        lines.push(format!("AJP/1.3 Connector Port: {} (127.0.0.1)", cfg.ajp_port));
    }
    if cfg.ssl_enabled {
        let ks = if cfg.ssl_keystore_path.trim().is_empty() {
            "auto-generated dev PKCS12 keystore"
        } else {
            cfg.ssl_keystore_path.trim()
        };
        lines.push(format!("HTTPS Connector Port: {} (keystore: {})", cfg.ssl_port, ks));
    }
    lines.push(format!(
        "Session Persistence: {}",
        if cfg.preserve_sessions {
            "Preserve across restarts"
        } else {
            "Disabled (<Manager pathname=\"\" />)"
        }
    ));
    lines.push(format!(
        "Deploy Tomcat webapps/: {}",
        if cfg.deploy_tomcat_apps { "Yes" } else { "No" }
    ));
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn sample_spec(major: u32, preserve_sessions: bool) -> (LaunchSpec, DeploymentLaunchSpec) {
        let dep = DeploymentLaunchSpec {
            id: "d1".into(),
            active: true,
            kind: "directory".into(),
            name: "demo".into(),
            source_path: "/proj/src/main/webapp".into(),
            context_path: "/demo".into(),
            module_path: ".".into(),
            context_xml_path: String::new(),
            dependencies: vec![],
        };
        let spec = LaunchSpec {
            config_id: "demo".into(),
            config_name: "Demo".into(),
            project_root: "/proj".into(),
            tomcat_home: "/opt/tomcat".into(),
            major_version: major,
            catalina_base: "/tmp/base".into(),
            module_path: ".".into(),
            http_port: 8080,
            admin_port: 8005,
            ajp_enabled: false,
            ajp_port: 8009,
            ssl_port: 8443,
            ssl_enabled: false,
            ssl_keystore_path: String::new(),
            ssl_keystore_pass: String::new(),
            ssl_keystore_alias: String::new(),
            uri_encoding: "UTF-8".into(),
            vm_options_list: vec![],
            extra_classpath: vec![],
            reloadable: true,
            allow_linking: false,
            caching_allowed: true,
            cache_max_size: 102400,
            deploy_tomcat_apps: false,
            preserve_sessions,
            clean_work_dir: false,
            include_provided: false,
            preserve_custom_conf: false,
            jre_home: String::new(),
            before_launch_build: "none".into(),
            before_launch_tasks: vec![],
            deployments: vec![dep.clone()],
            managed_users: vec![],
            dependencies: vec![],
            sibling_modules: vec![],
            env_vars: BTreeMap::new(),
            pass_parent_envs: true,
            apply_env_in_child: false,
            debug_child: false,
            open_browser: false,
            app_url: String::new(),
            child_env_overrides: BTreeMap::new(),
        };
        (spec, dep)
    }

    #[test]
    fn context_preview_respects_preserve_sessions() {
        let (spec_off, dep) = sample_spec(10, false);
        let xml_off = generate_context_xml_preview(&spec_off, &dep, &[], &[]);
        assert!(xml_off.contains(r#"<Manager pathname="" />"#));

        let (spec_on, dep_on) = sample_spec(10, true);
        let xml_on = generate_context_xml_preview(&spec_on, &dep_on, &[], &[]);
        assert!(!xml_on.contains(r#"<Manager pathname="" />"#));
    }
}
