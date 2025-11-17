//! Compliance validation system
//!
//! This module provides compliance validation, requirement management, and violation reporting.
//! It ensures that generated code and workspace operations meet compliance requirements.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A compliance requirement that must be validated
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceRequirement {
    /// Unique identifier for the requirement
    pub id: String,

    /// Human-readable name
    pub name: String,

    /// Detailed description
    pub description: String,

    /// Category of compliance requirement
    pub category: ComplianceCategory,

    /// Severity level
    pub severity: ComplianceSeverity,

    /// Scope where this requirement applies
    pub scope: RequirementScope,

    /// Criteria that must be met
    pub criteria: Vec<ComplianceCriterion>,

    /// Enforcement policy
    pub enforcement: EnforcementPolicy,

    /// Remediation guidance
    pub remediation: RemediationGuide,

    /// Semantic version
    pub version: String,

    /// When created
    pub created_at: DateTime<Utc>,

    /// When last updated
    pub updated_at: DateTime<Utc>,

    /// Whether requirement is enabled
    pub enabled: bool,

    /// Additional metadata
    pub metadata: HashMap<String, String>,
}

/// Category of compliance requirement
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ComplianceCategory {
    /// Security-related requirements
    Security,

    /// Performance-related requirements
    Performance,

    /// Code quality requirements
    Quality,

    /// Legal/licensing requirements
    Legal,

    /// Operational requirements
    Operational,

    /// Custom category
    Custom(String),
}

/// Severity level of compliance requirement
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ComplianceSeverity {
    /// Critical - must be fixed immediately
    Critical,

    /// High - should be fixed soon
    High,

    /// Medium - should be addressed
    Medium,

    /// Low - nice to have
    Low,

    /// Info - informational only
    Info,
}

impl PartialOrd for ComplianceSeverity {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ComplianceSeverity {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        use std::cmp::Ordering;
        
        let self_level = match self {
            ComplianceSeverity::Critical => 5,
            ComplianceSeverity::High => 4,
            ComplianceSeverity::Medium => 3,
            ComplianceSeverity::Low => 2,
            ComplianceSeverity::Info => 1,
        };
        
        let other_level = match other {
            ComplianceSeverity::Critical => 5,
            ComplianceSeverity::High => 4,
            ComplianceSeverity::Medium => 3,
            ComplianceSeverity::Low => 2,
            ComplianceSeverity::Info => 1,
        };
        
        self_level.cmp(&other_level)
    }
}

/// Scope where a requirement applies
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequirementScope {
    /// What this applies to
    pub applies_to: ScopeType,

    /// Project types this applies to
    pub project_types: Vec<String>,

    /// Entity types this applies to
    pub entity_types: Vec<String>,
}

/// Type of scope
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ScopeType {
    /// Applies to all projects
    AllProjects,

    /// Applies to specific projects
    SpecificProjects(Vec<String>),

    /// Applies to specific entities
    SpecificEntities(Vec<String>),
}

/// A single compliance criterion
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceCriterion {
    /// Description of the criterion
    pub criterion: String,

    /// Whether this is measurable
    pub measurable: bool,

    /// Validation rule (e.g., regex, expression)
    pub validation_rule: String,

    /// Whether this can be auto-fixed
    pub auto_fixable: bool,
}

/// Enforcement policy for a requirement
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnforcementPolicy {
    /// How strictly to enforce
    pub enforcement_level: EnforcementLevel,

    /// When to enforce
    pub enforcement_point: EnforcementPoint,

    /// Whether to auto-correct violations
    pub auto_correction: bool,
}

/// Enforcement level
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum EnforcementLevel {
    /// Block operation on violation
    Block,

    /// Warn but allow operation
    Warn,

    /// Informational only
    Info,
}

/// When to enforce a requirement
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum EnforcementPoint {
    /// During code generation
    Generation,

    /// During validation phase
    Validation,

    /// During approval phase
    Approval,
}

/// Remediation guidance for violations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemediationGuide {
    /// Steps to fix the violation
    pub steps: Vec<String>,

    /// Code examples showing the fix
    pub examples: Vec<CodeExample>,

    /// Estimated effort to fix
    pub effort_estimate: String,

    /// Whether this can be auto-fixed
    pub auto_fixable: bool,
}

/// Code example for remediation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeExample {
    /// Programming language
    pub language: String,

    /// Example code
    pub code: String,
}

/// A compliance violation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceViolation {
    /// Unique identifier
    pub id: String,

    /// ID of the requirement that was violated
    pub requirement_id: String,

    /// Type of violation
    pub violation_type: String,

    /// Severity of the violation
    pub severity: ComplianceSeverity,

    /// Location of the violation
    pub location: ViolationLocation,

    /// Human-readable description
    pub description: String,

    /// Evidence of the violation (code snippet, etc.)
    pub evidence: String,

    /// Impact of the violation
    pub impact: String,

    /// Remediation guidance
    pub remediation: RemediationGuide,

    /// When the violation was detected
    pub detected_at: DateTime<Utc>,
}

/// Location of a violation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ViolationLocation {
    /// File path
    pub file: String,

    /// Line number
    pub line: Option<usize>,

    /// Column number
    pub column: Option<usize>,

    /// Entity name (if applicable)
    pub entity: Option<String>,
}

/// Result of compliance validation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResult {
    /// Violations found
    pub violations: Vec<ComplianceViolation>,

    /// Warnings (non-blocking issues)
    pub warnings: Vec<ComplianceWarning>,

    /// Whether validation passed
    pub passed: bool,

    /// When validation occurred
    pub timestamp: DateTime<Utc>,

    /// Duration of validation in milliseconds
    pub duration_ms: u64,
}

/// A compliance warning
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceWarning {
    /// Warning message
    pub message: String,

    /// Severity of warning
    pub severity: ComplianceSeverity,

    /// Location of warning
    pub location: Option<ViolationLocation>,
}

/// Compliance metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceMetrics {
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

    /// Compliance rate (0-100)
    pub compliance_rate: f64,

    /// Violation rate per 1000 lines
    pub violation_rate: f64,
}

/// Context for compliance validation
#[derive(Debug, Clone)]
pub struct ComplianceContext {
    /// Project name
    pub project: Option<String>,

    /// Project type
    pub project_type: Option<String>,

    /// Entity name
    pub entity: Option<String>,

    /// Entity type
    pub entity_type: Option<String>,

    /// Operation being performed
    pub operation: Option<String>,

    /// File path being validated
    pub file_path: Option<String>,

    /// Code being validated
    pub code: Option<String>,

    /// Language of code
    pub language: Option<String>,
}

/// Criteria for finding compliance requirements
#[derive(Debug, Clone)]
pub struct RequirementCriteria {
    /// Filter by category
    pub category: Option<ComplianceCategory>,

    /// Filter by severity
    pub severity: Option<ComplianceSeverity>,

    /// Filter by project type
    pub project_type: Option<String>,

    /// Filter by entity type
    pub entity_type: Option<String>,

    /// Search by name/description
    pub search: Option<String>,
}

/// Grouped violations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupedViolations {
    /// Violations grouped by requirement
    pub by_requirement: HashMap<String, Vec<ComplianceViolation>>,

    /// Violations grouped by severity
    pub by_severity: HashMap<String, Vec<ComplianceViolation>>,

    /// Violations grouped by location
    pub by_location: HashMap<String, Vec<ComplianceViolation>>,

    /// Violations grouped by type
    pub by_type: HashMap<String, Vec<ComplianceViolation>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compliance_requirement_creation() {
        let req = ComplianceRequirement {
            id: "req-001".to_string(),
            name: "API Authentication".to_string(),
            description: "All APIs must require authentication".to_string(),
            category: ComplianceCategory::Security,
            severity: ComplianceSeverity::Critical,
            scope: RequirementScope {
                applies_to: ScopeType::AllProjects,
                project_types: vec!["api".to_string()],
                entity_types: vec!["endpoint".to_string()],
            },
            criteria: vec![ComplianceCriterion {
                criterion: "All endpoints must require authentication".to_string(),
                measurable: true,
                validation_rule: "endpoint.requires_auth == true".to_string(),
                auto_fixable: true,
            }],
            enforcement: EnforcementPolicy {
                enforcement_level: EnforcementLevel::Block,
                enforcement_point: EnforcementPoint::Generation,
                auto_correction: true,
            },
            remediation: RemediationGuide {
                steps: vec!["Add authentication middleware".to_string()],
                examples: vec![],
                effort_estimate: "15 minutes".to_string(),
                auto_fixable: true,
            },
            version: "1.0.0".to_string(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            enabled: true,
            metadata: HashMap::new(),
        };

        assert_eq!(req.id, "req-001");
        assert_eq!(req.category, ComplianceCategory::Security);
        assert_eq!(req.severity, ComplianceSeverity::Critical);
    }

    #[test]
    fn test_compliance_violation_creation() {
        let violation = ComplianceViolation {
            id: "viol-001".to_string(),
            requirement_id: "req-001".to_string(),
            violation_type: "missing_authentication".to_string(),
            severity: ComplianceSeverity::Critical,
            location: ViolationLocation {
                file: "src/api.rs".to_string(),
                line: Some(42),
                column: Some(5),
                entity: Some("get_users".to_string()),
            },
            description: "Endpoint does not require authentication".to_string(),
            evidence: "@Get('/users')\nfn get_users() {}".to_string(),
            impact: "Unauthorized access to user data".to_string(),
            remediation: RemediationGuide {
                steps: vec!["Add authentication guard".to_string()],
                examples: vec![],
                effort_estimate: "10 minutes".to_string(),
                auto_fixable: true,
            },
            detected_at: Utc::now(),
        };

        assert_eq!(violation.requirement_id, "req-001");
        assert_eq!(violation.severity, ComplianceSeverity::Critical);
    }

    #[test]
    fn test_severity_ordering() {
        assert!(ComplianceSeverity::Critical > ComplianceSeverity::High);
        assert!(ComplianceSeverity::High > ComplianceSeverity::Medium);
        assert!(ComplianceSeverity::Medium > ComplianceSeverity::Low);
        assert!(ComplianceSeverity::Low > ComplianceSeverity::Info);
    }
}
