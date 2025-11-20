use serde::{Deserialize, Serialize};

/// Enforcement policy for handling violations
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EnforcementPolicy {
    /// Block generation on violations
    #[serde(rename = "block")]
    Block,
    /// Warn on violations but allow generation
    #[serde(rename = "warn")]
    Warn,
    /// Report violations but don't warn
    #[serde(rename = "report")]
    Report,
}

impl std::fmt::Display for EnforcementPolicy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EnforcementPolicy::Block => write!(f, "block"),
            EnforcementPolicy::Warn => write!(f, "warn"),
            EnforcementPolicy::Report => write!(f, "report"),
        }
    }
}

/// Configuration for standards enforcement
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnforcementConfig {
    /// Policy for critical violations
    pub critical_violations: EnforcementPolicy,
    /// Policy for error violations
    pub error_violations: EnforcementPolicy,
    /// Policy for warning violations
    pub warning_violations: EnforcementPolicy,
    /// Policy for info violations
    pub info_violations: EnforcementPolicy,
    /// Enable automatic fixing of violations
    pub auto_fix_enabled: bool,
    /// Standards that can be auto-fixed
    pub auto_fix_standards: Vec<String>,
    /// Enable audit logging
    pub audit_logging_enabled: bool,
    /// Audit log retention days
    pub audit_retention_days: u32,
    /// Include code snippets in audit logs
    pub include_code_snippets: bool,
    /// Maximum violations to report in single message
    pub max_violations_per_message: usize,
}

impl Default for EnforcementConfig {
    fn default() -> Self {
        Self {
            critical_violations: EnforcementPolicy::Block,
            error_violations: EnforcementPolicy::Block,
            warning_violations: EnforcementPolicy::Warn,
            info_violations: EnforcementPolicy::Report,
            auto_fix_enabled: false,
            auto_fix_standards: Vec::new(),
            audit_logging_enabled: true,
            audit_retention_days: 90,
            include_code_snippets: true,
            max_violations_per_message: 100,
        }
    }
}

impl EnforcementConfig {
    /// Create a new enforcement configuration with default values
    pub fn new() -> Self {
        Self::default()
    }

    /// Set policy for critical violations
    pub fn with_critical_policy(mut self, policy: EnforcementPolicy) -> Self {
        self.critical_violations = policy;
        self
    }

    /// Set policy for error violations
    pub fn with_error_policy(mut self, policy: EnforcementPolicy) -> Self {
        self.error_violations = policy;
        self
    }

    /// Set policy for warning violations
    pub fn with_warning_policy(mut self, policy: EnforcementPolicy) -> Self {
        self.warning_violations = policy;
        self
    }

    /// Set policy for info violations
    pub fn with_info_policy(mut self, policy: EnforcementPolicy) -> Self {
        self.info_violations = policy;
        self
    }

    /// Enable auto-fixing
    pub fn with_auto_fix(mut self, enabled: bool) -> Self {
        self.auto_fix_enabled = enabled;
        self
    }

    /// Add a standard that can be auto-fixed
    pub fn add_auto_fix_standard(mut self, standard_id: String) -> Self {
        self.auto_fix_standards.push(standard_id);
        self
    }

    /// Set audit logging enabled
    pub fn with_audit_logging(mut self, enabled: bool) -> Self {
        self.audit_logging_enabled = enabled;
        self
    }

    /// Set audit retention days
    pub fn with_audit_retention(mut self, days: u32) -> Self {
        self.audit_retention_days = days;
        self
    }

    /// Set whether to include code snippets in audit logs
    pub fn with_code_snippets(mut self, include: bool) -> Self {
        self.include_code_snippets = include;
        self
    }

    /// Set maximum violations per message
    pub fn with_max_violations(mut self, max: usize) -> Self {
        self.max_violations_per_message = max;
        self
    }

    /// Check if a standard can be auto-fixed
    pub fn can_auto_fix(&self, standard_id: &str) -> bool {
        self.auto_fix_enabled && self.auto_fix_standards.contains(&standard_id.to_string())
    }
}

/// Standards enforcement configuration file structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StandardsEnforcementConfigFile {
    pub enforcement: EnforcementConfig,
}

impl StandardsEnforcementConfigFile {
    pub fn new(enforcement: EnforcementConfig) -> Self {
        Self { enforcement }
    }
}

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
