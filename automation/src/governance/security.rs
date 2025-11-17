//! Security enforcer implementation
//!
//! This module provides security validation, constraint management, and violation detection.
//! It ensures that operations respect security boundaries and access control policies.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A security constraint that must be enforced
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityConstraint {
    /// Unique identifier for the constraint
    pub id: String,

    /// Human-readable name
    pub name: String,

    /// Detailed description
    pub description: String,

    /// Type of security constraint
    pub constraint_type: SecurityConstraintType,

    /// Severity level
    pub severity: SecuritySeverity,

    /// Scope where this constraint applies
    pub scope: ConstraintScope,

    /// Rules that define the constraint
    pub rules: Vec<SecurityRule>,

    /// Enforcement policy
    pub enforcement: SecurityEnforcement,

    /// Semantic version
    pub version: String,

    /// When created
    pub created_at: DateTime<Utc>,

    /// When last updated
    pub updated_at: DateTime<Utc>,

    /// Whether constraint is enabled
    pub enabled: bool,

    /// Additional metadata
    pub metadata: HashMap<String, String>,
}

/// Type of security constraint
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum SecurityConstraintType {
    /// Access control constraint
    AccessControl,

    /// Resource boundary constraint
    ResourceBoundary,

    /// Operation restriction constraint
    OperationRestriction,

    /// Data protection constraint
    DataProtection,

    /// Sandbox boundary constraint
    SandboxBoundary,

    /// Custom constraint type
    Custom(String),
}

/// Severity level of security constraint
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SecuritySeverity {
    /// Critical - must be enforced
    Critical,

    /// High - should be enforced
    High,

    /// Medium - should be monitored
    Medium,

    /// Low - informational
    Low,
}

/// Scope where a security constraint applies
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConstraintScope {
    /// What this applies to
    pub applies_to: ScopeTarget,

    /// Project types this applies to
    pub project_types: Vec<String>,

    /// Resource types this applies to
    pub resource_types: Vec<String>,

    /// Operations this applies to
    pub operations: Vec<String>,
}

/// Target of a constraint scope
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ScopeTarget {
    /// Applies globally
    Global,

    /// Applies to specific projects
    SpecificProjects(Vec<String>),

    /// Applies to specific resources
    SpecificResources(Vec<String>),

    /// Applies to specific operations
    SpecificOperations(Vec<String>),
}

/// A security rule that defines constraint behavior
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityRule {
    /// Rule identifier
    pub id: String,

    /// Rule description
    pub description: String,

    /// Condition that triggers the rule
    pub condition: SecurityCondition,

    /// Action to take when condition is met
    pub action: SecurityAction,

    /// Whether rule is enabled
    pub enabled: bool,
}

/// A condition that triggers security validation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityCondition {
    /// Field to evaluate
    pub field: String,

    /// Operator to use
    pub operator: SecurityOperator,

    /// Value to compare against
    pub value: String,
}

/// Operators for security condition evaluation
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum SecurityOperator {
    /// Exact equality
    Equals,

    /// Not equal
    NotEquals,

    /// Value is in list
    In,

    /// Value is not in list
    NotIn,

    /// Regex pattern match
    Matches,

    /// String contains substring
    Contains,

    /// String starts with
    StartsWith,

    /// String ends with
    EndsWith,
}

/// An action to take when security rule applies
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityAction {
    /// Type of action
    pub action_type: SecurityActionType,

    /// Parameters for the action
    pub parameters: HashMap<String, String>,
}

/// Types of security actions
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum SecurityActionType {
    /// Allow the operation
    Allow,

    /// Deny the operation
    Deny,

    /// Issue a warning
    Warn,

    /// Log the operation
    Log,

    /// Require approval
    RequireApproval,
}

/// Enforcement policy for security constraints
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityEnforcement {
    /// Enforcement level
    pub enforcement_level: EnforcementLevel,

    /// Point where enforcement occurs
    pub enforcement_point: EnforcementPoint,

    /// Whether violations can be auto-corrected
    pub auto_correction: bool,

    /// Remediation guidance
    pub remediation: String,
}

/// Level of enforcement
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum EnforcementLevel {
    /// Block the operation
    Block,

    /// Warn but allow
    Warn,

    /// Log only
    Log,

    /// Require approval
    RequireApproval,
}

/// Point where enforcement occurs
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum EnforcementPoint {
    /// Enforce during generation
    Generation,

    /// Enforce during validation
    Validation,

    /// Enforce during execution
    Execution,

    /// Enforce at all points
    All,
}

/// A security violation detected during validation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityViolation {
    /// Unique identifier for the violation
    pub id: String,

    /// ID of the constraint that was violated
    pub constraint_id: String,

    /// Type of violation
    pub violation_type: String,

    /// Severity of the violation
    pub severity: SecuritySeverity,

    /// Location where violation occurred
    pub location: ViolationLocation,

    /// Description of the violation
    pub description: String,

    /// Evidence of the violation
    pub evidence: String,

    /// Impact of the violation
    pub impact: String,

    /// Remediation steps
    pub remediation: String,

    /// When the violation was detected
    pub detected_at: DateTime<Utc>,
}

/// Location where a violation occurred
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ViolationLocation {
    /// File path
    pub file: String,

    /// Line number
    pub line: Option<usize>,

    /// Column number
    pub column: Option<usize>,

    /// Entity name
    pub entity: Option<String>,
}

/// Result of security validation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityValidationResult {
    /// Violations found
    pub violations: Vec<SecurityViolation>,

    /// Warnings issued
    pub warnings: Vec<SecurityWarning>,

    /// Whether validation passed
    pub passed: bool,

    /// When validation occurred
    pub timestamp: DateTime<Utc>,

    /// Duration of validation in milliseconds
    pub duration_ms: u64,
}

/// A security warning
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityWarning {
    /// Warning message
    pub message: String,

    /// Severity of the warning
    pub severity: SecuritySeverity,

    /// Location of the warning
    pub location: Option<ViolationLocation>,
}

/// Context for security validation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityContext {
    /// Project identifier
    pub project: Option<String>,

    /// Operation being performed
    pub operation: String,

    /// Actor performing the operation
    pub actor: String,

    /// Actor's role
    pub role: String,

    /// Resource being accessed
    pub resource: Option<String>,

    /// File path being accessed
    pub file_path: Option<String>,

    /// Entity being accessed
    pub entity: Option<String>,

    /// Additional context data
    pub metadata: HashMap<String, String>,
}

/// Criteria for finding security constraints
#[derive(Debug, Clone)]
pub struct ConstraintCriteria {
    /// Filter by constraint type
    pub constraint_type: Option<SecurityConstraintType>,

    /// Filter by severity
    pub severity: Option<SecuritySeverity>,

    /// Filter by scope target
    pub scope_target: Option<ScopeTarget>,

    /// Search term
    pub search: Option<String>,
}

/// Grouped security violations
#[derive(Debug, Clone)]
pub struct GroupedViolations {
    /// Violations grouped by constraint
    pub by_constraint: HashMap<String, Vec<SecurityViolation>>,

    /// Violations grouped by severity
    pub by_severity: HashMap<String, Vec<SecurityViolation>>,

    /// Violations grouped by location
    pub by_location: HashMap<String, Vec<SecurityViolation>>,

    /// Violations grouped by type
    pub by_type: HashMap<String, Vec<SecurityViolation>>,
}

/// Security metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityMetrics {
    /// Total violations
    pub total_violations: usize,

    /// Critical violations
    pub critical: usize,

    /// High severity violations
    pub high: usize,

    /// Medium severity violations
    pub medium: usize,

    /// Low severity violations
    pub low: usize,

    /// Security score (0-100)
    pub security_score: f64,

    /// Violation rate per 1000 operations
    pub violation_rate: f64,
}

/// Security event for logging
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityEvent {
    /// Event identifier
    pub id: String,

    /// Event type
    pub event_type: SecurityEventType,

    /// Severity of the event
    pub severity: SecuritySeverity,

    /// Actor who triggered the event
    pub actor: String,

    /// Operation performed
    pub operation: String,

    /// Resource affected
    pub resource: Option<String>,

    /// Result of the operation
    pub result: OperationResult,

    /// Additional details
    pub details: HashMap<String, String>,

    /// When the event occurred
    pub timestamp: DateTime<Utc>,
}

/// Type of security event
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum SecurityEventType {
    /// Access attempt
    AccessAttempt,

    /// Access denied
    AccessDenied,

    /// Constraint violation
    ConstraintViolation,

    /// Suspicious activity
    SuspiciousActivity,

    /// Configuration change
    ConfigurationChange,

    /// Approval required
    ApprovalRequired,

    /// Operation blocked
    OperationBlocked,
}

/// Result of an operation
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum OperationResult {
    /// Operation succeeded
    Success,

    /// Operation failed
    Failed,

    /// Operation blocked
    Blocked,

    /// Operation requires approval
    PendingApproval,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_security_constraint_creation() {
        let constraint = SecurityConstraint {
            id: "sc-001".to_string(),
            name: "Test Constraint".to_string(),
            description: "A test constraint".to_string(),
            constraint_type: SecurityConstraintType::AccessControl,
            severity: SecuritySeverity::High,
            scope: ConstraintScope {
                applies_to: ScopeTarget::Global,
                project_types: vec![],
                resource_types: vec![],
                operations: vec![],
            },
            rules: vec![],
            enforcement: SecurityEnforcement {
                enforcement_level: EnforcementLevel::Block,
                enforcement_point: EnforcementPoint::Generation,
                auto_correction: false,
                remediation: "Fix the issue".to_string(),
            },
            version: "1.0.0".to_string(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            enabled: true,
            metadata: HashMap::new(),
        };

        assert_eq!(constraint.id, "sc-001");
        assert_eq!(constraint.severity, SecuritySeverity::High);
    }

    #[test]
    fn test_security_violation_creation() {
        let violation = SecurityViolation {
            id: "sv-001".to_string(),
            constraint_id: "sc-001".to_string(),
            violation_type: "test".to_string(),
            severity: SecuritySeverity::Critical,
            location: ViolationLocation {
                file: "test.rs".to_string(),
                line: Some(10),
                column: Some(5),
                entity: Some("TestEntity".to_string()),
            },
            description: "Test violation".to_string(),
            evidence: "test evidence".to_string(),
            impact: "test impact".to_string(),
            remediation: "test remediation".to_string(),
            detected_at: Utc::now(),
        };

        assert_eq!(violation.severity, SecuritySeverity::Critical);
        assert_eq!(violation.location.line, Some(10));
    }

    #[test]
    fn test_security_event_creation() {
        let event = SecurityEvent {
            id: "se-001".to_string(),
            event_type: SecurityEventType::AccessAttempt,
            severity: SecuritySeverity::Medium,
            actor: "user-123".to_string(),
            operation: "read_file".to_string(),
            resource: Some("config.yaml".to_string()),
            result: OperationResult::Success,
            details: HashMap::new(),
            timestamp: Utc::now(),
        };

        assert_eq!(event.event_type, SecurityEventType::AccessAttempt);
        assert_eq!(event.result, OperationResult::Success);
    }
}
