use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Severity level for a rule
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    #[serde(rename = "info")]
    Info,
    #[serde(rename = "warning")]
    Warning,
    #[serde(rename = "error")]
    Error,
    #[serde(rename = "critical")]
    Critical,
}

impl std::fmt::Display for Severity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Severity::Info => write!(f, "info"),
            Severity::Warning => write!(f, "warning"),
            Severity::Error => write!(f, "error"),
            Severity::Critical => write!(f, "critical"),
        }
    }
}

/// Category of a standard
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StandardCategory {
    #[serde(rename = "naming")]
    Naming,
    #[serde(rename = "formatting")]
    Formatting,
    #[serde(rename = "architecture")]
    Architecture,
    #[serde(rename = "security")]
    Security,
    #[serde(rename = "performance")]
    Performance,
    #[serde(rename = "testing")]
    Testing,
    #[serde(rename = "documentation")]
    Documentation,
    #[serde(rename = "other")]
    Other,
}

impl std::fmt::Display for StandardCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StandardCategory::Naming => write!(f, "naming"),
            StandardCategory::Formatting => write!(f, "formatting"),
            StandardCategory::Architecture => write!(f, "architecture"),
            StandardCategory::Security => write!(f, "security"),
            StandardCategory::Performance => write!(f, "performance"),
            StandardCategory::Testing => write!(f, "testing"),
            StandardCategory::Documentation => write!(f, "documentation"),
            StandardCategory::Other => write!(f, "other"),
        }
    }
}

/// Example for a rule
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleExample {
    pub valid: String,
    pub invalid: String,
    pub explanation: String,
}

/// Definition of a single rule within a standard
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StandardRuleDefinition {
    pub id: String,
    pub name: String,
    pub description: String,
    pub pattern: String,
    pub severity: Severity,
    pub auto_fixable: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix_template: Option<String>,
    #[serde(default)]
    pub examples: Vec<RuleExample>,
}

/// Complete definition of a standard
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StandardDefinition {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: StandardCategory,
    pub version: String,
    pub author: String,
    pub license: String,
    pub rules: Vec<StandardRuleDefinition>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub documentation_url: Option<String>,
}

/// Reference to a standard within a profile
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StandardReference {
    pub standard_id: String,
    pub version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub severity_override: Option<Severity>,
}

/// Profile combining multiple standards
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StandardProfile {
    pub id: String,
    pub name: String,
    pub description: String,
    pub technology_stack: Vec<String>,
    pub standards: Vec<StandardReference>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime<Utc>>,
}

/// Change in a version
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum VersionChange {
    #[serde(rename = "rule_added")]
    RuleAdded(String),
    #[serde(rename = "rule_removed")]
    RuleRemoved(String),
    #[serde(rename = "rule_modified")]
    RuleModified { rule_id: String, change: String },
    #[serde(rename = "severity_changed")]
    SeverityChanged {
        rule_id: String,
        old_severity: Severity,
        new_severity: Severity,
    },
}

/// Version history entry for a standard
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StandardVersion {
    pub version: String,
    pub created_at: DateTime<Utc>,
    pub created_by: String,
    pub changes: Vec<VersionChange>,
    pub changelog: String,
}

/// Project binding to a specific standard version
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectStandardBinding {
    pub project_id: String,
    pub standard_id: String,
    pub pinned_version: String,
    pub pinned_at: DateTime<Utc>,
    pub pinned_by: String,
}

/// Import source for standards
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ImportSource {
    #[serde(rename = "local")]
    Local,
    #[serde(rename = "remote")]
    Remote,
    #[serde(rename = "library")]
    Library,
}

/// Audit record for imported standards
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportAuditRecord {
    pub standard_id: String,
    pub source: ImportSource,
    pub source_url: String,
    pub imported_version: String,
    pub imported_at: DateTime<Utc>,
    pub imported_by: String,
}
