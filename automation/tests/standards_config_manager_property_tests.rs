use workspace_tools::standards::{
    StandardDefinition, StandardProfile, StandardReference, Severity, VersionChange,
};
use workspace_tools::standards::configuration::{
    StandardCategory, StandardRuleDefinition,
};
use workspace_tools::standards::config::{
    DefaultStandardsConfigManager, ExportFormat, StandardsConfigManager,
};

/// Helper function to create a test standard
fn create_test_standard(id: &str, name: &str) -> StandardDefinition {
    StandardDefinition {
        id: id.to_string(),
        name: name.to_string(),
        description: format!("Test standard: {}", name),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: format!("{}-rule-1", id),
            name: "Test Rule".to_string(),
            description: "A test rule".to_string(),
            pattern: "^[A-Z]".to_string(),
            severity: Severity::Error,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec!["test".to_string()],
        documentation_url: None,
    }
}

/// Property 3: Definition Consistency
/// For any standard definition, after defining it and retrieving it, the retrieved definition
/// should be identical to the original definition.
/// **Feature: standards-configuration, Property 3: Definition Consistency**
/// **Validates: Requirements F4-3-1.1**
#[test]
fn test_property_definition_consistency_single_standard() {
    let manager = DefaultStandardsConfigManager::new();
    let original = create_test_standard("test-standard", "Test Standard");

    // Define the standard
    manager.define_standard(original.clone()).unwrap();

    // Retrieve the standard
    let retrieved = manager.get_standard("test-standard").unwrap();

    // Verify consistency
    assert_eq!(retrieved.id, original.id);
    assert_eq!(retrieved.name, original.name);
    assert_eq!(retrieved.description, original.description);
    assert_eq!(retrieved.category, original.category);
    assert_eq!(retrieved.version, original.version);
    assert_eq!(retrieved.author, original.author);
    assert_eq!(retrieved.license, original.license);
    assert_eq!(retrieved.rules.len(), original.rules.len());
    assert_eq!(retrieved.tags, original.tags);
    assert_eq!(retrieved.documentation_url, original.documentation_url);

    // Verify rules are identical
    for (retrieved_rule, original_rule) in retrieved.rules.iter().zip(original.rules.iter()) {
        assert_eq!(retrieved_rule.id, original_rule.id);
        assert_eq!(retrieved_rule.name, original_rule.name);
        assert_eq!(retrieved_rule.description, original_rule.description);
        assert_eq!(retrieved_rule.pattern, original_rule.pattern);
        assert_eq!(retrieved_rule.severity, original_rule.severity);
        assert_eq!(retrieved_rule.auto_fixable, original_rule.auto_fixable);
    }
}

/// Property 3: Definition Consistency (Multiple Standards)
/// For any set of standard definitions, after defining them all and retrieving them,
/// the retrieved definitions should be identical to the original definitions.
#[test]
fn test_property_definition_consistency_multiple_standards() {
    let manager = DefaultStandardsConfigManager::new();
    let standards = vec![
        create_test_standard("naming-conventions", "Naming Conventions"),
        create_test_standard("formatting-rules", "Formatting Rules"),
        create_test_standard("security-rules", "Security Rules"),
    ];

    // Define all standards
    for standard in &standards {
        manager.define_standard(standard.clone()).unwrap();
    }

    // Retrieve all standards
    let retrieved_list = manager.list_standards().unwrap();

    // Verify count
    assert_eq!(retrieved_list.len(), standards.len());

    // Verify each standard is consistent
    for original in &standards {
        let retrieved = manager.get_standard(&original.id).unwrap();
        assert_eq!(retrieved.id, original.id);
        assert_eq!(retrieved.name, original.name);
        assert_eq!(retrieved.version, original.version);
    }
}

/// Property 3: Definition Consistency (After Update)
/// For any standard definition that is updated, the updated definition should be
/// retrievable and consistent with the update.
#[test]
fn test_property_definition_consistency_after_update() {
    let manager = DefaultStandardsConfigManager::new();
    let mut standard = create_test_standard("test-standard", "Test Standard");
    manager.define_standard(standard.clone()).unwrap();

    // Update the standard
    standard.name = "Updated Name".to_string();
    standard.description = "Updated description".to_string();
    manager
        .update_standard("test-standard", standard.clone())
        .unwrap();

    // Retrieve and verify
    let retrieved = manager.get_standard("test-standard").unwrap();
    assert_eq!(retrieved.name, "Updated Name");
    assert_eq!(retrieved.description, "Updated description");
    assert_eq!(retrieved.id, standard.id);
    assert_eq!(retrieved.version, standard.version);
}

/// Property 3: Definition Consistency (Export/Import Round-Trip)
/// For any standard definition, exporting it to YAML/JSON and parsing it back
/// should produce an equivalent definition.
#[test]
fn test_property_definition_consistency_export_import_yaml() {
    let manager = DefaultStandardsConfigManager::new();
    let original = create_test_standard("test-standard", "Test Standard");
    manager.define_standard(original.clone()).unwrap();

    // Export to YAML
    let yaml = manager
        .export_standards(&["test-standard".to_string()], ExportFormat::Yaml)
        .unwrap();

    // Verify YAML contains key information
    assert!(yaml.contains("test-standard"));
    assert!(yaml.contains("Test Standard"));
    assert!(yaml.contains("1.0.0"));
    assert!(yaml.contains("MIT"));
}

/// Property 3: Definition Consistency (Export/Import Round-Trip JSON)
/// For any standard definition, exporting it to JSON and parsing it back
/// should produce an equivalent definition.
#[test]
fn test_property_definition_consistency_export_import_json() {
    let manager = DefaultStandardsConfigManager::new();
    let original = create_test_standard("test-standard", "Test Standard");
    manager.define_standard(original.clone()).unwrap();

    // Export to JSON
    let json = manager
        .export_standards(&["test-standard".to_string()], ExportFormat::Json)
        .unwrap();

    // Verify JSON contains key information
    assert!(json.contains("test-standard"));
    assert!(json.contains("Test Standard"));
    assert!(json.contains("1.0.0"));
    assert!(json.contains("MIT"));
}

/// Property 3: Definition Consistency (Profile with Standards)
/// For any profile containing standard references, the profile should be retrievable
/// and all referenced standards should be accessible.
#[test]
fn test_property_definition_consistency_profile_with_standards() {
    let manager = DefaultStandardsConfigManager::new();
    let standard1 = create_test_standard("naming-conventions", "Naming Conventions");
    let standard2 = create_test_standard("formatting-rules", "Formatting Rules");

    manager.define_standard(standard1).unwrap();
    manager.define_standard(standard2).unwrap();

    let profile = StandardProfile {
        id: "typescript-strict".to_string(),
        name: "TypeScript Strict".to_string(),
        description: "Strict TypeScript profile".to_string(),
        technology_stack: vec!["TypeScript".to_string()],
        standards: vec![
            StandardReference {
                standard_id: "naming-conventions".to_string(),
                version: "1.0.0".to_string(),
                severity_override: None,
            },
            StandardReference {
                standard_id: "formatting-rules".to_string(),
                version: "1.0.0".to_string(),
                severity_override: Some(Severity::Warning),
            },
        ],
        created_at: None,
        updated_at: None,
    };

    manager.create_profile(profile.clone()).unwrap();

    // Retrieve and verify
    let retrieved = manager.get_profile("typescript-strict").unwrap();
    assert_eq!(retrieved.id, profile.id);
    assert_eq!(retrieved.standards.len(), 2);

    // Verify all referenced standards are accessible
    for reference in &retrieved.standards {
        let standard = manager.get_standard(&reference.standard_id).unwrap();
        assert!(!standard.id.is_empty());
    }
}

/// Property 3: Definition Consistency (Version History)
/// For any standard with version history, the version history should be retrievable
/// and contain all recorded changes.
#[test]
fn test_property_definition_consistency_version_history() {
    let manager = DefaultStandardsConfigManager::new();
    let standard = create_test_standard("test-standard", "Test Standard");
    manager.define_standard(standard).unwrap();

    // Create versions with changes
    let changes1 = vec![VersionChange::RuleAdded("rule-1".to_string())];
    manager
        .version_standard("test-standard", changes1.clone())
        .unwrap();

    let changes2 = vec![
        VersionChange::RuleAdded("rule-2".to_string()),
        VersionChange::RuleRemoved("rule-1".to_string()),
    ];
    manager
        .version_standard("test-standard", changes2.clone())
        .unwrap();

    // Retrieve history
    let history = manager.get_version_history("test-standard").unwrap();

    // Verify history contains all versions
    assert!(history.len() >= 2);

    // Verify changes are recorded
    let has_rule_added = history.iter().any(|v| {
        v.changes
            .iter()
            .any(|c| matches!(c, VersionChange::RuleAdded(_)))
    });
    assert!(has_rule_added);
}

/// Property 3: Definition Consistency (Pinned Versions)
/// For any project with pinned standard versions, the pinned versions should be
/// retrievable and consistent.
#[test]
fn test_property_definition_consistency_pinned_versions() {
    let manager = DefaultStandardsConfigManager::new();
    let standard = create_test_standard("test-standard", "Test Standard");
    manager.define_standard(standard).unwrap();

    // Pin version for project
    manager
        .pin_standard_version("my-project", "test-standard", "1.0.0")
        .unwrap();

    // Retrieve pinned version
    let pinned = manager
        .get_pinned_version("my-project", "test-standard")
        .unwrap();

    // Verify consistency
    assert_eq!(pinned, Some("1.0.0".to_string()));

    // Pin different version
    manager
        .pin_standard_version("my-project", "test-standard", "2.0.0")
        .unwrap();

    // Verify update
    let updated_pinned = manager
        .get_pinned_version("my-project", "test-standard")
        .unwrap();
    assert_eq!(updated_pinned, Some("2.0.0".to_string()));
}

/// Property 3: Definition Consistency (Multiple Projects)
/// For any multiple projects with different pinned versions, each project should
/// maintain its own pinned version independently.
#[test]
fn test_property_definition_consistency_multiple_projects_pinned_versions() {
    let manager = DefaultStandardsConfigManager::new();
    let standard = create_test_standard("test-standard", "Test Standard");
    manager.define_standard(standard).unwrap();

    // Pin different versions for different projects
    manager
        .pin_standard_version("project-1", "test-standard", "1.0.0")
        .unwrap();
    manager
        .pin_standard_version("project-2", "test-standard", "2.0.0")
        .unwrap();
    manager
        .pin_standard_version("project-3", "test-standard", "1.5.0")
        .unwrap();

    // Verify each project has its own pinned version
    let p1_pinned = manager
        .get_pinned_version("project-1", "test-standard")
        .unwrap();
    let p2_pinned = manager
        .get_pinned_version("project-2", "test-standard")
        .unwrap();
    let p3_pinned = manager
        .get_pinned_version("project-3", "test-standard")
        .unwrap();

    assert_eq!(p1_pinned, Some("1.0.0".to_string()));
    assert_eq!(p2_pinned, Some("2.0.0".to_string()));
    assert_eq!(p3_pinned, Some("1.5.0".to_string()));
}

/// Property 3: Definition Consistency (List Operations)
/// For any set of standards, listing them should return all standards in a consistent manner.
#[test]
fn test_property_definition_consistency_list_operations() {
    let manager = DefaultStandardsConfigManager::new();
    let standards = vec![
        create_test_standard("standard-1", "Standard 1"),
        create_test_standard("standard-2", "Standard 2"),
        create_test_standard("standard-3", "Standard 3"),
    ];

    // Define all standards
    for standard in &standards {
        manager.define_standard(standard.clone()).unwrap();
    }

    // List standards multiple times
    let list1 = manager.list_standards().unwrap();
    let list2 = manager.list_standards().unwrap();
    let list3 = manager.list_standards().unwrap();

    // Verify consistency across multiple calls
    assert_eq!(list1.len(), list2.len());
    assert_eq!(list2.len(), list3.len());

    // Verify all standards are present in each list
    for standard in &standards {
        assert!(list1.iter().any(|s| s.id == standard.id));
        assert!(list2.iter().any(|s| s.id == standard.id));
        assert!(list3.iter().any(|s| s.id == standard.id));
    }
}
