use openidea_plugin::language_features::{Document, GutterAction};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActiveGutterSession {
    pub config_id: String,
    pub config_name: String,
}

fn gutter_arg(path: &str, line: u32) -> String {
    serde_json::json!({ "path": path, "line": line }).to_string()
}

fn append_live_session_actions(
    actions: &mut Vec<GutterAction>,
    line: u32,
    zh: bool,
    active: Option<&ActiveGutterSession>,
) {
    let Some(sess) = active else {
        return;
    };
    actions.push(GutterAction {
        line,
        icon: Some("refresh".to_owned()),
        tooltip: if zh {
            format!("重启 {}", sess.config_name)
        } else {
            format!("Restart {}", sess.config_name)
        },
        command: "restart-config".to_owned(),
        argument: Some(sess.config_id.clone()),
    });
    actions.push(GutterAction {
        line,
        icon: Some("stop".to_owned()),
        tooltip: if zh {
            format!("停止 {}", sess.config_name)
        } else {
            format!("Stop {}", sess.config_name)
        },
        command: "stop-config".to_owned(),
        argument: Some(sess.config_id.clone()),
    });
}

/// Provides Run & Debug SmartTomcat Pro gutter icons in WEB-INF/web.xml and Java/Kotlin servlet entrypoints.
pub fn compute_gutter_actions(doc: &Document, zh: bool) -> Vec<GutterAction> {
    compute_gutter_actions_with_state(doc, zh, None)
}

/// Provides Run, Debug, and active Restart/Stop SmartTomcat Pro gutter icons.
pub fn compute_gutter_actions_with_state(
    doc: &Document,
    zh: bool,
    active: Option<&ActiveGutterSession>,
) -> Vec<GutterAction> {
    let mut actions = Vec::new();
    let norm_path = doc.path.replace('\\', "/");
    let text = doc.text.strip_prefix('\u{feff}').unwrap_or(&doc.text);

    if norm_path.ends_with("/WEB-INF/web.xml") || norm_path == "WEB-INF/web.xml" {
        for (idx, line) in text.lines().enumerate() {
            if line.contains("<web-app") {
                let line_no = idx as u32;
                let arg = gutter_arg(&doc.path, line_no);
                actions.push(GutterAction {
                    line: line_no,
                    icon: Some("run".to_owned()),
                    tooltip: if zh {
                        "使用 SmartTomcat Pro 运行此 Web 应用".to_owned()
                    } else {
                        "Run Webapp with SmartTomcat Pro".to_owned()
                    },
                    command: "quick-run-here".to_owned(),
                    argument: Some(arg.clone()),
                });
                actions.push(GutterAction {
                    line: line_no,
                    icon: Some("debug".to_owned()),
                    tooltip: if zh {
                        "使用 SmartTomcat Pro 调试此 Web 应用".to_owned()
                    } else {
                        "Debug Webapp with SmartTomcat Pro".to_owned()
                    },
                    command: "quick-debug-here".to_owned(),
                    argument: Some(arg),
                });
                append_live_session_actions(&mut actions, line_no, zh, active);
                break;
            }
        }
        return actions;
    }

    if doc.language == "java" || doc.language == "kotlin" {
        for (idx, line) in text.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with("//") || trimmed.starts_with('*') || trimmed.starts_with("/*") {
                continue;
            }
            if trimmed.contains("@WebServlet")
                || trimmed.contains("@WebFilter")
                || trimmed.contains("@WebListener")
                || trimmed.contains("SpringBootServletInitializer")
            {
                let line_no = idx as u32;
                let arg = gutter_arg(&doc.path, line_no);
                actions.push(GutterAction {
                    line: line_no,
                    icon: Some("run".to_owned()),
                    tooltip: if zh {
                        "使用 SmartTomcat Pro 运行所在 Web 模块".to_owned()
                    } else {
                        "Run Web Module with SmartTomcat Pro".to_owned()
                    },
                    command: "quick-run-here".to_owned(),
                    argument: Some(arg.clone()),
                });
                actions.push(GutterAction {
                    line: line_no,
                    icon: Some("debug".to_owned()),
                    tooltip: if zh {
                        "使用 SmartTomcat Pro 调试所在 Web 模块".to_owned()
                    } else {
                        "Debug Web Module with SmartTomcat Pro".to_owned()
                    },
                    command: "quick-debug-here".to_owned(),
                    argument: Some(arg),
                });
                append_live_session_actions(&mut actions, line_no, zh, active);
                break;
            }
        }
    }

    actions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emits_gutter_actions_on_web_xml_and_servlet() {
        let web_xml = Document {
            path: "/proj/src/main/webapp/WEB-INF/web.xml".into(),
            language: "xml".into(),
            version: 1,
            text: "<web-app version=\"5.0\">\n</web-app>".into(),
        };
        let actions = compute_gutter_actions(&web_xml, false);
        assert_eq!(actions.len(), 2);
        assert_eq!(actions[0].command, "quick-run-here");
        assert_eq!(actions[1].command, "quick-debug-here");
    }
}
