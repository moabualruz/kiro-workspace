//! Rule evaluation engine
//!
//! This module provides the rule evaluation engine which evaluates rules
//! against a given context and resolves conflicts.

use crate::governance::error::{GovernanceError, GovernanceResult};
use crate::governance::rule::*;
use crate::governance::registry::RuleRegistry;
use chrono::Utc;
use std::sync::Arc;

/// Rule evaluator for evaluating rules against contexts
pub struct RuleEvaluator {
    registry: Arc<RuleRegistry>,
}

impl RuleEvaluator {
    /// Create a new rule evaluator
    pub fn new(registry: Arc<RuleRegistry>) -> Self {
        Self { registry }
    }

    /// Evaluate all applicable rules for a context
    pub async fn evaluate(&self, context: &EvaluationContext) -> GovernanceResult<ResolvedResult> {
        // Get all applicable rules
        let all_rules = self.registry.get_all_rules_by_priority().await?;

        // Filter to applicable rules
        let mut applicable_rules = Vec::new();
        let mut evaluation_results = Vec::new();

        for rule in all_rules {
            if !rule.is_applicable() {
                continue;
            }

            // Check if rule applies to this context
            if self.rule_applies_to_context(&rule, context) {
                // Evaluate conditions
                if let Some(action) = self.evaluate_conditions(&rule, context).await? {
                    applicable_rules.push(rule.id.clone());
                    evaluation_results.push(EvaluationResult {
                        rule_id: rule.id.clone(),
                        matched: true,
                        action: Some(action),
                        timestamp: Utc::now(),
                        priority: rule.priority,
                    });
                }
            }
        }

        // Resolve conflicts and determine final action
        let final_action = self.resolve_conflicts(&evaluation_results).await?;

        Ok(ResolvedResult {
            final_action,
            applied_rules: applicable_rules,
            conflicts: Vec::new(),
            timestamp: Utc::now(),
        })
    }

    /// Check if a rule applies to the given context
    fn rule_applies_to_context(&self, rule: &Rule, context: &EvaluationContext) -> bool {
        match &rule.scope {
            RuleScope::Global => true,
            RuleScope::Workspace => true,
            RuleScope::Project(project_id) => {
                context.project.as_ref().map(|p| p == project_id).unwrap_or(false)
            }
            RuleScope::Operation(op) => context.operation == *op,
            RuleScope::Resource(resource_type) => context.resource.starts_with(resource_type),
        }
    }

    /// Evaluate rule conditions against context
    async fn evaluate_conditions(
        &self,
        rule: &Rule,
        context: &EvaluationContext,
    ) -> GovernanceResult<Option<Action>> {
        // All conditions must match (AND logic)
        for condition in &rule.conditions {
            if !self.evaluate_condition(condition, context)? {
                return Ok(None);
            }
        }

        // All conditions matched, return first action
        Ok(rule.actions.first().cloned())
    }

    /// Evaluate a single condition
    fn evaluate_condition(
        &self,
        condition: &Condition,
        context: &EvaluationContext,
    ) -> GovernanceResult<bool> {
        let value = self.get_context_value(&condition.field, context)?;

        match &condition.operator {
            ConditionOperator::Equals => Ok(value == condition.value),
            ConditionOperator::NotEquals => Ok(value != condition.value),
            ConditionOperator::GreaterThan => {
                let val_num = value.as_i64().ok_or_else(|| {
                    GovernanceError::EvaluationError(
                        "Value is not a number".to_string(),
                    )
                })?;
                let cond_num = condition.value.as_i64().ok_or_else(|| {
                    GovernanceError::EvaluationError(
                        "Condition value is not a number".to_string(),
                    )
                })?;
                Ok(val_num > cond_num)
            }
            ConditionOperator::LessThan => {
                let val_num = value.as_i64().ok_or_else(|| {
                    GovernanceError::EvaluationError(
                        "Value is not a number".to_string(),
                    )
                })?;
                let cond_num = condition.value.as_i64().ok_or_else(|| {
                    GovernanceError::EvaluationError(
                        "Condition value is not a number".to_string(),
                    )
                })?;
                Ok(val_num < cond_num)
            }
            ConditionOperator::GreaterThanOrEqual => {
                let val_num = value.as_i64().ok_or_else(|| {
                    GovernanceError::EvaluationError(
                        "Value is not a number".to_string(),
                    )
                })?;
                let cond_num = condition.value.as_i64().ok_or_else(|| {
                    GovernanceError::EvaluationError(
                        "Condition value is not a number".to_string(),
                    )
                })?;
                Ok(val_num >= cond_num)
            }
            ConditionOperator::LessThanOrEqual => {
                let val_num = value.as_i64().ok_or_else(|| {
                    GovernanceError::EvaluationError(
                        "Value is not a number".to_string(),
                    )
                })?;
                let cond_num = condition.value.as_i64().ok_or_else(|| {
                    GovernanceError::EvaluationError(
                        "Condition value is not a number".to_string(),
                    )
                })?;
                Ok(val_num <= cond_num)
            }
            ConditionOperator::In => {
                let arr = condition.value.as_array().ok_or_else(|| {
                    GovernanceError::EvaluationError(
                        "Condition value is not an array".to_string(),
                    )
                })?;
                Ok(arr.contains(&value))
            }
            ConditionOperator::NotIn => {
                let arr = condition.value.as_array().ok_or_else(|| {
                    GovernanceError::EvaluationError(
                        "Condition value is not an array".to_string(),
                    )
                })?;
                Ok(!arr.contains(&value))
            }
            ConditionOperator::Matches => {
                let pattern = condition.value.as_str().ok_or_else(|| {
                    GovernanceError::EvaluationError(
                        "Condition value is not a string".to_string(),
                    )
                })?;
                let val_str = value.as_str().ok_or_else(|| {
                    GovernanceError::EvaluationError(
                        "Value is not a string".to_string(),
                    )
                })?;
                let regex = regex::Regex::new(pattern).map_err(|e| {
                    GovernanceError::EvaluationError(format!("Invalid regex: {}", e))
                })?;
                Ok(regex.is_match(val_str))
            }
            ConditionOperator::Contains => {
                let val_str = value.as_str().ok_or_else(|| {
                    GovernanceError::EvaluationError(
                        "Value is not a string".to_string(),
                    )
                })?;
                let cond_str = condition.value.as_str().ok_or_else(|| {
                    GovernanceError::EvaluationError(
                        "Condition value is not a string".to_string(),
                    )
                })?;
                Ok(val_str.contains(cond_str))
            }
            ConditionOperator::StartsWith => {
                let val_str = value.as_str().ok_or_else(|| {
                    GovernanceError::EvaluationError(
                        "Value is not a string".to_string(),
                    )
                })?;
                let cond_str = condition.value.as_str().ok_or_else(|| {
                    GovernanceError::EvaluationError(
                        "Condition value is not a string".to_string(),
                    )
                })?;
                Ok(val_str.starts_with(cond_str))
            }
            ConditionOperator::EndsWith => {
                let val_str = value.as_str().ok_or_else(|| {
                    GovernanceError::EvaluationError(
                        "Value is not a string".to_string(),
                    )
                })?;
                let cond_str = condition.value.as_str().ok_or_else(|| {
                    GovernanceError::EvaluationError(
                        "Condition value is not a string".to_string(),
                    )
                })?;
                Ok(val_str.ends_with(cond_str))
            }
        }
    }

    /// Get a value from the evaluation context
    fn get_context_value(
        &self,
        field: &str,
        context: &EvaluationContext,
    ) -> GovernanceResult<serde_json::Value> {
        match field {
            "operation" => Ok(serde_json::json!(context.operation)),
            "user" => Ok(serde_json::json!(context.user)),
            "resource" => Ok(serde_json::json!(context.resource)),
            "project" => Ok(serde_json::json!(context.project)),
            _ => {
                // Try to get from metadata
                context
                    .metadata
                    .get(field)
                    .cloned()
                    .ok_or_else(|| {
                        GovernanceError::EvaluationError(format!("Unknown field: {}", field))
                    })
            }
        }
    }

    /// Resolve conflicts between multiple evaluation results
    async fn resolve_conflicts(
        &self,
        results: &[EvaluationResult],
    ) -> GovernanceResult<Action> {
        if results.is_empty() {
            // No rules matched, default to allow
            return Ok(Action::new(ActionType::Allow));
        }

        if results.len() == 1 {
            // Only one rule matched
            return Ok(results[0].action.clone().unwrap_or_else(|| {
                Action::new(ActionType::Allow)
            }));
        }

        // Multiple rules matched, use priority-based resolution
        // Sort by priority (descending)
        let mut sorted = results.to_vec();
        sorted.sort_by(|a, b| b.priority.cmp(&a.priority));

        // Check for contradictions
        let has_allow = sorted.iter().any(|r| {
            r.action
                .as_ref()
                .map(|a| a.action_type == ActionType::Allow)
                .unwrap_or(false)
        });
        let has_deny = sorted.iter().any(|r| {
            r.action
                .as_ref()
                .map(|a| a.action_type == ActionType::Deny)
                .unwrap_or(false)
        });

        if has_allow && has_deny {
            // Deny takes precedence
            return Ok(Action::new(ActionType::Deny));
        }

        // Return action from highest priority rule
        Ok(sorted[0].action.clone().unwrap_or_else(|| {
            Action::new(ActionType::Allow)
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_evaluate_simple_rule() {
        let registry = Arc::new(RuleRegistry::new());
        let evaluator = RuleEvaluator::new(registry.clone());

        let rule = Rule::new(
            "rule-1".to_string(),
            "Allow Generation".to_string(),
            "Allow generation operations".to_string(),
            RuleScope::Global,
            "admin".to_string(),
        )
        .with_condition(Condition::new(
            "operation".to_string(),
            ConditionOperator::Equals,
            serde_json::json!("generate"),
        ))
        .with_action(Action::new(ActionType::Allow));

        registry.register_rule(rule).await.unwrap();

        let context = EvaluationContext::new(
            "generate".to_string(),
            "developer".to_string(),
            "project-1".to_string(),
        );

        let result = evaluator.evaluate(&context).await.unwrap();
        assert_eq!(result.final_action.action_type, ActionType::Allow);
        assert_eq!(result.applied_rules.len(), 1);
    }

    #[tokio::test]
    async fn test_evaluate_no_matching_rules() {
        let registry = Arc::new(RuleRegistry::new());
        let evaluator = RuleEvaluator::new(registry.clone());

        let rule = Rule::new(
            "rule-1".to_string(),
            "Allow Generation".to_string(),
            "Allow generation operations".to_string(),
            RuleScope::Global,
            "admin".to_string(),
        )
        .with_condition(Condition::new(
            "operation".to_string(),
            ConditionOperator::Equals,
            serde_json::json!("generate"),
        ))
        .with_action(Action::new(ActionType::Allow));

        registry.register_rule(rule).await.unwrap();

        let context = EvaluationContext::new(
            "validate".to_string(),
            "developer".to_string(),
            "project-1".to_string(),
        );

        let result = evaluator.evaluate(&context).await.unwrap();
        // Default to allow when no rules match
        assert_eq!(result.final_action.action_type, ActionType::Allow);
        assert_eq!(result.applied_rules.len(), 0);
    }

    #[tokio::test]
    async fn test_priority_resolution() {
        let registry = Arc::new(RuleRegistry::new());
        let evaluator = RuleEvaluator::new(registry.clone());

        let rule1 = Rule::new(
            "rule-1".to_string(),
            "Low Priority Allow".to_string(),
            "Low priority allow".to_string(),
            RuleScope::Global,
            "admin".to_string(),
        )
        .with_priority(10)
        .with_condition(Condition::new(
            "operation".to_string(),
            ConditionOperator::Equals,
            serde_json::json!("generate"),
        ))
        .with_action(Action::new(ActionType::Allow));

        let rule2 = Rule::new(
            "rule-2".to_string(),
            "High Priority Deny".to_string(),
            "High priority deny".to_string(),
            RuleScope::Global,
            "admin".to_string(),
        )
        .with_priority(90)
        .with_condition(Condition::new(
            "operation".to_string(),
            ConditionOperator::Equals,
            serde_json::json!("generate"),
        ))
        .with_action(Action::new(ActionType::Deny));

        registry.register_rule(rule1).await.unwrap();
        registry.register_rule(rule2).await.unwrap();

        let context = EvaluationContext::new(
            "generate".to_string(),
            "developer".to_string(),
            "project-1".to_string(),
        );

        let result = evaluator.evaluate(&context).await.unwrap();
        // Deny takes precedence
        assert_eq!(result.final_action.action_type, ActionType::Deny);
    }

    #[tokio::test]
    async fn test_project_scope_rule() {
        let registry = Arc::new(RuleRegistry::new());
        let evaluator = RuleEvaluator::new(registry.clone());

        let rule = Rule::new(
            "rule-1".to_string(),
            "Project-Specific Rule".to_string(),
            "Only applies to my-project".to_string(),
            RuleScope::Project("my-project".to_string()),
            "admin".to_string(),
        )
        .with_condition(Condition::new(
            "operation".to_string(),
            ConditionOperator::Equals,
            serde_json::json!("generate"),
        ))
        .with_action(Action::new(ActionType::Deny));

        registry.register_rule(rule).await.unwrap();

        // Should apply to my-project
        let context1 = EvaluationContext::new(
            "generate".to_string(),
            "developer".to_string(),
            "project-1".to_string(),
        )
        .with_project("my-project".to_string());

        let result1 = evaluator.evaluate(&context1).await.unwrap();
        assert_eq!(result1.final_action.action_type, ActionType::Deny);

        // Should not apply to other-project
        let context2 = EvaluationContext::new(
            "generate".to_string(),
            "developer".to_string(),
            "project-1".to_string(),
        )
        .with_project("other-project".to_string());

        let result2 = evaluator.evaluate(&context2).await.unwrap();
        assert_eq!(result2.final_action.action_type, ActionType::Allow);
    }
}
