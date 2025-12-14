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

