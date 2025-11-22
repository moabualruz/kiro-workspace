#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strategy_from_str() {
        assert_eq!(
            ConflictResolutionStrategy::from_str("first_match"),
            Some(ConflictResolutionStrategy::FirstMatch)
        );
        assert_eq!(
            ConflictResolutionStrategy::from_str("deep_merge"),
            Some(ConflictResolutionStrategy::DeepMerge)
        );
        assert_eq!(
            ConflictResolutionStrategy::from_str("manual"),
            Some(ConflictResolutionStrategy::Manual)
        );
        assert_eq!(ConflictResolutionStrategy::from_str("invalid"), None);
    }

    #[test]
    fn test_conflict_resolution_rule() {
        let rule = ConflictResolutionRule::new(
            "json_files",
            ".json",
            ConflictResolutionStrategy::DeepMerge,
        );

        assert!(rule.matches("config.json"));
        assert!(!rule.matches("config.yaml"));
    }

    #[test]
    fn test_conflict_resolver_creation() {
        let resolver = ConflictResolver::new(ConflictResolutionStrategy::FirstMatch);
        assert_eq!(
            resolver.default_strategy,
            ConflictResolutionStrategy::FirstMatch
        );
    }

    #[test]
    fn test_resolve_single_template() {
        let resolver = ConflictResolver::new(ConflictResolutionStrategy::FirstMatch);
        let template = Template::new("test", "1.0.0", "content", "controller");

        let result = resolver.resolve("test.ts", vec![template.clone()]);
        assert!(result.is_ok());
        assert_eq!(result.unwrap().name, "test");
    }

    #[test]
    fn test_resolve_first_match_strategy() {
        let resolver = ConflictResolver::new(ConflictResolutionStrategy::FirstMatch);
        let template1 = Template::new("template1", "1.0.0", "content1", "controller");
        let template2 = Template::new("template2", "1.0.0", "content2", "controller");

        let result = resolver.resolve("test.ts", vec![template1, template2]);
        assert!(result.is_ok());
        assert_eq!(result.unwrap().name, "template1");
    }

    #[test]
    fn test_resolve_deep_merge_strategy() {
        let mut resolver = ConflictResolver::new(ConflictResolutionStrategy::DeepMerge);
        resolver.add_rule(ConflictResolutionRule::new(
            "all_files",
            "",
            ConflictResolutionStrategy::DeepMerge,
        ));

        let template1 = Template::new("template1", "1.0.0", "content1", "controller");
        let template2 = Template::new("template2", "1.0.0", "content2", "controller");

        let result = resolver.resolve("test.ts", vec![template1, template2]);
        assert!(result.is_ok());
        let merged = result.unwrap();
        assert!(merged.content.contains("content1"));
        assert!(merged.content.contains("content2"));
    }

    #[test]
    fn test_resolve_manual_strategy() {
        let mut resolver = ConflictResolver::new(ConflictResolutionStrategy::FirstMatch);
        resolver.add_rule(ConflictResolutionRule::new(
            "manual_files",
            ".manual",
            ConflictResolutionStrategy::Manual,
        ));

        let template1 = Template::new("template1", "1.0.0", "content1", "controller");
        let template2 = Template::new("template2", "1.0.0", "content2", "controller");

        let result = resolver.resolve("test.manual", vec![template1, template2]);
        assert!(result.is_err());
    }

    #[test]
    fn test_conflict_detection_no_conflict() {
        let template = Template::new("test", "1.0.0", "content", "controller");
        let result = ConflictDetector::detect_conflicts("test.ts", &[template]);
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[test]
    fn test_conflict_detection_with_conflict() {
        let template1 = Template::new("template1", "1.0.0", "content1", "controller");
        let template2 = Template::new("template2", "1.0.0", "content2", "controller");

        let result = ConflictDetector::detect_conflicts("test.ts", &[template1, template2]);
        assert!(result.is_ok());

        let conflict = result.unwrap().unwrap();
        assert_eq!(conflict.file_path, "test.ts");
        assert_eq!(conflict.conflict_count, 2);
    }

    #[test]
    fn test_merge_templates() {
        let resolver = ConflictResolver::new(ConflictResolutionStrategy::DeepMerge);
        let mut template1 = Template::new("template1", "1.0.0", "content1", "controller");
        template1.required_placeholders.push("name".to_string());

        let mut template2 = Template::new("template2", "1.0.0", "content2", "controller");
        template2.required_placeholders.push("email".to_string());

        let result = resolver.merge_templates(vec![template1, template2]);
        assert!(result.is_ok());

        let merged = result.unwrap();
        assert_eq!(merged.required_placeholders.len(), 2);
        assert!(merged.required_placeholders.contains(&"name".to_string()));
        assert!(merged.required_placeholders.contains(&"email".to_string()));
    }
}

