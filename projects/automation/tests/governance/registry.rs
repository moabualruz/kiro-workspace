#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_register_rule() {
        let registry = RuleRegistry::new();

        let rule = Rule::new(
            "rule-1".to_string(),
            "Test Rule".to_string(),
            "A test rule".to_string(),
            RuleScope::Global,
            "admin".to_string(),
        )
        .with_action(Action::new(ActionType::Allow))
        .with_condition(Condition::new(
            "operation".to_string(),
            ConditionOperator::Equals,
            serde_json::json!("generate"),
        ));

        assert!(registry.register_rule(rule.clone()).await.is_ok());
        assert_eq!(registry.count_rules().await.unwrap(), 1);

        let retrieved = registry.get_rule("rule-1").await.unwrap();
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().id, "rule-1");
    }

    #[tokio::test]
    async fn test_unregister_rule() {
        let registry = RuleRegistry::new();

        let rule = Rule::new(
            "rule-1".to_string(),
            "Test Rule".to_string(),
            "A test rule".to_string(),
            RuleScope::Global,
            "admin".to_string(),
        )
        .with_action(Action::new(ActionType::Allow));

        registry.register_rule(rule).await.unwrap();
        assert_eq!(registry.count_rules().await.unwrap(), 1);

        registry.unregister_rule("rule-1").await.unwrap();
        assert_eq!(registry.count_rules().await.unwrap(), 0);
    }

    #[tokio::test]
    async fn test_list_rules_by_scope() {
        let registry = RuleRegistry::new();

        let rule1 = Rule::new(
            "rule-1".to_string(),
            "Global Rule".to_string(),
            "A global rule".to_string(),
            RuleScope::Global,
            "admin".to_string(),
        )
        .with_action(Action::new(ActionType::Allow));

        let rule2 = Rule::new(
            "rule-2".to_string(),
            "Project Rule".to_string(),
            "A project rule".to_string(),
            RuleScope::Project("my-project".to_string()),
            "admin".to_string(),
        )
        .with_action(Action::new(ActionType::Allow));

        registry.register_rule(rule1).await.unwrap();
        registry.register_rule(rule2).await.unwrap();

        let global_rules = registry
            .find_rules_by_scope(&RuleScope::Global)
            .await
            .unwrap();
        assert_eq!(global_rules.len(), 1);
        assert_eq!(global_rules[0].id, "rule-1");
    }

    #[tokio::test]
    async fn test_priority_sorting() {
        let registry = RuleRegistry::new();

        let rule1 = Rule::new(
            "rule-1".to_string(),
            "Low Priority".to_string(),
            "Low priority rule".to_string(),
            RuleScope::Global,
            "admin".to_string(),
        )
        .with_priority(10)
        .with_action(Action::new(ActionType::Allow));

        let rule2 = Rule::new(
            "rule-2".to_string(),
            "High Priority".to_string(),
            "High priority rule".to_string(),
            RuleScope::Global,
            "admin".to_string(),
        )
        .with_priority(90)
        .with_action(Action::new(ActionType::Allow));

        registry.register_rule(rule1).await.unwrap();
        registry.register_rule(rule2).await.unwrap();

        let rules = registry.get_all_rules_by_priority().await.unwrap();
        assert_eq!(rules[0].id, "rule-2"); // Higher priority first
        assert_eq!(rules[1].id, "rule-1");
    }

    #[tokio::test]
    async fn test_validate_rule() {
        let registry = RuleRegistry::new();

        // Invalid rule (no actions)
        let invalid_rule = Rule::new(
            "rule-1".to_string(),
            "Invalid Rule".to_string(),
            "An invalid rule".to_string(),
            RuleScope::Global,
            "admin".to_string(),
        );

        let result = registry.validate_rule(&invalid_rule).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_detect_conflicts() {
        let registry = RuleRegistry::new();

        let rule1 = Rule::new(
            "rule-1".to_string(),
            "Allow Rule".to_string(),
            "Allows generation".to_string(),
            RuleScope::Global,
            "admin".to_string(),
        )
        .with_condition(Condition::new(
            "operation".to_string(),
            ConditionOperator::Equals,
            serde_json::json!("generate"),
        ))
        .with_action(Action::new(ActionType::Allow));

        let rule2 = Rule::new(
            "rule-2".to_string(),
            "Deny Rule".to_string(),
            "Denies generation".to_string(),
            RuleScope::Global,
            "admin".to_string(),
        )
        .with_condition(Condition::new(
            "operation".to_string(),
            ConditionOperator::Equals,
            serde_json::json!("generate"),
        ))
        .with_action(Action::new(ActionType::Deny));

        registry.register_rule(rule1).await.unwrap();

        let conflicts = registry.detect_conflicts(&rule2).await.unwrap();
        assert!(!conflicts.is_empty());
    }
}

