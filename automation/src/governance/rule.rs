//! Rule definition and schema
//!
//! This module defines the core rule structure, conditions, actions, and related types
//! for the workspace rules engine.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A workspace rule that enforces governance and compliance
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rule {
    /// Unique identifier for the rule
    pub id: String,

    /// Human-readable name
    pub name: String,

    /// Detailed description of what the rule does
    pub description: String,

    /// Semantic version of the rule
    pub version: String,

    /// Priority level (1-100, higher = higher priority)
    pub priority: u32,

    /// Scope where this rule applies
    pub scope: RuleScope,

    /// Conditions that must be met for the rule to apply
    pub conditions: Vec<Condition>,

    /// Actions to take when rule applies
    pub actions: Vec<Action>,

    /// Whether the rule is currently enabled
    pub enabled: bool,

    /// When the rule was created
    pub created_at: DateTime<Utc>,

    /// When the rule was last updated
    pub updated_at: DateTime<Utc>,

    /// User who created the rule
    pub created_by: String,

    /// Rationale for why this rule exists
    pub rationale: String,

    /// Exceptions to this rule
    pub exceptions: Vec<Exception>,

    /// Additional metadata
    pub metadata: HashMap<String, String>,
}

/// Scope where a rule applies
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum RuleScope {
    /// Applies globally to entire workspace
    Global,

    /// Applies to entire workspace
    Workspace,

    /// Applies to specific project
    Project(String),

    /// Applies to specific operation type
    Operation(String),

    /// Applies to specific resource type
    Resource(String),
}

/// A condition that must be evaluated
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Condition {
    /// Field to evaluate
    pub field: String,

    /// Operator to use
    pub operator: ConditionOperator,

    /// Value to compare against
    pub value: serde_json::Value,
}

/// Operators for condition evaluation
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ConditionOperator {
    /// Exact equality
    Equals,

    /// Not equal
    NotEquals,

    /// Greater than
    GreaterThan,

    /// Less than
    LessThan,

    /// Greater than or equal
    GreaterThanOrEqual,

    /// Less than or equal
    LessThanOrEqual,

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

/// An action to take when rule applies
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Action {
    /// Type of action
    pub action_type: ActionType,

    /// Parameters for the action
    pub parameters: HashMap<String, serde_json::Value>,
}

/// Types of actions a rule can take
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ActionType {
    /// Allow the operation
    Allow,

    /// Deny the operation
    Deny,

    /// Issue a warning
    Warn,

    /// Modify the operation or data
    Modify,

    /// Log the operation
    Log,

    /// Send notification
    Notify,

    /// Require approval
    RequireApproval,
}

/// An exception to a rule
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Exception {
    /// Unique identifier for the exception
    pub id: String,

    /// Reason for the exception
    pub reason: String,

    /// User who granted the exception
    pub granted_by: String,

    /// When the exception was granted
    pub granted_at: DateTime<Utc>,

    /// When the exception expires (None = permanent)
    pub expires_at: Option<DateTime<Utc>>,
}

/// Context for rule evaluation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvaluationContext {
    /// Type of operation being performed
    pub operation: String,

    /// Project being operated on (if applicable)
    pub project: Option<String>,

    /// User performing the operation
    pub user: String,

    /// Resource being operated on
    pub resource: String,

    /// Additional metadata for evaluation
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Result of evaluating a single rule
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvaluationResult {
    /// ID of the rule that was evaluated
    pub rule_id: String,

    /// Whether the rule's conditions matched
    pub matched: bool,

    /// Action to take if matched
    pub action: Option<Action>,

    /// When the evaluation occurred
    pub timestamp: DateTime<Utc>,

    /// Priority of the rule
    pub priority: u32,
}

/// Resolved result after conflict resolution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolvedResult {
    /// Final action to take
    pub final_action: Action,

    /// Rules that were applied
    pub applied_rules: Vec<String>,

    /// Conflicts that were detected
    pub conflicts: Vec<RuleConflict>,

    /// When resolution occurred
    pub timestamp: DateTime<Utc>,
}

/// A conflict between rules
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleConflict {
    /// IDs of conflicting rules
    pub rule_ids: Vec<String>,

    /// Type of conflict
    pub conflict_type: ConflictType,

    /// Description of the conflict
    pub description: String,

    /// Severity of the conflict
    pub severity: ConflictSeverity,
}

/// Types of conflicts between rules
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ConflictType {
    /// Multiple rules match the same condition
    Overlapping,

    /// Rules produce contradictory actions
    Contradictory,

    /// Rules depend on each other circularly
    Circular,

    /// Rules have incompatible scopes
    IncompatibleScope,
}

/// Severity of a conflict
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum ConflictSeverity {
    /// Informational only
    Info,

    /// Warning but not blocking
    Warning,

    /// Error that must be resolved
    Error,
}

/// Resolution of a conflict
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Resolution {
    /// ID of the conflict being resolved
    pub conflict_id: String,

    /// Strategy used to resolve
    pub strategy: ResolutionStrategy,

    /// Result of the resolution
    pub result: String,
}

/// Strategy for resolving conflicts
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ResolutionStrategy {
    /// Use rule priority to resolve
    Precedence,

    /// Merge compatible rules
    Merge,

    /// Require manual human decision
    Manual,

    /// Use most specific rule
    MostSpecific,

    /// Use most recent rule
    MostRecent,
}

/// Validation error for a rule
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationError {
    /// Field that has the error
    pub field: String,

    /// Error message
    pub message: String,

    /// Severity of the error
    pub severity: ValidationSeverity,
}

/// Severity of a validation error
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ValidationSeverity {
    /// Warning only
    Warning,

    /// Error that prevents rule registration
    Error,
}

impl Rule {
    /// Create a new rule
    pub fn new(
        id: String,
        name: String,
        description: String,
        scope: RuleScope,
        created_by: String,
    ) -> Self {
        Self {
            id,
            name,
            description,
            version: "1.0.0".to_string(),
            priority: 50,
            scope,
            conditions: Vec::new(),
            actions: Vec::new(),
            enabled: true,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            created_by,
            rationale: String::new(),
            exceptions: Vec::new(),
            metadata: HashMap::new(),
        }
    }

    /// Add a condition to the rule
    pub fn with_condition(mut self, condition: Condition) -> Self {
        self.conditions.push(condition);
        self
    }

    /// Add an action to the rule
    pub fn with_action(mut self, action: Action) -> Self {
        self.actions.push(action);
        self
    }

    /// Set the priority
    pub fn with_priority(mut self, priority: u32) -> Self {
        self.priority = priority.min(100);
        self
    }

    /// Set the rationale
    pub fn with_rationale(mut self, rationale: String) -> Self {
        self.rationale = rationale;
        self
    }

    /// Add an exception
    pub fn with_exception(mut self, exception: Exception) -> Self {
        self.exceptions.push(exception);
        self
    }

    /// Check if rule is applicable (enabled and not expired)
    pub fn is_applicable(&self) -> bool {
        if !self.enabled {
            return false;
        }

        // Check if all exceptions have expired
        let now = Utc::now();
        for exception in &self.exceptions {
            if let Some(expires_at) = exception.expires_at {
                if now < expires_at {
                    return false;
                }
            } else {
                // Permanent exception
                return false;
            }
        }

        true
    }
}

impl Condition {
    /// Create a new condition
    pub fn new(field: String, operator: ConditionOperator, value: serde_json::Value) -> Self {
        Self {
            field,
            operator,
            value,
        }
    }
}

impl Action {
    /// Create a new action
    pub fn new(action_type: ActionType) -> Self {
        Self {
            action_type,
            parameters: HashMap::new(),
        }
    }

    /// Add a parameter to the action
    pub fn with_parameter(mut self, key: String, value: serde_json::Value) -> Self {
        self.parameters.insert(key, value);
        self
    }
}

impl Exception {
    /// Create a new exception
    pub fn new(id: String, reason: String, granted_by: String) -> Self {
        Self {
            id,
            reason,
            granted_by,
            granted_at: Utc::now(),
            expires_at: None,
        }
    }

    /// Set expiration time
    pub fn with_expiration(mut self, expires_at: DateTime<Utc>) -> Self {
        self.expires_at = Some(expires_at);
        self
    }

    /// Check if exception is still valid
    pub fn is_valid(&self) -> bool {
        if let Some(expires_at) = self.expires_at {
            Utc::now() < expires_at
        } else {
            true
        }
    }
}

impl EvaluationContext {
    /// Create a new evaluation context
    pub fn new(operation: String, user: String, resource: String) -> Self {
        Self {
            operation,
            project: None,
            user,
            resource,
            metadata: HashMap::new(),
        }
    }

    /// Set the project
    pub fn with_project(mut self, project: String) -> Self {
        self.project = Some(project);
        self
    }

    /// Add metadata
    pub fn with_metadata(mut self, key: String, value: serde_json::Value) -> Self {
        self.metadata.insert(key, value);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rule_creation() {
        let rule = Rule::new(
            "rule-1".to_string(),
            "Test Rule".to_string(),
            "A test rule".to_string(),
            RuleScope::Global,
            "admin".to_string(),
        );

        assert_eq!(rule.id, "rule-1");
        assert_eq!(rule.name, "Test Rule");
        assert!(rule.enabled);
        assert_eq!(rule.priority, 50);
    }

    #[test]
    fn test_rule_builder() {
        let condition = Condition::new(
            "operation".to_string(),
            ConditionOperator::Equals,
            serde_json::json!("generate"),
        );

        let action = Action::new(ActionType::Deny);

        let rule = Rule::new(
            "rule-1".to_string(),
            "Test Rule".to_string(),
            "A test rule".to_string(),
            RuleScope::Global,
            "admin".to_string(),
        )
        .with_condition(condition)
        .with_action(action)
        .with_priority(80)
        .with_rationale("Test rationale".to_string());

        assert_eq!(rule.priority, 80);
        assert_eq!(rule.conditions.len(), 1);
        assert_eq!(rule.actions.len(), 1);
        assert_eq!(rule.rationale, "Test rationale");
    }

    #[test]
    fn test_exception_validity() {
        let exception = Exception::new(
            "exc-1".to_string(),
            "Test exception".to_string(),
            "admin".to_string(),
        );

        assert!(exception.is_valid());

        let past = Utc::now() - chrono::Duration::hours(1);
        let expired_exception = exception.clone().with_expiration(past);
        assert!(!expired_exception.is_valid());

        let future = Utc::now() + chrono::Duration::hours(1);
        let valid_exception = exception.with_expiration(future);
        assert!(valid_exception.is_valid());
    }

    #[test]
    fn test_evaluation_context() {
        let context = EvaluationContext::new(
            "generate".to_string(),
            "developer".to_string(),
            "project-1".to_string(),
        )
        .with_project("my-project".to_string())
        .with_metadata("key".to_string(), serde_json::json!("value"));

        assert_eq!(context.operation, "generate");
        assert_eq!(context.user, "developer");
        assert_eq!(context.project, Some("my-project".to_string()));
        assert_eq!(context.metadata.get("key").unwrap(), "value");
    }
}
