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

