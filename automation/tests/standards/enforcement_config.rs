#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_enforcement_policy_display() {
        assert_eq!(EnforcementPolicy::Block.to_string(), "block");
        assert_eq!(EnforcementPolicy::Warn.to_string(), "warn");
        assert_eq!(EnforcementPolicy::Report.to_string(), "report");
    }

    #[test]
    fn test_enforcement_config_default() {
        let config = EnforcementConfig::default();
        assert_eq!(config.critical_violations, EnforcementPolicy::Block);
        assert_eq!(config.error_violations, EnforcementPolicy::Block);
        assert_eq!(config.warning_violations, EnforcementPolicy::Warn);
        assert_eq!(config.info_violations, EnforcementPolicy::Report);
        assert!(!config.auto_fix_enabled);
        assert!(config.audit_logging_enabled);
        assert_eq!(config.audit_retention_days, 90);
    }

    #[test]
    fn test_enforcement_config_builder() {
        let config = EnforcementConfig::new()
            .with_critical_policy(EnforcementPolicy::Warn)
            .with_auto_fix(true)
            .add_auto_fix_standard("naming".to_string())
            .with_audit_retention(30);

        assert_eq!(config.critical_violations, EnforcementPolicy::Warn);
        assert!(config.auto_fix_enabled);
        assert_eq!(config.audit_retention_days, 30);
        assert!(config.can_auto_fix("naming"));
        assert!(!config.can_auto_fix("formatting"));
    }

    #[test]
    fn test_can_auto_fix() {
        let config = EnforcementConfig::new()
            .with_auto_fix(true)
            .add_auto_fix_standard("naming".to_string())
            .add_auto_fix_standard("formatting".to_string());

        assert!(config.can_auto_fix("naming"));
        assert!(config.can_auto_fix("formatting"));
        assert!(!config.can_auto_fix("documentation"));
    }

    #[test]
    fn test_auto_fix_disabled() {
        let config = EnforcementConfig::new()
            .add_auto_fix_standard("naming".to_string());

        assert!(!config.can_auto_fix("naming"));
    }

    #[test]
    fn test_enforcement_config_serialization() {
        let config = EnforcementConfig::default();
        let json = serde_json::to_string(&config).expect("Failed to serialize");
        let deserialized: EnforcementConfig =
            serde_json::from_str(&json).expect("Failed to deserialize");

        assert_eq!(config.critical_violations, deserialized.critical_violations);
        assert_eq!(config.auto_fix_enabled, deserialized.auto_fix_enabled);
    }
}

