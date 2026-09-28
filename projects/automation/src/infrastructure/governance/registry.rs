//! Rule registry for managing and indexing rules
//!
//! This module provides the rule registry which maintains all rules,
//! provides efficient lookup, and detects conflicts.

use crate::infrastructure::governance::error::{GovernanceError, GovernanceResult};
use crate::infrastructure::governance::rule::*;
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use tokio::sync::RwLock;

/// Criteria for searching rules
#[derive(Debug, Clone)]
pub struct RuleCriteria {
    pub scope: Option<RuleScope>,
    pub enabled_only: bool,
    pub min_priority: Option<u32>,
    pub max_priority: Option<u32>,
}

impl Default for RuleCriteria {
    fn default() -> Self {
        Self {
            scope: None,
            enabled_only: true,
            min_priority: None,
            max_priority: None,
        }
    }
}

/// Index for efficient rule lookup
#[derive(Debug, Clone)]
struct RuleIndex {
    by_scope: HashMap<String, Vec<String>>,
    by_priority: BTreeMap<u32, Vec<String>>,
    by_enabled: HashMap<bool, Vec<String>>,
}

impl RuleIndex {
    fn new() -> Self {
        Self {
            by_scope: HashMap::new(),
            by_priority: BTreeMap::new(),
            by_enabled: HashMap::new(),
        }
    }

    fn add_rule(&mut self, rule: &Rule) {
        // Index by scope
        let scope_key = format!("{:?}", rule.scope);
        self.by_scope
            .entry(scope_key)
            .or_default()
            .push(rule.id.clone());

        // Index by priority
        self.by_priority
            .entry(rule.priority)
            .or_default()
            .push(rule.id.clone());

        // Index by enabled status
        self.by_enabled
            .entry(rule.enabled)
            .or_default()
            .push(rule.id.clone());
    }

    fn remove_rule(&mut self, rule: &Rule) {
        // Remove from scope index
        let scope_key = format!("{:?}", rule.scope);
        if let Some(rules) = self.by_scope.get_mut(&scope_key) {
            rules.retain(|id| id != &rule.id);
        }

        // Remove from priority index
        if let Some(rules) = self.by_priority.get_mut(&rule.priority) {
            rules.retain(|id| id != &rule.id);
        }

        // Remove from enabled index
        if let Some(rules) = self.by_enabled.get_mut(&rule.enabled) {
            rules.retain(|id| id != &rule.id);
        }
    }
}

/// Registry for managing workspace rules
pub struct RuleRegistry {
    rules: Arc<RwLock<HashMap<String, Rule>>>,
    index: Arc<RwLock<RuleIndex>>,
}

impl RuleRegistry {
    /// Create a new rule registry
    pub fn new() -> Self {
        Self {
            rules: Arc::new(RwLock::new(HashMap::new())),
            index: Arc::new(RwLock::new(RuleIndex::new())),
        }
    }

    /// Register a new rule
    pub async fn register_rule(&self, rule: Rule) -> GovernanceResult<()> {
        // Validate the rule
        self.validate_rule(&rule).await?;

        // Check for conflicts
        let conflicts = self.detect_conflicts(&rule).await?;
        if !conflicts.is_empty() {
            // Log conflicts but don't block registration
            // In production, this might require approval
        }

        // Add to registry
        let mut rules = self.rules.write().await;
        let mut index = self.index.write().await;

        rules.insert(rule.id.clone(), rule.clone());
        index.add_rule(&rule);

        Ok(())
    }

    /// Unregister a rule
    pub async fn unregister_rule(&self, rule_id: &str) -> GovernanceResult<()> {
        let mut rules = self.rules.write().await;
        let mut index = self.index.write().await;

        if let Some(rule) = rules.remove(rule_id) {
            index.remove_rule(&rule);
            Ok(())
        } else {
            Err(GovernanceError::RuleNotFound(rule_id.to_string()))
        }
    }

    /// Get a rule by ID
    pub async fn get_rule(&self, rule_id: &str) -> GovernanceResult<Option<Rule>> {
        let rules = self.rules.read().await;
        Ok(rules.get(rule_id).cloned())
    }

    /// List all rules matching criteria
    pub async fn list_rules(&self, criteria: RuleCriteria) -> GovernanceResult<Vec<Rule>> {
        let rules = self.rules.read().await;

        let mut result: Vec<Rule> = rules
            .values()
            .filter(|rule| {
                // Filter by scope
                if let Some(ref scope) = criteria.scope {
                    if rule.scope != *scope {
                        return false;
                    }
                }

                // Filter by enabled status
                if criteria.enabled_only && !rule.enabled {
                    return false;
                }

                // Filter by priority range
                if let Some(min) = criteria.min_priority {
                    if rule.priority < min {
                        return false;
                    }
                }

                if let Some(max) = criteria.max_priority {
                    if rule.priority > max {
                        return false;
                    }
                }

                true
            })
            .cloned()
            .collect();

        // Sort by priority (descending)
        result.sort_by_key(|b| std::cmp::Reverse(b.priority));

        Ok(result)
    }

    /// Find rules by scope
    pub async fn find_rules_by_scope(&self, scope: &RuleScope) -> GovernanceResult<Vec<Rule>> {
        let criteria = RuleCriteria {
            scope: Some(scope.clone()),
            enabled_only: true,
            ..Default::default()
        };

        self.list_rules(criteria).await
    }

    /// Validate a rule
    pub async fn validate_rule(&self, rule: &Rule) -> GovernanceResult<Vec<ValidationError>> {
        let mut errors = Vec::new();

        // Validate ID
        if rule.id.is_empty() {
            errors.push(ValidationError {
                field: "id".to_string(),
                message: "Rule ID cannot be empty".to_string(),
                severity: ValidationSeverity::Error,
            });
        }

        // Validate name
        if rule.name.is_empty() {
            errors.push(ValidationError {
                field: "name".to_string(),
                message: "Rule name cannot be empty".to_string(),
                severity: ValidationSeverity::Error,
            });
        }

        // Validate priority
        if rule.priority > 100 {
            errors.push(ValidationError {
                field: "priority".to_string(),
                message: "Priority must be between 0 and 100".to_string(),
                severity: ValidationSeverity::Error,
            });
        }

        // Validate conditions
        if rule.conditions.is_empty() {
            errors.push(ValidationError {
                field: "conditions".to_string(),
                message: "Rule must have at least one condition".to_string(),
                severity: ValidationSeverity::Warning,
            });
        }

        // Validate actions
        if rule.actions.is_empty() {
            errors.push(ValidationError {
                field: "actions".to_string(),
                message: "Rule must have at least one action".to_string(),
                severity: ValidationSeverity::Error,
            });
        }

        // Check for errors
        if errors
            .iter()
            .any(|e| e.severity == ValidationSeverity::Error)
        {
            return Err(GovernanceError::RuleValidationFailed(
                errors
                    .iter()
                    .map(|e| &e.message)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(", "),
            ));
        }

        Ok(errors)
    }

    /// Detect conflicts with existing rules
    pub async fn detect_conflicts(&self, rule: &Rule) -> GovernanceResult<Vec<RuleConflict>> {
        let rules = self.rules.read().await;
        let mut conflicts = Vec::new();

        for existing_rule in rules.values() {
            // Skip if same rule
            if existing_rule.id == rule.id {
                continue;
            }

            // Check for overlapping scopes
            if rule.scope == existing_rule.scope {
                // Check for overlapping conditions
                if self.conditions_overlap(&rule.conditions, &existing_rule.conditions) {
                    // Check for contradictory actions
                    if self.actions_contradict(&rule.actions, &existing_rule.actions) {
                        conflicts.push(RuleConflict {
                            rule_ids: vec![rule.id.clone(), existing_rule.id.clone()],
                            conflict_type: ConflictType::Contradictory,
                            description: format!(
                                "Rules {} and {} have contradictory actions",
                                rule.id, existing_rule.id
                            ),
                            severity: ConflictSeverity::Warning,
                        });
                    } else {
                        conflicts.push(RuleConflict {
                            rule_ids: vec![rule.id.clone(), existing_rule.id.clone()],
                            conflict_type: ConflictType::Overlapping,
                            description: format!(
                                "Rules {} and {} have overlapping conditions",
                                rule.id, existing_rule.id
                            ),
                            severity: ConflictSeverity::Info,
                        });
                    }
                }
            }
        }

        Ok(conflicts)
    }

    /// Check if two condition sets overlap
    fn conditions_overlap(&self, conds1: &[Condition], conds2: &[Condition]) -> bool {
        // Simple heuristic: if both have conditions on the same field, they might overlap
        let fields1: std::collections::HashSet<_> = conds1.iter().map(|c| &c.field).collect();
        let fields2: std::collections::HashSet<_> = conds2.iter().map(|c| &c.field).collect();

        !fields1.is_disjoint(&fields2)
    }

    /// Check if two action sets contradict
    fn actions_contradict(&self, actions1: &[Action], actions2: &[Action]) -> bool {
        // Check if one allows and the other denies
        let has_allow1 = actions1.iter().any(|a| a.action_type == ActionType::Allow);
        let has_deny1 = actions1.iter().any(|a| a.action_type == ActionType::Deny);

        let has_allow2 = actions2.iter().any(|a| a.action_type == ActionType::Allow);
        let has_deny2 = actions2.iter().any(|a| a.action_type == ActionType::Deny);

        (has_allow1 && has_deny2) || (has_deny1 && has_allow2)
    }

    /// Get all rules sorted by priority
    pub async fn get_all_rules_by_priority(&self) -> GovernanceResult<Vec<Rule>> {
        let rules = self.rules.read().await;
        let mut result: Vec<Rule> = rules.values().cloned().collect();
        result.sort_by_key(|b| std::cmp::Reverse(b.priority));
        Ok(result)
    }

    /// Count rules
    pub async fn count_rules(&self) -> GovernanceResult<usize> {
        let rules = self.rules.read().await;
        Ok(rules.len())
    }

    /// Clear all rules
    pub async fn clear_rules(&self) -> GovernanceResult<()> {
        let mut rules = self.rules.write().await;
        let mut index = self.index.write().await;

        rules.clear();
        *index = RuleIndex::new();

        Ok(())
    }
}

impl Default for RuleRegistry {
    fn default() -> Self {
        Self::new()
    }
}
