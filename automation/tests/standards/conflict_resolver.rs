#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::{RuleExample, StandardCategory, Severity, StandardRuleDefinition, StandardDefinition};

    fn create_test_standard(
        id: &str,
        version: &str,
        rule_pattern: &str,
    ) -> StandardDefinition {
        StandardDefinition {
            id: id.to_string(),
            name: format!("Standard {}", id),
            description: format!("Standard {}", id),
            category: StandardCategory::Naming,
            version: version.to_string(),
            author: "Test".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "naming-rule".to_string(),
                name: "Naming Rule".to_string(),
                description: "Naming rule".to_string(),
                pattern: rule_pattern.to_string(),
                severity: Severity::Error,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec![],
            documentation_url: None,
        }
    }

    #[test]
    fn test_detect_no_conflicts() {
        let existing = create_test_standard("existing", "1.0.0", "^[A-Z]");
        let mut imported = create_test_standard("imported", "1.0.0", "^[a-z]");
        // Change the rule ID so there's no conflict
        imported.rules[0].id = "different-rule".to_string();

        let conflicts = ConflictResolver::detect_conflicts(&imported, &[existing]);
        assert_eq!(conflicts.len(), 0);
    }

    #[test]
    fn test_detect_conflicts_same_rule_different_pattern() {
        let existing = create_test_standard("existing", "1.0.0", "^[A-Z]");
        let mut imported = create_test_standard("imported", "1.0.0", "^[a-z]");
        imported.rules[0].id = "naming-rule".to_string(); // Same rule ID

        let conflicts = ConflictResolver::detect_conflicts(&imported, &[existing]);
        assert_eq!(conflicts.len(), 1);
        assert_eq!(conflicts[0].conflicting_rules.len(), 1);
    }

    #[test]
    fn test_resolve_conflict_keep_existing() {
        let existing = create_test_standard("existing", "1.0.0", "^[A-Z]");
        let mut imported = create_test_standard("imported", "1.0.0", "^[a-z]");
        imported.rules[0].id = "naming-rule".to_string();

        let conflict = StandardConflict {
            existing_standard: existing.clone(),
            imported_standard: imported,
            conflicting_rules: vec![("naming-rule".to_string(), "naming-rule".to_string())],
        };

        let result = ConflictResolver::resolve_conflict(conflict, ResolutionStrategy::KeepExisting);
        assert!(result.is_ok());

        let resolved = result.unwrap();
        assert_eq!(resolved.id, "existing");
        assert_eq!(resolved.rules[0].pattern, "^[A-Z]");
    }

    #[test]
    fn test_resolve_conflict_replace() {
        let existing = create_test_standard("existing", "1.0.0", "^[A-Z]");
        let mut imported = create_test_standard("imported", "1.0.0", "^[a-z]");
        imported.rules[0].id = "naming-rule".to_string();

        let conflict = StandardConflict {
            existing_standard: existing,
            imported_standard: imported.clone(),
            conflicting_rules: vec![("naming-rule".to_string(), "naming-rule".to_string())],
        };

        let result = ConflictResolver::resolve_conflict(conflict, ResolutionStrategy::Replace);
        assert!(result.is_ok());

        let resolved = result.unwrap();
        assert_eq!(resolved.id, "imported");
        assert_eq!(resolved.rules[0].pattern, "^[a-z]");
    }

    #[test]
    fn test_resolve_conflict_merge() {
        let existing = create_test_standard("existing", "1.0.0", "^[A-Z]");
        let imported = StandardDefinition {
            id: "imported".to_string(),
            name: "Imported".to_string(),
            description: "Imported".to_string(),
            category: StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "Test".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "new-rule".to_string(), // Different rule ID
                name: "New Rule".to_string(),
                description: "New rule".to_string(),
                pattern: "^[a-z]".to_string(),
                severity: Severity::Warning,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec!["new-tag".to_string()],
            documentation_url: None,
        };

        let conflict = StandardConflict {
            existing_standard: existing,
            imported_standard: imported,
            conflicting_rules: vec![],
        };

        let result = ConflictResolver::resolve_conflict(conflict, ResolutionStrategy::Merge);
        assert!(result.is_ok());

        let merged = result.unwrap();
        assert_eq!(merged.rules.len(), 2); // Both rules should be present
        assert!(merged.tags.contains(&"new-tag".to_string()));
    }

    #[test]
    fn test_merge_incompatible_categories() {
        let mut existing = create_test_standard("existing", "1.0.0", "^[A-Z]");
        existing.category = StandardCategory::Naming;

        let mut imported = create_test_standard("imported", "1.0.0", "^[a-z]");
        imported.category = StandardCategory::Formatting;

        let conflict = StandardConflict {
            existing_standard: existing,
            imported_standard: imported,
            conflicting_rules: vec![],
        };

        let result = ConflictResolver::resolve_conflict(conflict, ResolutionStrategy::Merge);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("different categories"));
    }

    #[test]
    fn test_get_resolution_options() {
        let existing = create_test_standard("existing", "1.0.0", "^[A-Z]");
        let imported = create_test_standard("imported", "1.0.0", "^[a-z]");

        let conflict = StandardConflict {
            existing_standard: existing,
            imported_standard: imported,
            conflicting_rules: vec![],
        };

        let options = ConflictResolver::get_resolution_options(&conflict);
        assert_eq!(options.len(), 3);
        assert!(options.contains(&ResolutionStrategy::KeepExisting));
        assert!(options.contains(&ResolutionStrategy::Replace));
        assert!(options.contains(&ResolutionStrategy::Merge));
    }

    #[test]
    fn test_describe_conflict() {
        let existing = create_test_standard("existing", "1.0.0", "^[A-Z]");
        let imported = create_test_standard("imported", "1.0.0", "^[a-z]");

        let conflict = StandardConflict {
            existing_standard: existing,
            imported_standard: imported,
            conflicting_rules: vec![
                ("rule-1".to_string(), "rule-2".to_string()),
                ("rule-3".to_string(), "rule-4".to_string()),
            ],
        };

        let description = ConflictResolver::describe_conflict(&conflict);
        assert!(description.contains("existing"));
        assert!(description.contains("imported"));
        assert!(description.contains("rule-1"));
        assert!(description.contains("rule-2"));
    }

    #[test]
    fn test_get_recommendations() {
        let existing = create_test_standard("existing", "1.0.0", "^[A-Z]");
        let imported = create_test_standard("imported", "2.0.0", "^[a-z]");

        let conflict = StandardConflict {
            existing_standard: existing,
            imported_standard: imported,
            conflicting_rules: vec![],
        };

        let recommendations = ConflictResolver::get_recommendations(&conflict);
        assert!(!recommendations.is_empty());
        assert!(recommendations
            .iter()
            .any(|r| r.contains("newer") || r.contains("Replace")));
    }
}

