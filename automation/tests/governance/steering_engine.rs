#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn create_test_rule(id: &str, title: &str) -> SteeringRule {
        SteeringRule {
            id: id.to_string(),
            title: title.to_string(),
            description: "Test rule".to_string(),
            version: "1.0.0".to_string(),
            content: "# Test Content".to_string(),
            inclusion: InclusionStrategy::Always,
            metadata: std::collections::HashMap::new(),
            references: vec![],
            deprecated: false,
            deprecation_date: None,
            migration_path: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            created_by: "test".to_string(),
            rationale: "Test rationale".to_string(),
        }
    }

    #[test]
    fn test_merge_rules() {
        let loader = Arc::new(SteeringRuleLoader::new(PathBuf::from("/tmp")));
        let engine = SteeringRuleEngine::new(loader);

        let rules = vec![
            create_test_rule("rule1", "Rule 1"),
            create_test_rule("rule2", "Rule 2"),
        ];

        let merged = engine.merge_rules(&rules).unwrap();
        assert!(merged.content.contains("Rule 1"));
        assert!(merged.content.contains("Rule 2"));
        assert_eq!(merged.sections.len(), 2);
    }

    #[test]
    fn test_format_for_ai() {
        let loader = Arc::new(SteeringRuleLoader::new(PathBuf::from("/tmp")));
        let engine = SteeringRuleEngine::new(loader);

        let rules = vec![create_test_rule("rule1", "Test Rule")];

        let formatted = engine.format_for_ai(&rules).unwrap();
        assert!(formatted.contains("# Steering Rules"));
        assert!(formatted.contains("Test Rule"));
    }

    #[test]
    fn test_validate_rules() {
        let loader = Arc::new(SteeringRuleLoader::new(PathBuf::from("/tmp")));
        let engine = SteeringRuleEngine::new(loader);

        let mut rule = create_test_rule("rule1", "Test Rule");
        rule.version = "invalid".to_string();

        let errors = engine.validate_rules(&[rule]).unwrap();
        assert!(!errors.is_empty());
    }

    #[test]
    fn test_is_valid_semver() {
        let loader = Arc::new(SteeringRuleLoader::new(PathBuf::from("/tmp")));
        let engine = SteeringRuleEngine::new(loader);

        assert!(engine.is_valid_semver("1.0.0"));
        assert!(engine.is_valid_semver("2.3.4"));
        assert!(!engine.is_valid_semver("1.0"));
        assert!(!engine.is_valid_semver("1.0.0.0"));
        assert!(!engine.is_valid_semver("invalid"));
    }

    #[test]
    fn test_detect_conflicts() {
        let loader = Arc::new(SteeringRuleLoader::new(PathBuf::from("/tmp")));
        let engine = SteeringRuleEngine::new(loader);

        let rule1 = create_test_rule("rule1", "Rule 1");
        let mut rule2 = create_test_rule("rule2", "Rule 2");
        rule2.deprecated = true;

        let conflicts = engine.detect_conflicts(&[rule1, rule2]).unwrap();
        assert!(!conflicts.is_empty());
    }
}

