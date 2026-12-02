use openidea_plugin::language_features::{Document, GutterAction};

/// Provides Run & Debug SmartTomcat Pro gutter icons in WEB-INF/web.xml and Java/Kotlin servlet entrypoints.
pub fn compute_gutter_actions(doc: &Document, zh: bool) -> Vec<GutterAction> {
    let mut actions = Vec::new();
    let norm_path = doc.path.replace('\\', "/");
    let text = doc.text.strip_prefix('\u{feff}').unwrap_or(&doc.text);

    if norm_path.ends_with("/WEB-INF/web.xml") || norm_path == "WEB-INF/web.xml" {
        for (idx, line) in text.lines().enumerate() {
            if line.contains("<web-app") {
                actions.push(GutterAction {
                    line: idx as u32,
                    icon: Some("run".to_owned()),
                    tooltip: if zh {
                        "使用 SmartTomcat Pro 运行此 Web 应用".to_owned()
                    } else {
                        "Run Webapp with SmartTomcat Pro".to_owned()
                    },
                    command: "quick-run-here".to_owned(),
                    argument: Some(doc.path.clone()),
                });
                actions.push(GutterAction {
                    line: idx as u32,
                    icon: Some("debug".to_owned()),
                    tooltip: if zh {
                        "使用 SmartTomcat Pro 调试此 Web 应用".to_owned()
                    } else {
                        "Debug Webapp with SmartTomcat Pro".to_owned()
                    },
                    command: "quick-debug-here".to_owned(),
                    argument: Some(doc.path.clone()),
                });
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
                actions.push(GutterAction {
                    line: idx as u32,
                    icon: Some("run".to_owned()),
                    tooltip: if zh {
                        "使用 SmartTomcat Pro 运行所在 Web 模块".to_owned()
                    } else {
                        "Run Web Module with SmartTomcat Pro".to_owned()
                    },
                    command: "quick-run-here".to_owned(),
                    argument: Some(doc.path.clone()),
                });
                actions.push(GutterAction {
                    line: idx as u32,
                    icon: Some("debug".to_owned()),
                    tooltip: if zh {
                        "使用 SmartTomcat Pro 调试所在 Web 模块".to_owned()
                    } else {
                        "Debug Web Module with SmartTomcat Pro".to_owned()
                    },
                    command: "quick-debug-here".to_owned(),
                    argument: Some(doc.path.clone()),
                });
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
