use workspace_tools::standards::configuration::{
    Severity, StandardCategory, StandardRuleDefinition,
};
use workspace_tools::standards::conflict_resolver::{
    ConflictResolver, ResolutionStrategy, StandardConflict,
};
use workspace_tools::standards::StandardDefinition;

fn create_test_standard(
    id: &str,
    version: &str,
    rule_id: &str,
    rule_pattern: &str,
    category: StandardCategory,
) -> StandardDefinition {
    StandardDefinition {
        id: id.to_string(),
        name: format!("Standard {}", id),
        description: format!("Standard {}", id),
        category,
        version: version.to_string(),
        author: "Test".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: rule_id.to_string(),
            name: format!("Rule {}", rule_id),
            description: format!("Rule {}", rule_id),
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

/// Test conflict detection with no conflicts
#[test]
fn test_conflict_detection_no_conflicts() {
    let existing = create_test_standard(
        "existing",
        "1.0.0",
        "rule-1",
        "^[A-Z]",
        StandardCategory::Naming,
    );
    let imported = create_test_standard(
        "imported",
        "1.0.0",
        "rule-2",
        "^[a-z]",
        StandardCategory::Naming,
    );

    let conflicts = ConflictResolver::detect_conflicts(&imported, &[existing]);
    assert_eq!(conflicts.len(), 0);
}

/// Test conflict detection with same rule ID but different patterns
#[test]
fn test_conflict_detection_same_rule_different_pattern() {
    let existing = create_test_standard(
        "existing",
        "1.0.0",
        "naming-rule",
        "^[A-Z]",
        StandardCategory::Naming,
    );
    let imported = create_test_standard(
        "imported",
        "1.0.0",
        "naming-rule",
        "^[a-z]",
        StandardCategory::Naming,
    );

    let conflicts = ConflictResolver::detect_conflicts(&imported, &[existing]);
    assert_eq!(conflicts.len(), 1);
    assert_eq!(conflicts[0].conflicting_rules.len(), 1);
}

/// Test conflict detection with multiple existing standards
#[test]
fn test_conflict_detection_multiple_existing() {
    let existing1 = create_test_standard(
        "existing1",
        "1.0.0",
        "rule-1",
        "^[A-Z]",
        StandardCategory::Naming,
    );
    let existing2 = create_test_standard(
        "existing2",
        "1.0.0",
        "rule-2",
        "^[a-z]",
        StandardCategory::Formatting,
    );
    let imported = create_test_standard(
        "imported",
        "1.0.0",
        "rule-1",
        "^[0-9]",
        StandardCategory::Naming,
    );

    let conflicts = ConflictResolver::detect_conflicts(&imported, &[existing1, existing2]);
    assert_eq!(conflicts.len(), 1); // Only one conflict with existing1
}

/// Test resolution strategy: keep existing
#[test]
fn test_resolution_keep_existing() {
    let existing = create_test_standard(
        "existing",
        "1.0.0",
        "naming-rule",
        "^[A-Z]",
        StandardCategory::Naming,
    );
    let imported = create_test_standard(
        "imported",
        "1.0.0",
        "naming-rule",
        "^[a-z]",
        StandardCategory::Naming,
    );

    let conflict = StandardConflict {
        existing_standard: existing.clone(),
        imported_standard: imported,
        conflicting_rules: vec![("naming-rule".to_string(), "naming-rule".to_string())],
    };

    let result = ConflictResolver::resolve_conflict(conflict, ResolutionStrategy::KeepExisting);
    assert!(result.is_ok());

    let resolved = result.unwrap();
    assert_eq!(resolved.id, "existing");
    assert_eq!(resolved.version, "1.0.0");
    assert_eq!(resolved.rules[0].pattern, "^[A-Z]");
}

/// Test resolution strategy: replace
#[test]
fn test_resolution_replace() {
    let existing = create_test_standard(
        "existing",
        "1.0.0",
        "naming-rule",
        "^[A-Z]",
        StandardCategory::Naming,
    );
    let imported = create_test_standard(
        "imported",
        "2.0.0",
        "naming-rule",
        "^[a-z]",
        StandardCategory::Naming,
    );

    let conflict = StandardConflict {
        existing_standard: existing,
        imported_standard: imported.clone(),
        conflicting_rules: vec![("naming-rule".to_string(), "naming-rule".to_string())],
    };

    let result = ConflictResolver::resolve_conflict(conflict, ResolutionStrategy::Replace);
    assert!(result.is_ok());

    let resolved = result.unwrap();
    assert_eq!(resolved.id, "imported");
    assert_eq!(resolved.version, "2.0.0");
    assert_eq!(resolved.rules[0].pattern, "^[a-z]");
}

/// Test resolution strategy: merge with compatible standards
#[test]
fn test_resolution_merge_compatible() {
    let existing = create_test_standard(
        "existing",
        "1.0.0",
        "rule-1",
        "^[A-Z]",
        StandardCategory::Naming,
    );
    let mut imported = create_test_standard(
        "imported",
        "1.0.0",
        "rule-2",
        "^[a-z]",
        StandardCategory::Naming,
    );
    imported.tags = vec!["new-tag".to_string()];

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
    // Version should be incremented
    assert_eq!(merged.version, "1.0.1");
}

/// Test resolution strategy: merge with incompatible categories
#[test]
fn test_resolution_merge_incompatible_categories() {
    let existing = create_test_standard(
        "existing",
        "1.0.0",
        "rule-1",
        "^[A-Z]",
        StandardCategory::Naming,
    );
    let imported = create_test_standard(
        "imported",
        "1.0.0",
        "rule-2",
        "^[a-z]",
        StandardCategory::Formatting,
    );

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

/// Test get resolution options
#[test]
fn test_get_resolution_options() {
    let existing = create_test_standard(
        "existing",
        "1.0.0",
        "rule-1",
        "^[A-Z]",
        StandardCategory::Naming,
    );
    let imported = create_test_standard(
        "imported",
        "1.0.0",
        "rule-2",
        "^[a-z]",
        StandardCategory::Naming,
    );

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

/// Test describe conflict
#[test]
fn test_describe_conflict() {
    let existing = create_test_standard(
        "existing",
        "1.0.0",
        "rule-1",
        "^[A-Z]",
        StandardCategory::Naming,
    );
    let imported = create_test_standard(
        "imported",
        "1.0.0",
        "rule-2",
        "^[a-z]",
        StandardCategory::Naming,
    );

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
    assert!(description.contains("rule-3"));
    assert!(description.contains("rule-4"));
}

/// Test get recommendations for newer version
#[test]
fn test_get_recommendations_newer_version() {
    let existing = create_test_standard(
        "existing",
        "1.0.0",
        "rule-1",
        "^[A-Z]",
        StandardCategory::Naming,
    );
    let imported = create_test_standard(
        "imported",
        "2.0.0",
        "rule-2",
        "^[a-z]",
        StandardCategory::Naming,
    );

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

/// Test get recommendations for older version
#[test]
fn test_get_recommendations_older_version() {
    let existing = create_test_standard(
        "existing",
        "2.0.0",
        "rule-1",
        "^[A-Z]",
        StandardCategory::Naming,
    );
    let imported = create_test_standard(
        "imported",
        "1.0.0",
        "rule-2",
        "^[a-z]",
        StandardCategory::Naming,
    );

    let conflict = StandardConflict {
        existing_standard: existing,
        imported_standard: imported,
        conflicting_rules: vec![],
    };

    let recommendations = ConflictResolver::get_recommendations(&conflict);
    assert!(!recommendations.is_empty());
    assert!(recommendations
        .iter()
        .any(|r| r.contains("newer") || r.contains("Keep existing")));
}

/// Test merge with duplicate rule IDs (should not duplicate)
#[test]
fn test_merge_duplicate_rule_ids() {
    let existing = create_test_standard(
        "existing",
        "1.0.0",
        "rule-1",
        "^[A-Z]",
        StandardCategory::Naming,
    );
    let imported = create_test_standard(
        "imported",
        "1.0.0",
        "rule-1",
        "^[A-Z]", // Same pattern, so no conflict
        StandardCategory::Naming,
    );

    let conflict = StandardConflict {
        existing_standard: existing,
        imported_standard: imported,
        conflicting_rules: vec![],
    };

    let result = ConflictResolver::resolve_conflict(conflict, ResolutionStrategy::Merge);
    assert!(result.is_ok());

    let merged = result.unwrap();
    // Should only have one rule-1, not duplicated
    assert_eq!(merged.rules.len(), 1);
    assert_eq!(merged.rules[0].id, "rule-1");
}

/// Test merge with multiple rules
#[test]
fn test_merge_multiple_rules() {
    let mut existing = create_test_standard(
        "existing",
        "1.0.0",
        "rule-1",
        "^[A-Z]",
        StandardCategory::Naming,
    );
    existing.rules.push(StandardRuleDefinition {
        id: "rule-2".to_string(),
        name: "Rule 2".to_string(),
        description: "Rule 2".to_string(),
        pattern: "^[a-z]".to_string(),
        severity: Severity::Warning,
        auto_fixable: false,
        fix_template: None,
        examples: vec![],
    });

    let mut imported = create_test_standard(
        "imported",
        "1.0.0",
        "rule-3",
        "^[0-9]",
        StandardCategory::Naming,
    );
    imported.rules.push(StandardRuleDefinition {
        id: "rule-4".to_string(),
        name: "Rule 4".to_string(),
        description: "Rule 4".to_string(),
        pattern: "^_".to_string(),
        severity: Severity::Critical,
        auto_fixable: true,
        fix_template: Some("snake_case".to_string()),
        examples: vec![],
    });

    let conflict = StandardConflict {
        existing_standard: existing,
        imported_standard: imported,
        conflicting_rules: vec![],
    };

    let result = ConflictResolver::resolve_conflict(conflict, ResolutionStrategy::Merge);
    assert!(result.is_ok());

    let merged = result.unwrap();
    assert_eq!(merged.rules.len(), 4); // All 4 rules should be present
}

/// Test merge with tag consolidation
#[test]
fn test_merge_tag_consolidation() {
    let mut existing = create_test_standard(
        "existing",
        "1.0.0",
        "rule-1",
        "^[A-Z]",
        StandardCategory::Naming,
    );
    existing.tags = vec!["tag-1".to_string(), "tag-2".to_string()];

    let mut imported = create_test_standard(
        "imported",
        "1.0.0",
        "rule-2",
        "^[a-z]",
        StandardCategory::Naming,
    );
    imported.tags = vec!["tag-2".to_string(), "tag-3".to_string()]; // tag-2 is duplicate

    let conflict = StandardConflict {
        existing_standard: existing,
        imported_standard: imported,
        conflicting_rules: vec![],
    };

    let result = ConflictResolver::resolve_conflict(conflict, ResolutionStrategy::Merge);
    assert!(result.is_ok());

    let merged = result.unwrap();
    assert_eq!(merged.tags.len(), 3); // Should have 3 unique tags
    assert!(merged.tags.contains(&"tag-1".to_string()));
    assert!(merged.tags.contains(&"tag-2".to_string()));
    assert!(merged.tags.contains(&"tag-3".to_string()));
}
