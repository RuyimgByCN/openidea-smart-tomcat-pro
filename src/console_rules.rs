use openidea_plugin::ConsoleRule;

/// Linear-time JS RegExp console highlight rules for SmartTomcat Pro / Apache Tomcat output.
pub fn smart_tomcat_console_rules() -> Vec<ConsoleRule> {
    vec![
        ConsoleRule::new(r"^\[SmartTomcat Pro\]")
            .foreground("bright-cyan")
            .style("bold"),
        ConsoleRule::new(r"\bSEVERE\b|\bERROR\b")
            .foreground("bright-red")
            .style("bold"),
        ConsoleRule::new(r"\bWARNING\b|\bWARN\b")
            .foreground("yellow")
            .style("bold"),
        ConsoleRule::new(r"\bINFO\b")
            .foreground("green"),
        ConsoleRule::new(r"Server startup in \[[0-9,]+\] milliseconds|Server startup in [0-9]+ ms")
            .foreground("bright-green")
            .style("bold"),
        ConsoleRule::new(r"https?://localhost:[0-9]+[^\s]*")
            .foreground("bright-blue")
            .style("underline"),
        ConsoleRule::new(r"^\s*Caused by:\s")
            .foreground("red")
            .style("bold"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn console_rules_respect_host_limits() {
        let rules = smart_tomcat_console_rules();
        assert!(!rules.is_empty());
        assert!(rules.len() <= 100);
        for rule in &rules {
            assert!(!rule.pattern.is_empty());
            assert!(rule.pattern.len() <= 512);
            assert!(!rule.pattern.contains("(?"));
            assert!(!rule.pattern.contains("\\p"));
        }
    }
}
