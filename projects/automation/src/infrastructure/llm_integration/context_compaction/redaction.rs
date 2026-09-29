//! Privacy redaction for sensitive content

use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

/// Redaction rule for sensitive content
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RedactionRule {
    /// Name of the rule
    pub name: String,
    /// Regex pattern to match sensitive content
    pub pattern: String,
    /// Replacement text
    pub replacement: String,
}

impl RedactionRule {
    /// Create a new redaction rule
    pub fn new(
        name: impl Into<String>,
        pattern: impl Into<String>,
        replacement: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            pattern: pattern.into(),
            replacement: replacement.into(),
        }
    }
}

/// Default redaction rules
fn default_rules() -> Vec<RedactionRule> {
    vec![
        // API Keys (common patterns)
        RedactionRule::new(
            "api_key",
            "(?i)(api[ _-]?key|apikey|api[ _-]?secret|secret[ _-]?key)\\s*[:=]\\s*['\"]?([a-zA-Z0-9_-]+)['\"]?",
            "[REDACTED_API_KEY]",
        ),
        // AWS credentials
        RedactionRule::new(
            "aws_key",
            "AKIA[0-9A-Z]{16}",
            "[REDACTED_AWS_KEY]",
        ),
        // Email addresses
        RedactionRule::new(
            "email",
            "[a-zA-Z0-9._%+\\-]+@[a-zA-Z0-9.\\-]+\\.[a-zA-Z]{2,}",
            "[REDACTED_EMAIL]",
        ),
        // Phone numbers
        RedactionRule::new(
            "phone",
            "\\b(?:\\+?1[-\\.\\s]?)?\\(?([0-9]{3})\\)?[-\\.\\s]?([0-9]{3})[-\\.\\s]?([0-9]{4})\\b",
            "[REDACTED_PHONE]",
        ),
        // Social Security Numbers
        RedactionRule::new(
            "ssn",
            "\\b(?!000|666|9\\d{2})\\d{3}-(?!00)\\d{2}-(?!0{4})\\d{4}\\b",
            "[REDACTED_SSN]",
        ),
        // Credit card numbers
        RedactionRule::new(
            "credit_card",
            "\\b(?:\\d{4}[-\\s]?){3}\\d{4}\\b",
            "[REDACTED_CARD]",
        ),
        // Passwords in common patterns
        RedactionRule::new(
            "password",
            "(?i)(password|passwd|pwd)\\s*[:=]\\s*['\"]?([^'\"\\s;]+)['\"]?",
            "[REDACTED_PASSWORD]",
        ),
        // Private keys
        RedactionRule::new(
            "private_key",
            "-----BEGIN (?:RSA |DSA |EC )?PRIVATE KEY-----[\\s\\S]*?-----END (?:RSA |DSA |EC )?PRIVATE KEY-----",
            "[REDACTED_PRIVATE_KEY]",
        ),
        // OAuth tokens
        RedactionRule::new(
            "oauth_token",
            "(?i)(access_token|refresh_token|bearer)\\s*[:=]\\s*['\"]?([a-zA-Z0-9_\\-.]+)['\"]?",
            "[REDACTED_TOKEN]",
        ),
        // Database connection strings
        RedactionRule::new(
            "db_connection",
            "(mongodb|mysql|postgresql|postgres|oracle)://[^\\s]+",
            "[REDACTED_DB_CONNECTION]",
        ),
        // GitHub tokens
        RedactionRule::new(
            "github_token",
            "ghp_[a-zA-Z0-9_]{36}",
            "[REDACTED_GITHUB_TOKEN]",
        ),
        // Slack tokens
        RedactionRule::new(
            "slack_token",
            "xox[baprs]-[0-9]{10,13}-[0-9]{10,13}-[a-zA-Z0-9_\\-]{24,34}",
            "[REDACTED_SLACK_TOKEN]",
        ),
    ]
}

/// Engine for redacting sensitive content
pub struct RedactionEngine {
    rules: Vec<(String, Regex)>,
}

impl RedactionEngine {
    /// Create a new redaction engine with default rules
    pub fn new() -> Self {
        let mut rules = Vec::new();
        for rule in default_rules() {
            if let Ok(regex) = Regex::new(&rule.pattern) {
                rules.push((rule.replacement, regex));
            }
        }
        Self { rules }
    }

    /// Create a redaction engine with custom rules
    pub fn with_rules(custom_rules: Vec<RedactionRule>) -> Self {
        let mut rules = Vec::new();
        for rule in custom_rules {
            if let Ok(regex) = Regex::new(&rule.pattern) {
                rules.push((rule.replacement, regex));
            }
        }
        Self { rules }
    }

    /// Check if content contains sensitive information
    pub fn should_redact(&self, content: &str) -> bool {
        self.rules.iter().any(|(_, regex)| regex.is_match(content))
    }

    /// Redact sensitive content
    pub fn redact(&self, content: &str) -> String {
        let mut result = content.to_string();
        for (replacement, regex) in &self.rules {
            result = regex.replace_all(&result, replacement.as_str()).to_string();
        }
        result
    }

    /// Add a custom redaction rule
    pub fn add_rule(&mut self, rule: RedactionRule) -> Result<(), String> {
        match Regex::new(&rule.pattern) {
            Ok(regex) => {
                self.rules.push((rule.replacement, regex));
                Ok(())
            },
            Err(e) => Err(format!("Invalid regex pattern: {}", e)),
        }
    }
}

impl Default for RedactionEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_redact_api_key() {
        let engine = RedactionEngine::new();
        let content = "api_key = 'sk-1234567890abcdef'";
        let redacted = engine.redact(content);
        assert!(!redacted.contains("sk-1234567890abcdef"));
        assert!(redacted.contains("[REDACTED_API_KEY]"));
    }

    #[test]
    fn test_redact_email() {
        let engine = RedactionEngine::new();
        let content = "Contact me at user@example.com";
        let redacted = engine.redact(content);
        assert!(!redacted.contains("user@example.com"));
        assert!(redacted.contains("[REDACTED_EMAIL]"));
    }

    #[test]
    fn test_redact_password() {
        let engine = RedactionEngine::new();
        let content = "password = 'mysecretpassword123'";
        let redacted = engine.redact(content);
        assert!(!redacted.contains("mysecretpassword123"));
        assert!(redacted.contains("[REDACTED_PASSWORD]"));
    }

    #[test]
    fn test_should_redact() {
        let engine = RedactionEngine::new();
        assert!(engine.should_redact("api_key = 'secret'"));
        assert!(engine.should_redact("user@example.com"));
        assert!(!engine.should_redact("normal content"));
    }

    #[test]
    fn test_custom_rule() {
        let mut engine = RedactionEngine::new();
        let rule = RedactionRule::new("custom", r"secret\d+", "[REDACTED_SECRET]");
        engine.add_rule(rule).unwrap();

        let content = "This is secret123";
        let redacted = engine.redact(content);
        assert!(redacted.contains("[REDACTED_SECRET]"));
    }

    #[test]
    fn test_redact_oauth_token() {
        let engine = RedactionEngine::new();
        let content = "access_token = 'abc123def456'";
        let redacted = engine.redact(content);
        assert!(!redacted.contains("abc123def456"));
        assert!(redacted.contains("[REDACTED_TOKEN]"));
    }

    #[test]
    fn test_redact_db_connection() {
        let engine = RedactionEngine::new();
        let content = "mongodb://user:pass@localhost:27017/db";
        let redacted = engine.redact(content);
        assert!(!redacted.contains("mongodb://"));
        assert!(redacted.contains("[REDACTED_DB_CONNECTION]"));
    }

    #[test]
    fn test_multiple_redactions() {
        let engine = RedactionEngine::new();
        let content = "Email: user@example.com, Password: secret123, API Key: sk-12345";
        let redacted = engine.redact(content);
        assert!(!redacted.contains("user@example.com"));
        assert!(!redacted.contains("secret123"));
        assert!(!redacted.contains("sk-12345"));
    }
}
