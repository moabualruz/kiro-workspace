//! Steering rules system for AI guidance and workspace conventions
//!
//! Steering rules are Markdown files with YAML front-matter that guide AI behavior
//! and enforce workspace conventions. Unlike governance rules which are mandatory,
//! steering rules are advisory and can be overridden by developers.
//!
//! Steering rules support conditional inclusion based on:
//! - File patterns (glob matching)
//! - Project types and languages
//! - Workflow phases
//! - Operations
//! - Manual inclusion via context keys

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use chrono::{DateTime, Utc};

/// A steering rule that guides AI behavior and workspace conventions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SteeringRule {
    /// Unique identifier for the rule
    pub id: String,
    
    /// Human-readable title
    pub title: String,
    
    /// Description of what this rule does
    pub description: String,
    
    /// Semantic version (major.minor.patch)
    pub version: String,
    
    /// The actual Markdown content of the rule
    pub content: String,
    
    /// When to include this rule
    pub inclusion: InclusionStrategy,
    
    /// Additional metadata
    pub metadata: HashMap<String, String>,
    
    /// References to related files or documentation
    pub references: Vec<Reference>,
    
    /// Whether this rule is deprecated
    pub deprecated: bool,
    
    /// When this rule will be removed (if deprecated)
    pub deprecation_date: Option<DateTime<Utc>>,
    
    /// Path to migration guide or new rule
    pub migration_path: Option<String>,
    
    /// When this rule was created
    pub created_at: DateTime<Utc>,
    
    /// When this rule was last updated
    pub updated_at: DateTime<Utc>,
    
    /// Who created this rule
    pub created_by: String,
    
    /// Rationale for this rule
    pub rationale: String,
}

/// Strategy for conditionally including a steering rule
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", content = "value")]
pub enum InclusionStrategy {
    /// Always include this rule (default)
    Always,
    
    /// Include only for files matching glob pattern
    FileMatch(String),
    
    /// Include only for specific project types
    ProjectType(String),
    
    /// Include only for specific languages
    Language(String),
    
    /// Include only for specific frameworks
    Framework(String),
    
    /// Include only during specific workflow phases
    Phase(String),
    
    /// Include only for specific operations
    Operation(String),
    
    /// Include only when manually referenced via context key
    Manual,
}

/// A reference to related documentation or files
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reference {
    /// Type of reference (file, url, etc.)
    pub ref_type: String,
    
    /// The reference value (path or URL)
    pub value: String,
    
    /// Optional description
    pub description: Option<String>,
}

/// Context for evaluating steering rule inclusion
#[derive(Debug, Clone)]
pub struct SteeringRuleContext {
    /// Current project name (if any)
    pub project: Option<String>,
    
    /// Project language (e.g., "typescript", "python")
    pub language: Option<String>,
    
    /// Project framework (e.g., "nestjs", "fastapi")
    pub framework: Option<String>,
    
    /// Current workflow phase
    pub phase: Option<String>,
    
    /// Current operation (e.g., "create_entity", "generate_code")
    pub operation: Option<String>,
    
    /// Current file path being processed
    pub file_path: Option<String>,
    
    /// Additional context metadata
    pub metadata: HashMap<String, String>,
}

/// Result of evaluating steering rules for a context
#[derive(Debug, Clone)]
pub struct AppliedSteeringRules {
    /// Rules that were included
    pub rules: Vec<SteeringRule>,
    
    /// Merged content from all rules
    pub merged_content: String,
    
    /// Order in which rules were applied (by precedence)
    pub precedence_order: Vec<String>,
    
    /// Any conflicts detected between rules
    pub conflicts: Vec<SteeringRuleConflict>,
    
    /// When these rules were applied
    pub timestamp: DateTime<Utc>,
}

/// A conflict between steering rules
#[derive(Debug, Clone)]
pub struct SteeringRuleConflict {
    /// IDs of conflicting rules
    pub rule_ids: Vec<String>,
    
    /// Type of conflict
    pub conflict_type: SteeringRuleConflictType,
    
    /// Description of the conflict
    pub description: String,
    
    /// Severity of the conflict
    pub severity: SteeringRuleConflictSeverity,
}

/// Type of conflict between steering rules
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SteeringRuleConflictType {
    /// Multiple rules apply to same context
    Overlapping,
    
    /// Rules suggest conflicting approaches
    Contradictory,
    
    /// Rules have different precedence
    PrecedenceConflict,
}

/// Severity of a steering rule conflict
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SteeringRuleConflictSeverity {
    /// Informational only
    Info,
    
    /// Warning - may cause issues
    Warning,
    
    /// Error - should be resolved
    Error,
}

/// Merged result of multiple steering rules
#[derive(Debug, Clone)]
pub struct MergedSteeringRules {
    /// Combined content from all rules
    pub content: String,
    
    /// Sections from each rule
    pub sections: Vec<SteeringRuleSection>,
    
    /// Merged metadata
    pub metadata: HashMap<String, String>,
}

/// A section from a steering rule in the merged result
#[derive(Debug, Clone)]
pub struct SteeringRuleSection {
    /// Title of the section
    pub title: String,
    
    /// Content of the section
    pub content: String,
    
    /// Which rules contributed to this section
    pub source_rules: Vec<String>,
}

/// Criteria for searching steering rules
#[derive(Debug, Clone, Default)]
pub struct SteeringRuleCriteria {
    /// Search by title (substring match)
    pub title: Option<String>,
    
    /// Search by language
    pub language: Option<String>,
    
    /// Search by framework
    pub framework: Option<String>,
    
    /// Search by phase
    pub phase: Option<String>,
    
    /// Search by operation
    pub operation: Option<String>,
    
    /// Include deprecated rules
    pub include_deprecated: bool,
}

/// Parsed front-matter from a steering rule file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SteeringRuleFrontMatter {
    /// Human-readable title
    pub title: String,
    
    /// Description of what this rule does
    pub description: String,
    
    /// Semantic version
    pub version: String,
    
    /// Author of the rule
    pub author: String,
    
    /// When created
    pub created: String,
    
    /// When last updated
    pub updated: String,
    
    /// Inclusion strategy
    #[serde(default)]
    pub inclusion: Option<String>,
    
    /// File match pattern (for fileMatch inclusion)
    #[serde(default)]
    pub file_match_pattern: Option<String>,
    
    /// Project type matching
    #[serde(default)]
    pub project_type: Option<String>,
    
    /// Language matching
    #[serde(default)]
    pub language: Option<String>,
    
    /// Framework matching
    #[serde(default)]
    pub framework: Option<String>,
    
    /// Phase matching
    #[serde(default)]
    pub phase: Option<String>,
    
    /// Operation matching
    #[serde(default)]
    pub operation: Option<String>,
    
    /// Deprecation status
    #[serde(default)]
    pub deprecated: bool,
    
    /// Deprecation date
    #[serde(default)]
    pub deprecation_date: Option<String>,
    
    /// Migration path
    #[serde(default)]
    pub migration_path: Option<String>,
    
    /// References
    #[serde(default)]
    pub references: Vec<HashMap<String, String>>,
    
    /// Additional metadata
    #[serde(default)]
    pub metadata: HashMap<String, String>,
}

/// Error type for steering rule operations
#[derive(Debug, Clone)]
pub enum SteeringRuleError {
    /// Rule not found
    RuleNotFound(String),
    
    /// Invalid rule format
    InvalidFormat(String),
    
    /// File I/O error
    FileError(String),
    
    /// YAML parsing error
    YamlError(String),
    
    /// Invalid inclusion strategy
    InvalidInclusionStrategy(String),
    
    /// Conflict detected
    ConflictDetected(String),
    
    /// Other error
    Other(String),
}

impl std::fmt::Display for SteeringRuleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SteeringRuleError::RuleNotFound(id) => write!(f, "Steering rule not found: {}", id),
            SteeringRuleError::InvalidFormat(msg) => write!(f, "Invalid steering rule format: {}", msg),
            SteeringRuleError::FileError(msg) => write!(f, "File error: {}", msg),
            SteeringRuleError::YamlError(msg) => write!(f, "YAML error: {}", msg),
            SteeringRuleError::InvalidInclusionStrategy(msg) => write!(f, "Invalid inclusion strategy: {}", msg),
            SteeringRuleError::ConflictDetected(msg) => write!(f, "Conflict detected: {}", msg),
            SteeringRuleError::Other(msg) => write!(f, "Error: {}", msg),
        }
    }
}

impl std::error::Error for SteeringRuleError {}

pub type SteeringRuleResult<T> = Result<T, SteeringRuleError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_steering_rule_creation() {
        let rule = SteeringRule {
            id: "test-rule".to_string(),
            title: "Test Rule".to_string(),
            description: "A test rule".to_string(),
            version: "1.0.0".to_string(),
            content: "# Test Content".to_string(),
            inclusion: InclusionStrategy::Always,
            metadata: HashMap::new(),
            references: vec![],
            deprecated: false,
            deprecation_date: None,
            migration_path: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            created_by: "test".to_string(),
            rationale: "Test rationale".to_string(),
        };

        assert_eq!(rule.id, "test-rule");
        assert_eq!(rule.title, "Test Rule");
        assert!(!rule.deprecated);
    }

    #[test]
    fn test_inclusion_strategy_serialization() {
        let strategies = vec![
            InclusionStrategy::Always,
            InclusionStrategy::FileMatch("*.ts".to_string()),
            InclusionStrategy::Language("typescript".to_string()),
            InclusionStrategy::Phase("generation".to_string()),
            InclusionStrategy::Manual,
        ];

        for strategy in strategies {
            let json = serde_json::to_string(&strategy).unwrap();
            let deserialized: InclusionStrategy = serde_json::from_str(&json).unwrap();
            assert_eq!(strategy, deserialized);
        }
    }

    #[test]
    fn test_steering_rule_context() {
        let context = SteeringRuleContext {
            project: Some("my-project".to_string()),
            language: Some("typescript".to_string()),
            framework: Some("nestjs".to_string()),
            phase: Some("generation".to_string()),
            operation: Some("create_entity".to_string()),
            file_path: Some("src/entities/user.ts".to_string()),
            metadata: HashMap::new(),
        };

        assert_eq!(context.project, Some("my-project".to_string()));
        assert_eq!(context.language, Some("typescript".to_string()));
    }
}
