//! Property-Based Tests for Standards Export Metadata
//!
//! These tests verify that exported standards include all required metadata
//! and that metadata is correctly preserved during export/import cycles.
//!
//! **Feature: standards-configuration**

use workspace_tools::standards::{
    ConfigurationParser, DefaultStandardsExportEngine, RuleExample, Severity, StandardCategory,
    StandardDefinition, StandardExportFormat, StandardProfile, StandardReference,
    StandardRuleDefinition, StandardsExportEngine,
};

/// Property 15: Export Metadata Inclusion
/// For any exported standard, the export SHALL include all required metadata
/// (version, author, description, license).
/// **Feature: standards-configuration, Property 15: Export Metadata Inclusion**
/// **Validates: Requirements F4-3-5.2**
#[tokio::test]
async fn property_export_metadata_inclusion_standard_yaml() {
    let engine = DefaultStandardsExportEngine::new();

    let standard = StandardDefinition {
        id: "metadata-test".to_string(),
        name: "Metadata Test Standard".to_string(),
        description: "A standard for testing metadata inclusion".to_string(),
        category: StandardCategory::Security,
        version: "2.5.0".to_string(),
        author: "Security Team".to_string(),
        license: "Apache-2.0".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "sec-rule".to_string(),
            name: "Security Rule".to_string(),
            description: "A security rule".to_string(),
            pattern: ".*".to_string(),
            severity: Severity::Critical,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec!["security".to_string()],
        documentation_url: Some("https://security.example.com/docs".to_string()),
    };

    // Export with metadata
    let yaml_export = engine
        .export_standard_with_metadata(&standard, StandardExportFormat::Yaml)
        .await
        .expect("Failed to export with metadata");

    // Property: Version must be included
    assert!(
        yaml_export.contains("version: 2.5.0"),
        "YAML export must include version"
    );

    // Property: Author must be included
    assert!(
        yaml_export.contains("author: Security Team"),
        "YAML export must include author"
    );

    // Property: Description must be included
    assert!(
        yaml_export.contains("description: A standard for testing metadata inclusion"),
        "YAML export must include description"
    );

    // Property: License must be included
    assert!(
        yaml_export.contains("license: Apache-2.0"),
        "YAML export must include license"
    );

    // Property: Exported timestamp must be included
    assert!(
        yaml_export.contains("exported_at:"),
        "YAML export must include exported_at timestamp"
    );

    // Property: Documentation URL must be included
    assert!(
        yaml_export.contains("documentation_url: https://security.example.com/docs"),
        "YAML export must include documentation_url"
    );
}

#[tokio::test]
async fn property_export_metadata_inclusion_standard_json() {
    let engine = DefaultStandardsExportEngine::new();

    let standard = StandardDefinition {
        id: "metadata-test-json".to_string(),
        name: "Metadata Test Standard JSON".to_string(),
        description: "A standard for testing metadata inclusion in JSON".to_string(),
        category: StandardCategory::Performance,
        version: "1.5.3".to_string(),
        author: "Performance Team".to_string(),
        license: "MIT".to_string(),
        rules: vec![],
        tags: vec!["performance".to_string()],
        documentation_url: None,
    };

    // Export with metadata
    let json_export = engine
        .export_standard_with_metadata(&standard, StandardExportFormat::Json)
        .await
        .expect("Failed to export with metadata");

    let json_obj: serde_json::Value = serde_json::from_str(&json_export)
        .expect("Failed to parse JSON export");

    // Property: Metadata object must exist
    assert!(
        json_obj.get("metadata").is_some(),
        "JSON export must include metadata object"
    );

    let metadata = json_obj.get("metadata").unwrap();

    // Property: Version must be included in metadata
    assert_eq!(
        metadata["version"], "1.5.3",
        "Metadata must include version"
    );

    // Property: Author must be included in metadata
    assert_eq!(
        metadata["author"], "Performance Team",
        "Metadata must include author"
    );

    // Property: Description must be included in metadata
    assert_eq!(
        metadata["description"],
        "A standard for testing metadata inclusion in JSON",
        "Metadata must include description"
    );

    // Property: License must be included in metadata
    assert_eq!(
        metadata["license"], "MIT",
        "Metadata must include license"
    );

    // Property: Exported timestamp must be included
    assert!(
        metadata.get("exported_at").is_some(),
        "Metadata must include exported_at"
    );

    // Property: Standard object must exist
    assert!(
        json_obj.get("standard").is_some(),
        "JSON export must include standard object"
    );
}

#[tokio::test]
async fn property_export_metadata_inclusion_profile_yaml() {
    let engine = DefaultStandardsExportEngine::new();

    let profile = StandardProfile {
        id: "profile-metadata-test".to_string(),
        name: "Profile Metadata Test".to_string(),
        description: "A profile for testing metadata inclusion".to_string(),
        technology_stack: vec!["TypeScript".to_string(), "Node.js".to_string()],
        standards: vec![StandardReference {
            standard_id: "naming-conventions".to_string(),
            version: "1.0.0".to_string(),
            severity_override: Some(Severity::Error),
        }],
        created_at: None,
        updated_at: None,
    };

    // Export with metadata
    let yaml_export = engine
        .export_profile_with_metadata(&profile, StandardExportFormat::Yaml)
        .await
        .expect("Failed to export profile with metadata");

    // Property: Metadata section must be present
    assert!(
        yaml_export.contains("metadata:"),
        "YAML export must include metadata section"
    );

    // Property: Description must be included
    assert!(
        yaml_export.contains("description: A profile for testing metadata inclusion"),
        "YAML export must include description"
    );

    // Property: Exported timestamp must be included
    assert!(
        yaml_export.contains("exported_at:"),
        "YAML export must include exported_at timestamp"
    );

    // Property: Profile object must be present
    assert!(
        yaml_export.contains("profile:"),
        "YAML export must include profile object"
    );
}

#[tokio::test]
async fn property_export_metadata_inclusion_profile_json() {
    let engine = DefaultStandardsExportEngine::new();

    let profile = StandardProfile {
        id: "profile-metadata-json".to_string(),
        name: "Profile Metadata JSON Test".to_string(),
        description: "A profile for testing metadata in JSON".to_string(),
        technology_stack: vec!["Python".to_string(), "Django".to_string()],
        standards: vec![],
        created_at: None,
        updated_at: None,
    };

    // Export with metadata
    let json_export = engine
        .export_profile_with_metadata(&profile, StandardExportFormat::Json)
        .await
        .expect("Failed to export profile with metadata");

    let json_obj: serde_json::Value = serde_json::from_str(&json_export)
        .expect("Failed to parse JSON export");

    // Property: Metadata object must exist
    assert!(
        json_obj.get("metadata").is_some(),
        "JSON export must include metadata object"
    );

    let metadata = json_obj.get("metadata").unwrap();

    // Property: Description must be included in metadata
    assert_eq!(
        metadata["description"],
        "A profile for testing metadata in JSON",
        "Metadata must include description"
    );

    // Property: Exported timestamp must be included
    assert!(
        metadata.get("exported_at").is_some(),
        "Metadata must include exported_at"
    );

    // Property: Profile object must exist
    assert!(
        json_obj.get("profile").is_some(),
        "JSON export must include profile object"
    );

    let profile_obj = json_obj.get("profile").unwrap();

    // Property: Profile ID must be preserved
    assert_eq!(
        profile_obj["id"], "profile-metadata-json",
        "Profile ID must be preserved in export"
    );
}

#[tokio::test]
async fn property_export_metadata_all_fields_preserved() {
    let engine = DefaultStandardsExportEngine::new();

    // Create a comprehensive standard with all fields
    let standard = StandardDefinition {
        id: "comprehensive-metadata".to_string(),
        name: "Comprehensive Metadata Test".to_string(),
        description: "Testing all metadata fields".to_string(),
        category: StandardCategory::Architecture,
        version: "3.2.1".to_string(),
        author: "Architecture Team".to_string(),
        license: "GPL-3.0".to_string(),
        rules: vec![
            StandardRuleDefinition {
                id: "arch-rule-1".to_string(),
                name: "Architecture Rule 1".to_string(),
                description: "First architecture rule".to_string(),
                pattern: ".*".to_string(),
                severity: Severity::Error,
                auto_fixable: false,
                fix_template: None,
                examples: vec![RuleExample {
                    valid: "valid_example".to_string(),
                    invalid: "invalid_example".to_string(),
                    explanation: "Example explanation".to_string(),
                }],
            },
        ],
        tags: vec!["architecture".to_string(), "comprehensive".to_string()],
        documentation_url: Some("https://arch.example.com".to_string()),
    };

    // Export with metadata in both formats
    let yaml_export = engine
        .export_standard_with_metadata(&standard, StandardExportFormat::Yaml)
        .await
        .expect("Failed to export YAML");

    let json_export = engine
        .export_standard_with_metadata(&standard, StandardExportFormat::Json)
        .await
        .expect("Failed to export JSON");

    // Parse JSON to verify all fields
    let json_obj: serde_json::Value = serde_json::from_str(&json_export)
        .expect("Failed to parse JSON");

    let metadata = json_obj.get("metadata").unwrap();
    let std_obj = json_obj.get("standard").unwrap();

    // Property: All metadata fields must be present
    assert_eq!(metadata["version"], "3.2.1");
    assert_eq!(metadata["author"], "Architecture Team");
    assert_eq!(metadata["description"], "Testing all metadata fields");
    assert_eq!(metadata["license"], "GPL-3.0");
    assert!(metadata.get("exported_at").is_some());
    assert_eq!(
        metadata["documentation_url"],
        "https://arch.example.com"
    );

    // Property: Standard must be complete
    assert_eq!(std_obj["id"], "comprehensive-metadata");
    assert_eq!(std_obj["name"], "Comprehensive Metadata Test");
    assert_eq!(std_obj["rules"].as_array().unwrap().len(), 1);

    // Property: YAML export must also contain all metadata
    assert!(yaml_export.contains("version: 3.2.1"));
    assert!(yaml_export.contains("author: Architecture Team"));
    assert!(yaml_export.contains("license: GPL-3.0"));
    assert!(yaml_export.contains("documentation_url: https://arch.example.com"));
}
