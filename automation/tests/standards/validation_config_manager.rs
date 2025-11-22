#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_severity_level_from_str() {
        assert_eq!(SeverityLevel::from_str("info").unwrap(), SeverityLevel::Info);
        assert_eq!(
            SeverityLevel::from_str("warning").unwrap(),
            SeverityLevel::Warning
        );
        assert_eq!(
            SeverityLevel::from_str("error").unwrap(),
            SeverityLevel::Error
        );
        assert_eq!(
            SeverityLevel::from_str("critical").unwrap(),
            SeverityLevel::Critical
        );
        assert!(SeverityLevel::from_str("invalid").is_err());
    }

    #[test]
    fn test_severity_level_display() {
        assert_eq!(SeverityLevel::Info.to_string(), "info");
        assert_eq!(SeverityLevel::Warning.to_string(), "warning");
        assert_eq!(SeverityLevel::Error.to_string(), "error");
        assert_eq!(SeverityLevel::Critical.to_string(), "critical");
    }

    #[test]
    fn test_load_from_json() {
        let manager = StandardsConfigurationManager::new();
        let json = r#"{
            "version": "1.0.0",
            "standards": {
                "typescript": {
                    "enabled": true,
                    "rules": [
                        {
                            "id": "ts-naming",
                            "name": "Naming Convention",
                            "description": "Check naming conventions",
                            "pattern": "^[a-z]",
                            "severity": "warning",
                            "enabled": true,
                            "parameters": {}
                        }
                    ]
                }
            },
            "severity_levels": {
                "warning": "warning"
            },
            "critical_rules": []
        }"#;

        assert!(manager.load_from_json(json).is_ok());
        let config = manager.get_config().unwrap();
        assert_eq!(config.version, "1.0.0");
        assert!(config.standards.contains_key("typescript"));
    }

    #[test]
    fn test_load_from_yaml() {
        let manager = StandardsConfigurationManager::new();
        let yaml = r#"
version: 1.0.0
standards:
  typescript:
    enabled: true
    rules:
      - id: ts-naming
        name: Naming Convention
        description: Check naming conventions
        pattern: ^[a-z]
        severity: warning
        enabled: true
        parameters: {}
severity_levels:
  warning: warning
critical_rules: []
"#;

        assert!(manager.load_from_yaml(yaml).is_ok());
        let config = manager.get_config().unwrap();
        assert_eq!(config.version, "1.0.0");
        assert!(config.standards.contains_key("typescript"));
    }

    #[test]
    fn test_get_language_standards() {
        let manager = StandardsConfigurationManager::new();
        let json = r#"{
            "version": "1.0.0",
            "standards": {
                "typescript": {
                    "enabled": true,
                    "rules": [
                        {
                            "id": "ts-naming",
                            "name": "Naming Convention",
                            "description": "Check naming conventions",
                            "pattern": "^[a-z]",
                            "severity": "warning",
                            "enabled": true,
                            "parameters": {}
                        }
                    ]
                }
            },
            "severity_levels": {},
            "critical_rules": []
        }"#;

        manager.load_from_json(json).unwrap();
        let lang_standards = manager.get_language_standards("typescript").unwrap();
        assert_eq!(lang_standards.language, "typescript");
        assert_eq!(lang_standards.rules.len(), 1);
        assert_eq!(lang_standards.rules[0].id, "ts-naming");
    }

    #[test]
    fn test_get_rule() {
        let manager = StandardsConfigurationManager::new();
        let json = r#"{
            "version": "1.0.0",
            "standards": {
                "typescript": {
                    "enabled": true,
                    "rules": [
                        {
                            "id": "ts-naming",
                            "name": "Naming Convention",
                            "description": "Check naming conventions",
                            "pattern": "^[a-z]",
                            "severity": "warning",
                            "enabled": true,
                            "parameters": {}
                        }
                    ]
                }
            },
            "severity_levels": {},
            "critical_rules": []
        }"#;

        manager.load_from_json(json).unwrap();
        let rule = manager.get_rule("typescript", "ts-naming").unwrap();
        assert_eq!(rule.id, "ts-naming");
        assert_eq!(rule.name, "Naming Convention");
    }

    #[test]
    fn test_is_critical_rule() {
        let manager = StandardsConfigurationManager::new();
        let json = r#"{
            "version": "1.0.0",
            "standards": {
                "typescript": {
                    "enabled": true,
                    "rules": [
                        {
                            "id": "security-sql-injection",
                            "name": "SQL Injection",
                            "description": "Check for SQL injection",
                            "pattern": ".*",
                            "severity": "critical",
                            "enabled": true,
                            "parameters": {}
                        }
                    ]
                }
            },
            "severity_levels": {},
            "critical_rules": ["security-*"]
        }"#;

        manager.load_from_json(json).unwrap();
        assert!(manager.is_critical_rule("security-sql-injection").unwrap());
        assert!(!manager.is_critical_rule("ts-naming").unwrap());
    }

    #[test]
    fn test_validate_configuration() {
        let manager = StandardsConfigurationManager::new();
        let config = StandardsConfig {
            version: "1.0.0".to_string(),
            standards: HashMap::new(),
            severity_levels: HashMap::new(),
            critical_rules: vec![],
        };

        let result = manager.validate_configuration(&config);
        assert!(result.is_valid);
        assert!(result.errors.is_empty());
    }

    #[test]
    fn test_validate_configuration_with_errors() {
        let manager = StandardsConfigurationManager::new();
        let config = StandardsConfig {
            version: "".to_string(),
            standards: HashMap::new(),
            severity_levels: HashMap::new(),
            critical_rules: vec![],
        };

        let result = manager.validate_configuration(&config);
        assert!(!result.is_valid);
        assert!(!result.errors.is_empty());
    }
}

