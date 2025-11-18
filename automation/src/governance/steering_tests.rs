//! Comprehensive tests for the steering rule system

#[cfg(test)]
mod tests {
    use crate::governance::steering::*;
    use crate::governance::steering_engine::SteeringRuleEngine;
    use crate::governance::steering_loader::SteeringRuleLoader;
    use chrono::Utc;
    use std::path::PathBuf;
    use std::sync::Arc;

    fn create_test_rule(id: &str, title: &str, inclusion: InclusionStrategy) -> SteeringRule {
        SteeringRule {
            id: id.to_string(),
            title: title.to_string(),
            description: format!("Test rule: {}", title),
            version: "1.0.0".to_string(),
            content: format!("# {}\n\nThis is test content for {}", title, title),
            inclusion,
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
    fn test_steering_rule_creation() {
        let rule = create_test_rule("test-1", "Test Rule", InclusionStrategy::Always);

        assert_eq!(rule.id, "test-1");
        assert_eq!(rule.title, "Test Rule");
        assert_eq!(rule.version, "1.0.0");
        assert!(!rule.deprecated);
        assert_eq!(rule.inclusion, InclusionStrategy::Always);
    }

    #[test]
    fn test_inclusion_strategy_always() {
        let strategy = InclusionStrategy::Always;
        assert_eq!(strategy, InclusionStrategy::Always);
    }

    #[test]
    fn test_inclusion_strategy_file_match() {
        let strategy = InclusionStrategy::FileMatch("*.ts".to_string());

        match strategy {
            InclusionStrategy::FileMatch(pattern) => {
                assert_eq!(pattern, "*.ts");
            }
            _ => panic!("Expected FileMatch"),
        }
    }

    #[test]
    fn test_inclusion_strategy_language() {
        let strategy = InclusionStrategy::Language("typescript".to_string());

        match strategy {
            InclusionStrategy::Language(lang) => {
                assert_eq!(lang, "typescript");
            }
            _ => panic!("Expected Language"),
        }
    }

    #[test]
    fn test_inclusion_strategy_framework() {
        let strategy = InclusionStrategy::Framework("nestjs".to_string());

        match strategy {
            InclusionStrategy::Framework(fw) => {
                assert_eq!(fw, "nestjs");
            }
            _ => panic!("Expected Framework"),
        }
    }

    #[test]
    fn test_inclusion_strategy_phase() {
        let strategy = InclusionStrategy::Phase("generation".to_string());

        match strategy {
            InclusionStrategy::Phase(phase) => {
                assert_eq!(phase, "generation");
            }
            _ => panic!("Expected Phase"),
        }
    }

    #[test]
    fn test_inclusion_strategy_operation() {
        let strategy = InclusionStrategy::Operation("create_entity".to_string());

        match strategy {
            InclusionStrategy::Operation(op) => {
                assert_eq!(op, "create_entity");
            }
            _ => panic!("Expected Operation"),
        }
    }

    #[test]
    fn test_inclusion_strategy_manual() {
        let strategy = InclusionStrategy::Manual;
        assert_eq!(strategy, InclusionStrategy::Manual);
    }

    #[test]
    fn test_steering_rule_context_creation() {
        let context = SteeringRuleContext {
            project: Some("my-project".to_string()),
            language: Some("typescript".to_string()),
            framework: Some("nestjs".to_string()),
            phase: Some("generation".to_string()),
            operation: Some("create_entity".to_string()),
            file_path: Some("src/entities/user.ts".to_string()),
            metadata: std::collections::HashMap::new(),
        };

        assert_eq!(context.project, Some("my-project".to_string()));
        assert_eq!(context.language, Some("typescript".to_string()));
        assert_eq!(context.framework, Some("nestjs".to_string()));
        assert_eq!(context.phase, Some("generation".to_string()));
        assert_eq!(context.operation, Some("create_entity".to_string()));
        assert_eq!(context.file_path, Some("src/entities/user.ts".to_string()));
    }

    #[test]
    fn test_applied_steering_rules_creation() {
        let rules = vec![
            create_test_rule("rule-1", "Rule 1", InclusionStrategy::Always),
            create_test_rule("rule-2", "Rule 2", InclusionStrategy::Always),
        ];

        let applied = AppliedSteeringRules {
            rules: rules.clone(),
            merged_content: "# Merged Content".to_string(),
            precedence_order: vec!["rule-1".to_string(), "rule-2".to_string()],
            conflicts: vec![],
            timestamp: Utc::now(),
        };

        assert_eq!(applied.rules.len(), 2);
        assert_eq!(applied.precedence_order.len(), 2);
        assert!(applied.conflicts.is_empty());
    }

    #[test]
    fn test_steering_rule_conflict_creation() {
        let conflict = SteeringRuleConflict {
            rule_ids: vec!["rule-1".to_string(), "rule-2".to_string()],
            conflict_type: SteeringRuleConflictType::Overlapping,
            description: "Rules overlap".to_string(),
            severity: SteeringRuleConflictSeverity::Warning,
        };

        assert_eq!(conflict.rule_ids.len(), 2);
        assert_eq!(
            conflict.conflict_type,
            SteeringRuleConflictType::Overlapping
        );
        assert_eq!(conflict.severity, SteeringRuleConflictSeverity::Warning);
    }

    #[test]
    fn test_merged_steering_rules_creation() {
        let sections = vec![SteeringRuleSection {
            title: "Section 1".to_string(),
            content: "Content 1".to_string(),
            source_rules: vec!["rule-1".to_string()],
        }];

        let merged = MergedSteeringRules {
            content: "# Merged".to_string(),
            sections,
            metadata: std::collections::HashMap::new(),
        };

        assert_eq!(merged.sections.len(), 1);
        assert_eq!(merged.sections[0].title, "Section 1");
    }

    #[test]
    fn test_steering_rule_criteria_creation() {
        let criteria = SteeringRuleCriteria {
            title: Some("Test".to_string()),
            language: Some("typescript".to_string()),
            framework: Some("nestjs".to_string()),
            phase: Some("generation".to_string()),
            operation: Some("create_entity".to_string()),
            include_deprecated: false,
        };

        assert_eq!(criteria.title, Some("Test".to_string()));
        assert_eq!(criteria.language, Some("typescript".to_string()));
        assert!(!criteria.include_deprecated);
    }

    #[test]
    fn test_steering_rule_error_display() {
        let error = SteeringRuleError::RuleNotFound("test-rule".to_string());
        assert_eq!(error.to_string(), "Steering rule not found: test-rule");

        let error = SteeringRuleError::InvalidFormat("bad format".to_string());
        assert_eq!(
            error.to_string(),
            "Invalid steering rule format: bad format"
        );

        let error = SteeringRuleError::FileError("file not found".to_string());
        assert_eq!(error.to_string(), "File error: file not found");
    }

    #[test]
    fn test_steering_rule_loader_creation() {
        let _loader = SteeringRuleLoader::new(PathBuf::from("/tmp"));
        // Loader created successfully
    }

    #[test]
    fn test_steering_rule_engine_creation() {
        let loader = Arc::new(SteeringRuleLoader::new(PathBuf::from("/tmp")));
        let engine = SteeringRuleEngine::new(loader);

        // Engine should be created successfully
        let rules = vec![create_test_rule(
            "rule-1",
            "Rule 1",
            InclusionStrategy::Always,
        )];
        let merged = engine.merge_rules(&rules).unwrap();
        assert!(!merged.content.is_empty());
    }

    #[test]
    fn test_merge_multiple_rules() {
        let loader = Arc::new(SteeringRuleLoader::new(PathBuf::from("/tmp")));
        let engine = SteeringRuleEngine::new(loader);

        let rules = vec![
            create_test_rule("rule-1", "Rule 1", InclusionStrategy::Always),
            create_test_rule("rule-2", "Rule 2", InclusionStrategy::Always),
            create_test_rule("rule-3", "Rule 3", InclusionStrategy::Always),
        ];

        let merged = engine.merge_rules(&rules).unwrap();

        assert!(merged.content.contains("Rule 1"));
        assert!(merged.content.contains("Rule 2"));
        assert!(merged.content.contains("Rule 3"));
        assert_eq!(merged.sections.len(), 3);
    }

    #[test]
    fn test_format_rules_for_ai() {
        let loader = Arc::new(SteeringRuleLoader::new(PathBuf::from("/tmp")));
        let engine = SteeringRuleEngine::new(loader);

        let rules = vec![
            create_test_rule("rule-1", "Rule 1", InclusionStrategy::Always),
            create_test_rule("rule-2", "Rule 2", InclusionStrategy::Always),
        ];

        let formatted = engine.format_for_ai(&rules).unwrap();

        assert!(formatted.contains("# Steering Rules"));
        assert!(formatted.contains("Rule 1"));
        assert!(formatted.contains("Rule 2"));
        assert!(formatted.contains("Description"));
    }

    #[test]
    fn test_format_deprecated_rule_for_ai() {
        let loader = Arc::new(SteeringRuleLoader::new(PathBuf::from("/tmp")));
        let engine = SteeringRuleEngine::new(loader);

        let mut rule = create_test_rule("rule-1", "Rule 1", InclusionStrategy::Always);
        rule.deprecated = true;
        rule.deprecation_date = Some(Utc::now());
        rule.migration_path = Some("new-rule".to_string());

        let formatted = engine.format_for_ai(&[rule]).unwrap();

        assert!(formatted.contains("DEPRECATED"));
        assert!(formatted.contains("new-rule"));
    }

    #[test]
    fn test_validate_rules_success() {
        let loader = Arc::new(SteeringRuleLoader::new(PathBuf::from("/tmp")));
        let engine = SteeringRuleEngine::new(loader);

        let rules = vec![
            create_test_rule("rule-1", "Rule 1", InclusionStrategy::Always),
            create_test_rule("rule-2", "Rule 2", InclusionStrategy::Always),
        ];

        let errors = engine.validate_rules(&rules).unwrap();
        assert!(errors.is_empty());
    }

    #[test]
    fn test_validate_rules_invalid_version() {
        let loader = Arc::new(SteeringRuleLoader::new(PathBuf::from("/tmp")));
        let engine = SteeringRuleEngine::new(loader);

        let mut rule = create_test_rule("rule-1", "Rule 1", InclusionStrategy::Always);
        rule.version = "invalid".to_string();

        let errors = engine.validate_rules(&[rule]).unwrap();
        assert!(!errors.is_empty());
        assert!(errors[0].contains("invalid version"));
    }

    #[test]
    fn test_validate_rules_empty_content() {
        let loader = Arc::new(SteeringRuleLoader::new(PathBuf::from("/tmp")));
        let engine = SteeringRuleEngine::new(loader);

        let mut rule = create_test_rule("rule-1", "Rule 1", InclusionStrategy::Always);
        rule.content = String::new();

        let errors = engine.validate_rules(&[rule]).unwrap();
        assert!(!errors.is_empty());
    }

    #[test]
    fn test_validate_rules_deprecated_without_date() {
        let loader = Arc::new(SteeringRuleLoader::new(PathBuf::from("/tmp")));
        let engine = SteeringRuleEngine::new(loader);

        let mut rule = create_test_rule("rule-1", "Rule 1", InclusionStrategy::Always);
        rule.deprecated = true;
        rule.deprecation_date = None;

        let errors = engine.validate_rules(&[rule]).unwrap();
        assert!(!errors.is_empty());
        assert!(errors[0].contains("deprecation_date"));
    }

    #[test]
    fn test_detect_conflicts_overlapping() {
        let loader = Arc::new(SteeringRuleLoader::new(PathBuf::from("/tmp")));
        let engine = SteeringRuleEngine::new(loader);

        let rules = vec![
            create_test_rule("rule-1", "Rule 1", InclusionStrategy::Always),
            create_test_rule("rule-2", "Rule 2", InclusionStrategy::Always),
        ];

        let conflicts = engine.detect_conflicts(&rules).unwrap();

        // Both rules have the same inclusion strategy, so they should be detected as overlapping
        let overlapping = conflicts
            .iter()
            .find(|c| c.conflict_type == SteeringRuleConflictType::Overlapping);
        assert!(overlapping.is_some());
    }

    #[test]
    fn test_detect_conflicts_deprecated() {
        let loader = Arc::new(SteeringRuleLoader::new(PathBuf::from("/tmp")));
        let engine = SteeringRuleEngine::new(loader);

        let mut rule = create_test_rule("rule-1", "Rule 1", InclusionStrategy::Always);
        rule.deprecated = true;

        let conflicts = engine.detect_conflicts(&[rule]).unwrap();

        let deprecated = conflicts
            .iter()
            .find(|c| c.conflict_type == SteeringRuleConflictType::PrecedenceConflict);
        assert!(deprecated.is_some());
    }

    #[test]
    fn test_is_valid_semver() {
        let loader = Arc::new(SteeringRuleLoader::new(PathBuf::from("/tmp")));
        let engine = SteeringRuleEngine::new(loader);

        assert!(engine.is_valid_semver("1.0.0"));
        assert!(engine.is_valid_semver("0.0.1"));
        assert!(engine.is_valid_semver("10.20.30"));

        assert!(!engine.is_valid_semver("1.0"));
        assert!(!engine.is_valid_semver("1.0.0.0"));
        assert!(!engine.is_valid_semver("invalid"));
        assert!(!engine.is_valid_semver("1.a.0"));
    }

    #[test]
    fn test_reference_creation() {
        let reference = Reference {
            ref_type: "file".to_string(),
            value: "path/to/file.md".to_string(),
            description: Some("Related file".to_string()),
        };

        assert_eq!(reference.ref_type, "file");
        assert_eq!(reference.value, "path/to/file.md");
        assert_eq!(reference.description, Some("Related file".to_string()));
    }

    #[test]
    fn test_steering_rule_front_matter_creation() {
        let fm = SteeringRuleFrontMatter {
            title: "Test Rule".to_string(),
            description: "A test rule".to_string(),
            version: "1.0.0".to_string(),
            author: "test".to_string(),
            created: "2024-01-01T00:00:00Z".to_string(),
            updated: "2024-01-01T00:00:00Z".to_string(),
            inclusion: Some("always".to_string()),
            file_match_pattern: None,
            project_type: None,
            language: None,
            framework: None,
            phase: None,
            operation: None,
            deprecated: false,
            deprecation_date: None,
            migration_path: None,
            references: vec![],
            metadata: std::collections::HashMap::new(),
        };

        assert_eq!(fm.title, "Test Rule");
        assert_eq!(fm.version, "1.0.0");
        assert!(!fm.deprecated);
    }

    #[test]
    fn test_conflict_severity_ordering() {
        assert!(SteeringRuleConflictSeverity::Info < SteeringRuleConflictSeverity::Warning);
        assert!(SteeringRuleConflictSeverity::Warning < SteeringRuleConflictSeverity::Error);
        assert!(SteeringRuleConflictSeverity::Info < SteeringRuleConflictSeverity::Error);
    }

    #[test]
    fn test_steering_rule_with_metadata() {
        let mut rule = create_test_rule("rule-1", "Rule 1", InclusionStrategy::Always);
        rule.metadata
            .insert("language".to_string(), "typescript".to_string());
        rule.metadata
            .insert("framework".to_string(), "nestjs".to_string());

        assert_eq!(
            rule.metadata.get("language"),
            Some(&"typescript".to_string())
        );
        assert_eq!(rule.metadata.get("framework"), Some(&"nestjs".to_string()));
    }

    #[test]
    fn test_steering_rule_with_references() {
        let mut rule = create_test_rule("rule-1", "Rule 1", InclusionStrategy::Always);
        rule.references.push(Reference {
            ref_type: "file".to_string(),
            value: "path/to/file.md".to_string(),
            description: Some("Related file".to_string()),
        });

        assert_eq!(rule.references.len(), 1);
        assert_eq!(rule.references[0].ref_type, "file");
    }
}
