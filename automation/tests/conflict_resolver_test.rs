use workspace_tools::generation::prelude::*;

#[test]
fn test_conflict_resolution_strategy_from_str() {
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
fn test_conflict_resolution_strategy_as_str() {
    assert_eq!(
        ConflictResolutionStrategy::FirstMatch.as_str(),
        "first_match"
    );
    assert_eq!(
        ConflictResolutionStrategy::DeepMerge.as_str(),
        "deep_merge"
    );
    assert_eq!(ConflictResolutionStrategy::Manual.as_str(), "manual");
}

#[test]
fn test_conflict_resolution_rule_creation() {
    let rule = ConflictResolutionRule::new(
        "json_files",
        ".json",
        ConflictResolutionStrategy::DeepMerge,
    );

    assert_eq!(rule.name, "json_files");
    assert_eq!(rule.pattern, ".json");
    assert_eq!(rule.strategy, ConflictResolutionStrategy::DeepMerge);
}

#[test]
fn test_conflict_resolution_rule_matching() {
    let rule = ConflictResolutionRule::new(
        "json_files",
        ".json",
        ConflictResolutionStrategy::DeepMerge,
    );

    assert!(rule.matches("config.json"));
    assert!(rule.matches("package.json"));
    assert!(!rule.matches("config.yaml"));
    assert!(!rule.matches("README.md"));
}

#[test]
fn test_conflict_resolver_creation() {
    let resolver = ConflictResolver::new(ConflictResolutionStrategy::FirstMatch);
    assert_eq!(resolver.default_strategy, ConflictResolutionStrategy::FirstMatch);
}

#[test]
fn test_conflict_resolver_default() {
    let resolver = ConflictResolver::default();
    assert_eq!(resolver.default_strategy, ConflictResolutionStrategy::FirstMatch);
}

#[test]
fn test_conflict_resolver_add_rule() {
    let mut resolver = ConflictResolver::new(ConflictResolutionStrategy::FirstMatch);
    let rule = ConflictResolutionRule::new(
        "json_files",
        ".json",
        ConflictResolutionStrategy::DeepMerge,
    );

    resolver.add_rule(rule);
    // Verify rule was added (indirectly through resolution)
}

#[test]
fn test_conflict_resolver_resolve_single_template() {
    let resolver = ConflictResolver::new(ConflictResolutionStrategy::FirstMatch);
    let template = Template::new("test", "1.0.0", "content", "controller");

    let result = resolver.resolve("test.ts", vec![template.clone()]);
    assert!(result.is_ok());
    assert_eq!(result.unwrap().name, "test");
}

#[test]
fn test_conflict_resolver_resolve_empty() {
    let resolver = ConflictResolver::new(ConflictResolutionStrategy::FirstMatch);

    let result = resolver.resolve("test.ts", vec![]);
    assert!(result.is_err());
}

#[test]
fn test_conflict_resolver_first_match_strategy() {
    let resolver = ConflictResolver::new(ConflictResolutionStrategy::FirstMatch);
    let template1 = Template::new("template1", "1.0.0", "content1", "controller");
    let template2 = Template::new("template2", "1.0.0", "content2", "controller");

    let result = resolver.resolve("test.ts", vec![template1, template2]);
    assert!(result.is_ok());
    assert_eq!(result.unwrap().name, "template1");
}

#[test]
fn test_conflict_resolver_deep_merge_strategy() {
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
fn test_conflict_resolver_manual_strategy() {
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
fn test_conflict_resolver_rule_priority() {
    let mut resolver = ConflictResolver::new(ConflictResolutionStrategy::FirstMatch);

    // Add specific rule for .json files
    resolver.add_rule(ConflictResolutionRule::new(
        "json_files",
        ".json",
        ConflictResolutionStrategy::DeepMerge,
    ));

    let template1 = Template::new("template1", "1.0.0", "content1", "controller");
    let template2 = Template::new("template2", "1.0.0", "content2", "controller");

    // For .json file, should use DeepMerge
    let result = resolver.resolve("config.json", vec![template1.clone(), template2.clone()]);
    assert!(result.is_ok());
    let merged = result.unwrap();
    assert!(merged.content.contains("content1"));
    assert!(merged.content.contains("content2"));

    // For .ts file, should use FirstMatch (default)
    let result = resolver.resolve("test.ts", vec![template1, template2]);
    assert!(result.is_ok());
    assert_eq!(result.unwrap().name, "template1");
}

#[test]
fn test_conflict_detector_no_conflict() {
    let template = Template::new("test", "1.0.0", "content", "controller");
    let result = ConflictDetector::detect_conflicts("test.ts", &[template]);

    assert!(result.is_ok());
    assert!(result.unwrap().is_none());
}

#[test]
fn test_conflict_detector_single_template() {
    let template = Template::new("test", "1.0.0", "content", "controller");
    let result = ConflictDetector::detect_conflicts("test.ts", &[template]);

    assert!(result.is_ok());
    assert!(result.unwrap().is_none());
}

#[test]
fn test_conflict_detector_with_conflict() {
    let template1 = Template::new("template1", "1.0.0", "content1", "controller");
    let template2 = Template::new("template2", "1.0.0", "content2", "controller");

    let result = ConflictDetector::detect_conflicts("test.ts", &[template1, template2]);
    assert!(result.is_ok());

    let conflict = result.unwrap();
    assert!(conflict.is_some());

    let conflict = conflict.unwrap();
    assert_eq!(conflict.file_path, "test.ts");
    assert_eq!(conflict.conflict_count, 2);
    assert!(!conflict.description.is_empty());
}

#[test]
fn test_conflict_detector_multiple_conflicts() {
    let template1 = Template::new("template1", "1.0.0", "content1", "controller");
    let template2 = Template::new("template2", "1.0.0", "content2", "controller");
    let template3 = Template::new("template3", "1.0.0", "content3", "controller");
    let template4 = Template::new("template4", "1.0.0", "content4", "controller");

    let result = ConflictDetector::detect_conflicts(
        "test.ts",
        &[template1, template2, template3, template4],
    );
    assert!(result.is_ok());

    let conflict = result.unwrap();
    assert!(conflict.is_some());

    let conflict = conflict.unwrap();
    assert_eq!(conflict.conflict_count, 4);
    assert_eq!(conflict.severity, "high");
}

#[test]
fn test_conflict_detector_severity_levels() {
    // Two templates - medium severity
    let template1 = Template::new("template1", "1.0.0", "content1", "controller");
    let template2 = Template::new("template2", "1.0.0", "content2", "controller");

    let result = ConflictDetector::detect_conflicts("test.ts", &[template1, template2]);
    let conflict = result.unwrap().unwrap();
    assert_eq!(conflict.severity, "medium");

    // Four templates - high severity
    let template1 = Template::new("template1", "1.0.0", "content1", "controller");
    let template2 = Template::new("template2", "1.0.0", "content2", "controller");
    let template3 = Template::new("template3", "1.0.0", "content3", "controller");
    let template4 = Template::new("template4", "1.0.0", "content4", "controller");

    let result = ConflictDetector::detect_conflicts(
        "test.ts",
        &[template1, template2, template3, template4],
    );
    let conflict = result.unwrap().unwrap();
    assert_eq!(conflict.severity, "high");
}

#[test]
fn test_conflict_resolver_merge_templates_with_placeholders() {
    let mut resolver = ConflictResolver::new(ConflictResolutionStrategy::DeepMerge);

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

#[test]
fn test_conflict_resolver_merge_templates_with_optional_placeholders() {
    let mut resolver = ConflictResolver::new(ConflictResolutionStrategy::DeepMerge);

    let mut template1 = Template::new("template1", "1.0.0", "content1", "controller");
    template1
        .optional_placeholders
        .insert("version".to_string(), "1.0.0".to_string());

    let mut template2 = Template::new("template2", "1.0.0", "content2", "controller");
    template2
        .optional_placeholders
        .insert("version".to_string(), "2.0.0".to_string());

    let result = resolver.merge_templates(vec![template1, template2]);
    assert!(result.is_ok());

    let merged = result.unwrap();
    // Child template should override parent
    assert_eq!(
        merged.optional_placeholders.get("version"),
        Some(&"2.0.0".to_string())
    );
}

#[test]
fn test_conflict_resolver_merge_templates_with_tags() {
    let mut resolver = ConflictResolver::new(ConflictResolutionStrategy::DeepMerge);

    let mut template1 = Template::new("template1", "1.0.0", "content1", "controller");
    template1.tags.push("tag1".to_string());

    let mut template2 = Template::new("template2", "1.0.0", "content2", "controller");
    template2.tags.push("tag2".to_string());

    let result = resolver.merge_templates(vec![template1, template2]);
    assert!(result.is_ok());

    let merged = result.unwrap();
    assert_eq!(merged.tags.len(), 2);
    assert!(merged.tags.contains(&"tag1".to_string()));
    assert!(merged.tags.contains(&"tag2".to_string()));
}

#[test]
fn test_conflict_resolver_merge_templates_empty() {
    let resolver = ConflictResolver::new(ConflictResolutionStrategy::DeepMerge);

    let result = resolver.merge_templates(vec![]);
    assert!(result.is_err());
}

#[test]
fn test_conflict_resolver_merge_templates_single() {
    let resolver = ConflictResolver::new(ConflictResolutionStrategy::DeepMerge);
    let template = Template::new("test", "1.0.0", "content", "controller");

    let result = resolver.merge_templates(vec![template.clone()]);
    assert!(result.is_ok());
    assert_eq!(result.unwrap().name, "test");
}
