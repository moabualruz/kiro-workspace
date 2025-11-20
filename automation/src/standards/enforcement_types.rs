use crate::standards::configuration::Severity;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Severity level for violations (used in enforcement context)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum ViolationSeverity {
    #[serde(rename = "info")]
    Info,
    #[serde(rename = "warning")]
    Warning,
    #[serde(rename = "error")]
    Error,
    #[serde(rename = "critical")]
    Critical,
}

impl ViolationSeverity {
    /// Convert from configuration Severity to ViolationSeverity
    pub fn from_severity(severity: Severity) -> Self {
        match severity {
            Severity::Info => ViolationSeverity::Info,
            Severity::Warning => ViolationSeverity::Warning,
            Severity::Error => ViolationSeverity::Error,
            Severity::Critical => ViolationSeverity::Critical,
        }
    }

    /// Check if this severity should block generation
    pub fn blocks_generation(&self) -> bool {
        matches!(self, ViolationSeverity::Critical | ViolationSeverity::Error)
    }
}

impl std::fmt::Display for ViolationSeverity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ViolationSeverity::Info => write!(f, "info"),
            ViolationSeverity::Warning => write!(f, "warning"),
            ViolationSeverity::Error => write!(f, "error"),
            ViolationSeverity::Critical => write!(f, "critical"),
        }
    }
}

/// Location of a violation in code
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeLocation {
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub context: String,
}

impl CodeLocation {
    pub fn new(file: String, line: usize, column: usize, context: String) -> Self {
        Self {
            file,
            line,
            column,
            context,
        }
    }
}

/// A single standard violation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StandardViolation {
    pub standard_id: String,
    pub standard_name: String,
    pub rule_id: String,
    pub severity: ViolationSeverity,
    pub location: CodeLocation,
    pub message: String,
    pub remediation_suggestion: Option<String>,
    pub code_snippet: String,
}

impl StandardViolation {
    pub fn new(
        standard_id: String,
        standard_name: String,
        rule_id: String,
        severity: ViolationSeverity,
        location: CodeLocation,
        message: String,
        code_snippet: String,
    ) -> Self {
        Self {
            standard_id,
            standard_name,
            rule_id,
            severity,
            location,
            message,
            remediation_suggestion: None,
            code_snippet,
        }
    }

    pub fn with_remediation(mut self, suggestion: String) -> Self {
        self.remediation_suggestion = Some(suggestion);
        self
    }
}

/// Result of validating code against standards
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResult {
    pub violations: Vec<StandardViolation>,
    pub has_critical: bool,
    pub has_errors: bool,
    pub has_warnings: bool,
    pub total_violations: usize,
}

impl ValidationResult {
    pub fn new() -> Self {
        Self {
            violations: Vec::new(),
            has_critical: false,
            has_errors: false,
            has_warnings: false,
            total_violations: 0,
        }
    }

    pub fn add_violation(&mut self, violation: StandardViolation) {
        match violation.severity {
            ViolationSeverity::Critical => self.has_critical = true,
            ViolationSeverity::Error => self.has_errors = true,
            ViolationSeverity::Warning => self.has_warnings = true,
            ViolationSeverity::Info => {}
        }
        self.total_violations += 1;
        self.violations.push(violation);
    }

    pub fn is_valid(&self) -> bool {
        self.total_violations == 0
    }

    pub fn has_blocking_violations(&self) -> bool {
        self.has_critical || self.has_errors
    }
}

impl Default for ValidationResult {
    fn default() -> Self {
        Self::new()
    }
}

/// Enforcement action taken on violations
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EnforcementAction {
    #[serde(rename = "blocked")]
    Blocked,
    #[serde(rename = "warned")]
    Warned,
    #[serde(rename = "reported")]
    Reported,
    #[serde(rename = "auto_fixed")]
    AutoFixed,
}

impl std::fmt::Display for EnforcementAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EnforcementAction::Blocked => write!(f, "blocked"),
            EnforcementAction::Warned => write!(f, "warned"),
            EnforcementAction::Reported => write!(f, "reported"),
            EnforcementAction::AutoFixed => write!(f, "auto_fixed"),
        }
    }
}

/// Result of enforcement action
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnforcementResult {
    pub allowed: bool,
    pub action: EnforcementAction,
    pub message: String,
    pub suggestions: Vec<String>,
    /// Information about exceptions that were applied
    pub exceptions_applied: Vec<String>,
}

impl EnforcementResult {
    pub fn allowed(message: String) -> Self {
        Self {
            allowed: true,
            action: EnforcementAction::Reported,
            message,
            suggestions: Vec::new(),
            exceptions_applied: Vec::new(),
        }
    }

    pub fn blocked(message: String, suggestions: Vec<String>) -> Self {
        Self {
            allowed: false,
            action: EnforcementAction::Blocked,
            message,
            suggestions,
            exceptions_applied: Vec::new(),
        }
    }

    pub fn warned(message: String, suggestions: Vec<String>) -> Self {
        Self {
            allowed: true,
            action: EnforcementAction::Warned,
            message,
            suggestions,
            exceptions_applied: Vec::new(),
        }
    }

    pub fn with_suggestion(mut self, suggestion: String) -> Self {
        self.suggestions.push(suggestion);
        self
    }

    pub fn with_exception_applied(mut self, exception_info: String) -> Self {
        self.exceptions_applied.push(exception_info);
        self
    }
}

/// Audit log entry for enforcement actions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLogEntry {
    pub timestamp: DateTime<Utc>,
    pub event_type: AuditEventType,
    pub standard_id: String,
    pub standard_name: String,
    pub violation_count: usize,
    pub critical_count: usize,
    pub warning_count: usize,
    pub enforcement_action: EnforcementAction,
    pub user_id: Option<String>,
    pub workspace_id: String,
    pub project_id: Option<String>,
    pub generated_file: String,
    pub violations: Vec<StandardViolation>,
    pub correlation_id: String,
}

impl AuditLogEntry {
    pub fn new(
        standard_id: String,
        standard_name: String,
        workspace_id: String,
        generated_file: String,
        correlation_id: String,
    ) -> Self {
        Self {
            timestamp: Utc::now(),
            event_type: AuditEventType::StandardsEnforced,
            standard_id,
            standard_name,
            violation_count: 0,
            critical_count: 0,
            warning_count: 0,
            enforcement_action: EnforcementAction::Reported,
            user_id: None,
            workspace_id,
            project_id: None,
            generated_file,
            violations: Vec::new(),
            correlation_id,
        }
    }

    pub fn with_violations(mut self, violations: Vec<StandardViolation>) -> Self {
        self.violation_count = violations.len();
        self.critical_count = violations
            .iter()
            .filter(|v| v.severity == ViolationSeverity::Critical)
            .count();
        self.warning_count = violations
            .iter()
            .filter(|v| v.severity == ViolationSeverity::Warning)
            .count();
        self.violations = violations;
        self
    }

    pub fn with_user(mut self, user_id: String) -> Self {
        self.user_id = Some(user_id);
        self
    }

    pub fn with_project(mut self, project_id: String) -> Self {
        self.project_id = Some(project_id);
        self
    }

    pub fn with_action(mut self, action: EnforcementAction) -> Self {
        self.enforcement_action = action;
        self
    }

    pub fn with_event_type(mut self, event_type: AuditEventType) -> Self {
        self.event_type = event_type;
        self
    }
}

/// Type of audit event
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditEventType {
    #[serde(rename = "standards_enforced")]
    StandardsEnforced,
    #[serde(rename = "violation_detected")]
    ViolationDetected,
    #[serde(rename = "generation_blocked")]
    GenerationBlocked,
    #[serde(rename = "generation_approved")]
    GenerationApproved,
    #[serde(rename = "standards_updated")]
    StandardsUpdated,
}

impl std::fmt::Display for AuditEventType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AuditEventType::StandardsEnforced => write!(f, "standards_enforced"),
            AuditEventType::ViolationDetected => write!(f, "violation_detected"),
            AuditEventType::GenerationBlocked => write!(f, "generation_blocked"),
            AuditEventType::GenerationApproved => write!(f, "generation_approved"),
            AuditEventType::StandardsUpdated => write!(f, "standards_updated"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_violation_severity_blocks_generation() {
        assert!(ViolationSeverity::Critical.blocks_generation());
        assert!(ViolationSeverity::Error.blocks_generation());
        assert!(!ViolationSeverity::Warning.blocks_generation());
        assert!(!ViolationSeverity::Info.blocks_generation());
    }

    #[test]
    fn test_violation_severity_display() {
        assert_eq!(ViolationSeverity::Critical.to_string(), "critical");
        assert_eq!(ViolationSeverity::Error.to_string(), "error");
        assert_eq!(ViolationSeverity::Warning.to_string(), "warning");
        assert_eq!(ViolationSeverity::Info.to_string(), "info");
    }

    #[test]
    fn test_code_location_creation() {
        let location = CodeLocation::new(
            "src/main.rs".to_string(),
            42,
            10,
            "let x = 5;".to_string(),
        );
        assert_eq!(location.file, "src/main.rs");
        assert_eq!(location.line, 42);
        assert_eq!(location.column, 10);
    }

    #[test]
    fn test_standard_violation_creation() {
        let location = CodeLocation::new(
            "src/main.rs".to_string(),
            42,
            10,
            "let x = 5;".to_string(),
        );
        let violation = StandardViolation::new(
            "naming".to_string(),
            "Naming Conventions".to_string(),
            "camel-case".to_string(),
            ViolationSeverity::Warning,
            location,
            "Variable names must use camelCase".to_string(),
            "let myVar = 5;".to_string(),
        );

        assert_eq!(violation.standard_id, "naming");
        assert_eq!(violation.severity, ViolationSeverity::Warning);
        assert_eq!(violation.remediation_suggestion, None);
    }

    #[test]
    fn test_standard_violation_with_remediation() {
        let location = CodeLocation::new(
            "src/main.rs".to_string(),
            42,
            10,
            "let x = 5;".to_string(),
        );
        let violation = StandardViolation::new(
            "naming".to_string(),
            "Naming Conventions".to_string(),
            "camel-case".to_string(),
            ViolationSeverity::Warning,
            location,
            "Variable names must use camelCase".to_string(),
            "let myVar = 5;".to_string(),
        )
        .with_remediation("Rename to myVar".to_string());

        assert_eq!(
            violation.remediation_suggestion,
            Some("Rename to myVar".to_string())
        );
    }

    #[test]
    fn test_validation_result_tracking() {
        let mut result = ValidationResult::new();
        assert!(result.is_valid());
        assert!(!result.has_blocking_violations());

        let location = CodeLocation::new(
            "src/main.rs".to_string(),
            42,
            10,
            "let x = 5;".to_string(),
        );
        let violation = StandardViolation::new(
            "naming".to_string(),
            "Naming Conventions".to_string(),
            "camel-case".to_string(),
            ViolationSeverity::Critical,
            location,
            "Variable names must use camelCase".to_string(),
            "let myVar = 5;".to_string(),
        );

        result.add_violation(violation);
        assert!(!result.is_valid());
        assert!(result.has_blocking_violations());
        assert!(result.has_critical);
        assert_eq!(result.total_violations, 1);
    }

    #[test]
    fn test_enforcement_action_display() {
        assert_eq!(EnforcementAction::Blocked.to_string(), "blocked");
        assert_eq!(EnforcementAction::Warned.to_string(), "warned");
        assert_eq!(EnforcementAction::Reported.to_string(), "reported");
        assert_eq!(EnforcementAction::AutoFixed.to_string(), "auto_fixed");
    }

    #[test]
    fn test_enforcement_result_creation() {
        let result = EnforcementResult::blocked(
            "Generation blocked".to_string(),
            vec!["Fix naming".to_string()],
        );
        assert!(!result.allowed);
        assert_eq!(result.action, EnforcementAction::Blocked);
        assert_eq!(result.suggestions.len(), 1);
    }

    #[test]
    fn test_audit_log_entry_creation() {
        let entry = AuditLogEntry::new(
            "naming".to_string(),
            "Naming Conventions".to_string(),
            "workspace-1".to_string(),
            "src/main.rs".to_string(),
            "corr-123".to_string(),
        );

        assert_eq!(entry.standard_id, "naming");
        assert_eq!(entry.workspace_id, "workspace-1");
        assert_eq!(entry.violation_count, 0);
    }

    #[test]
    fn test_audit_event_type_display() {
        assert_eq!(AuditEventType::StandardsEnforced.to_string(), "standards_enforced");
        assert_eq!(AuditEventType::GenerationBlocked.to_string(), "generation_blocked");
    }
}
