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

