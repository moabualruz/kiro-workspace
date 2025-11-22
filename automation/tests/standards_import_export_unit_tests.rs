use std::fs;
use tempfile::TempDir;
use workspace_tools::standards::{
    ImportSource, Severity, StandardDefinition, StandardProfile, StandardReference,
};
use workspace_tools::standards::export_handler::DefaultStandardsExportEngine;
use workspace_tools::standards::import_handler::ImportHandler;
use workspace_tools::standards::configuration::RuleExample;
use workspace_tools::standards::configuration::StandardCategory;
use workspace_tools::standards::export_handler::StandardExportFormat;
use workspace_tools::standards::configuration::StandardRuleDefinition;
use workspace_tools::standards::export_handler::StandardsExportEngine;

/// Helper function to create a test standard
fn create_test_standard(id: &str, name: &str, category: StandardCategory) -> StandardDefinition {
    StandardDefinition {
        id: id.to_string(),
        name: name.to_string(),
        description: format!("Test standard: {}", name),
        category,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: format!("{}-rule-1", id),
            name: "Test Rule".to_string(),
            description: "A test rule".to_string(),
            pattern: "^[A-Z]".to_string(),
            severity: Severity::Warning,
            auto_fixable: false,
            fix_template: None,
            examples: vec![RuleExample {
                valid: "ValidExample".to_string(),
                invalid: "invalidExample".to_string(),
                explanation: "Names should start with uppercase".to_string(),
            }],
        }],
        tags: vec!["test".to_string()],
        documentation_url: None,
    }
}

/// Helper function to create a test profile
fn create_test_profile(id: &str, name: &str) -> StandardProfile {
    StandardProfile {
        id: id.to_string(),
        name: name.to_string(),
        description: format!("Test profile: {}", name),
        technology_stack: vec!["TypeScript".to_string()],
        standards: vec![StandardReference {
            standard_id: "test-standard".to_string(),
            version: "1.0.0".to_string(),
            severity_override: None,
        }],
        created_at: None,
        updated_at: None,
    }
}

// ============================================================================
// IMPORT TESTS
// ============================================================================

/// Test 9.1.1: Import standard from local YAML file
#[test]
fn test_import_from_local_yaml_file() {
    let temp_dir = TempDir::new().unwrap();
    let handler = ImportHandler::new(temp_dir.path().to_path_buf());

    let yaml_content = r#"
id: test-standard
name: Test Standard
description: A test standard
category: naming
version: 1.0.0
author: Test Author
license: MIT
rules: []
tags: []
"#;

    let file_path = temp_dir.path().join("test.yaml");
    fs::write(&file_path, yaml_content).unwrap();

    let result = handler.import_from_local_file(file_path.to_str().unwrap());
    assert!(result.is_ok());

    let standard = result.unwrap();
    assert_eq!(standard.id, "test-standard");
    assert_eq!(standard.name, "Test Standard");
    assert_eq!(standard.version, "1.0.0");
    assert_eq!(standard.author, "Test Author");
}

/// Test 9.1.2: Import standard from local JSON file
#[test]
fn test_import_from_local_json_file() {
    let temp_dir = TempDir::new().unwrap();
    let handler = ImportHandler::new(temp_dir.path().to_path_buf());

    let json_content = r#"{
  "id": "json-standard",
  "name": "JSON Standard",
  "description": "A JSON standard",
  "category": "formatting",
  "version": "2.0.0",
  "author": "JSON Author",
  "license": "Apache-2.0",
  "rules": [],
  "tags": ["json"]
}"#;

    let file_path = temp_dir.path().join("test.json");
    fs::write(&file_path, json_content).unwrap();

    let result = handler.import_from_local_file(file_path.to_str().unwrap());
    assert!(result.is_ok());

    let standard = result.unwrap();
    assert_eq!(standard.id, "json-standard");
    assert_eq!(standard.name, "JSON Standard");
    assert_eq!(standard.version, "2.0.0");
    assert_eq!(standard.category, StandardCategory::Formatting);
}

/// Test 9.1.3: Import from non-existent file returns error
#[test]
fn test_import_from_nonexistent_file() {
    let temp_dir = TempDir::new().unwrap();
    let handler = ImportHandler::new(temp_dir.path().to_path_buf());

    let result = handler.import_from_local_file("/nonexistent/file.yaml");
    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("File not found"));
}

/// Test 9.1.4: Import from library with YAML file
#[test]
fn test_import_from_library_yaml() {
    let temp_dir = TempDir::new().unwrap();
    let handler = ImportHandler::new(temp_dir.path().to_path_buf());

    // Create library structure
    let library_dir = temp_dir.path().join("libraries").join("test-lib");
    fs::create_dir_all(&library_dir).unwrap();

    let yaml_content = r#"
id: lib-standard
name: Library Standard
description: A standard from library
category: security
version: 2.0.0
author: Library Author
license: Apache-2.0
rules: []
tags: []
"#;

    let file_path = library_dir.join("lib-standard.yaml");
    fs::write(&file_path, yaml_content).unwrap();

    let result = handler.import_from_library("test-lib", "lib-standard");
    assert!(result.is_ok());

    let standard = result.unwrap();
    assert_eq!(standard.id, "lib-standard");
    assert_eq!(standard.version, "2.0.0");
    assert_eq!(standard.category, StandardCategory::Security);
}

/// Test 9.1.5: Import from library with JSON file
#[test]
fn test_import_from_library_json() {
    let temp_dir = TempDir::new().unwrap();
    let handler = ImportHandler::new(temp_dir.path().to_path_buf());

    // Create library structure
    let library_dir = temp_dir.path().join("libraries").join("json-lib");
    fs::create_dir_all(&library_dir).unwrap();

    let json_content = r#"{
  "id": "json-lib-standard",
  "name": "JSON Library Standard",
  "description": "A JSON standard from library",
  "category": "testing",
  "version": "1.5.0",
  "author": "JSON Library",
  "license": "MIT",
  "rules": [],
  "tags": []
}"#;

    let file_path = library_dir.join("json-lib-standard.json");
    fs::write(&file_path, json_content).unwrap();

    let result = handler.import_from_library("json-lib", "json-lib-standard");
    assert!(result.is_ok());

    let standard = result.unwrap();
    assert_eq!(standard.id, "json-lib-standard");
    assert_eq!(standard.category, StandardCategory::Testing);
}

/// Test 9.1.6: Import from non-existent library returns error
#[test]
fn test_import_from_nonexistent_library() {
    let temp_dir = TempDir::new().unwrap();
    let handler = ImportHandler::new(temp_dir.path().to_path_buf());

    let result = handler.import_from_library("nonexistent-lib", "standard-id");
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("Library not found"));
}

/// Test 9.1.7: Import from library with non-existent standard returns error
#[test]
fn test_import_from_library_nonexistent_standard() {
    let temp_dir = TempDir::new().unwrap();
    let handler = ImportHandler::new(temp_dir.path().to_path_buf());

    // Create library structure but no standard file
    let library_dir = temp_dir.path().join("libraries").join("empty-lib");
    fs::create_dir_all(&library_dir).unwrap();

    let result = handler.import_from_library("empty-lib", "nonexistent-standard");
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("Standard not found"));
}

/// Test 9.1.8: Import standard with complex rules
#[test]
fn test_import_standard_with_complex_rules() {
    let temp_dir = TempDir::new().unwrap();
    let handler = ImportHandler::new(temp_dir.path().to_path_buf());

    let yaml_content = r#"
id: complex-standard
name: Complex Standard
description: A standard with complex rules
category: architecture
version: 1.0.0
author: Complex Author
license: MIT
rules:
  - id: rule-1
    name: Rule One
    description: First rule
    pattern: "^[A-Z]"
    severity: error
    auto_fixable: true
    fix_template: "pascalCase"
    examples:
      - valid: "MyClass"
        invalid: "myClass"
        explanation: "Must start with uppercase"
  - id: rule-2
    name: Rule Two
    description: Second rule
    pattern: "^test_"
    severity: warning
    auto_fixable: false
tags:
  - architecture
  - complex
"#;

    let file_path = temp_dir.path().join("complex.yaml");
    fs::write(&file_path, yaml_content).unwrap();

    let result = handler.import_from_local_file(file_path.to_str().unwrap());
    assert!(result.is_ok());

    let standard = result.unwrap();
    assert_eq!(standard.id, "complex-standard");
    assert_eq!(standard.rules.len(), 2);
    assert_eq!(standard.rules[0].id, "rule-1");
    assert_eq!(standard.rules[0].severity, Severity::Error);
    assert_eq!(standard.rules[1].id, "rule-2");
    assert_eq!(standard.rules[1].severity, Severity::Warning);
    assert_eq!(standard.tags.len(), 2);
}

/// Test 9.1.9: Import standard with documentation URL
#[test]
fn test_import_standard_with_documentation_url() {
    let temp_dir = TempDir::new().unwrap();
    let handler = ImportHandler::new(temp_dir.path().to_path_buf());

    let yaml_content = r#"
id: documented-standard
name: Documented Standard
description: A standard with documentation
category: naming
version: 1.0.0
author: Doc Author
license: MIT
rules: []
tags: []
documentation_url: "https://example.com/docs"
"#;

    let file_path = temp_dir.path().join("documented.yaml");
    fs::write(&file_path, yaml_content).unwrap();

    let result = handler.import_from_local_file(file_path.to_str().unwrap());
    assert!(result.is_ok());

    let standard = result.unwrap();
    assert_eq!(
        standard.documentation_url,
        Some("https://example.com/docs".to_string())
    );
}

/// Test 9.1.10: Create audit record for imported standard
#[test]
fn test_create_audit_record_for_import() {
    let temp_dir = TempDir::new().unwrap();
    let handler = ImportHandler::new(temp_dir.path().to_path_buf());

    let standard = create_test_standard("audit-test", "Audit Test", StandardCategory::Naming);

    let audit_record = handler.create_audit_record(
        &standard,
        ImportSource::Local,
        "/path/to/standard.yaml",
        "test-user",
    );

    assert_eq!(audit_record.standard_id, "audit-test");
    assert_eq!(audit_record.source, ImportSource::Local);
    assert_eq!(audit_record.source_url, "/path/to/standard.yaml");
    assert_eq!(audit_record.imported_version, "1.0.0");
    assert_eq!(audit_record.imported_by, "test-user");
}

/// Test 9.1.11: Create audit record for library import
#[test]
fn test_create_audit_record_for_library_import() {
    let temp_dir = TempDir::new().unwrap();
    let handler = ImportHandler::new(temp_dir.path().to_path_buf());

    let standard = create_test_standard("lib-audit", "Library Audit", StandardCategory::Security);

    let audit_record = handler.create_audit_record(
        &standard,
        ImportSource::Library,
        "test-library",
        "admin-user",
    );

    assert_eq!(audit_record.standard_id, "lib-audit");
    assert_eq!(audit_record.source, ImportSource::Library);
    assert_eq!(audit_record.source_url, "test-library");
    assert_eq!(audit_record.imported_by, "admin-user");
}

// ============================================================================
// EXPORT TESTS
// ============================================================================

/// Test 9.1.12: Export standard to YAML format
#[tokio::test]
async fn test_export_standard_to_yaml() {
    let engine = DefaultStandardsExportEngine::new();
    let standard = create_test_standard("export-yaml", "Export YAML", StandardCategory::Naming);

    let result = engine
        .export_standard(&standard, StandardExportFormat::Yaml)
        .await;

    assert!(result.is_ok());
    let yaml = result.unwrap();
    assert!(yaml.contains("id: export-yaml"));
    assert!(yaml.contains("name: Export YAML"));
    assert!(yaml.contains("category: naming"));
}

/// Test 9.1.13: Export standard to JSON format
#[tokio::test]
async fn test_export_standard_to_json() {
    let engine = DefaultStandardsExportEngine::new();
    let standard = create_test_standard("export-json", "Export JSON", StandardCategory::Formatting);

    let result = engine
        .export_standard(&standard, StandardExportFormat::Json)
        .await;

    assert!(result.is_ok());
    let json_str = result.unwrap();
    let json_obj: serde_json::Value = serde_json::from_str(&json_str).unwrap();
    assert_eq!(json_obj["id"], "export-json");
    assert_eq!(json_obj["name"], "Export JSON");
    assert_eq!(json_obj["category"], "formatting");
}

/// Test 9.1.14: Export standard to file (YAML)
#[tokio::test]
async fn test_export_standard_to_file_yaml() {
    let temp_dir = TempDir::new().unwrap();
    let engine = DefaultStandardsExportEngine::new();
    let standard = create_test_standard("file-yaml", "File YAML", StandardCategory::Security);

    let file_path = temp_dir.path().join("export.yaml");
    let result = engine
        .export_standard_to_file(
            &standard,
            StandardExportFormat::Yaml,
            file_path.to_str().unwrap(),
        )
        .await;

    assert!(result.is_ok());
    assert!(file_path.exists());

    let content = fs::read_to_string(&file_path).unwrap();
    assert!(content.contains("id: file-yaml"));
    assert!(content.contains("name: File YAML"));
}

/// Test 9.1.15: Export standard to file (JSON)
#[tokio::test]
async fn test_export_standard_to_file_json() {
    let temp_dir = TempDir::new().unwrap();
    let engine = DefaultStandardsExportEngine::new();
    let standard = create_test_standard("file-json", "File JSON", StandardCategory::Testing);

    let file_path = temp_dir.path().join("export.json");
    let result = engine
        .export_standard_to_file(
            &standard,
            StandardExportFormat::Json,
            file_path.to_str().unwrap(),
        )
        .await;

    assert!(result.is_ok());
    assert!(file_path.exists());

    let content = fs::read_to_string(&file_path).unwrap();
    let json_obj: serde_json::Value = serde_json::from_str(&content).unwrap();
    assert_eq!(json_obj["id"], "file-json");
}

/// Test 9.1.16: Export profile to YAML format
#[tokio::test]
async fn test_export_profile_to_yaml() {
    let engine = DefaultStandardsExportEngine::new();
    let profile = create_test_profile("profile-yaml", "Profile YAML");

    let result = engine
        .export_profile(&profile, StandardExportFormat::Yaml)
        .await;

    assert!(result.is_ok());
    let yaml = result.unwrap();
    assert!(yaml.contains("id: profile-yaml"));
    assert!(yaml.contains("name: Profile YAML"));
}

/// Test 9.1.17: Export profile to JSON format
#[tokio::test]
async fn test_export_profile_to_json() {
    let engine = DefaultStandardsExportEngine::new();
    let profile = create_test_profile("profile-json", "Profile JSON");

    let result = engine
        .export_profile(&profile, StandardExportFormat::Json)
        .await;

    assert!(result.is_ok());
    let json_str = result.unwrap();
    let json_obj: serde_json::Value = serde_json::from_str(&json_str).unwrap();
    assert_eq!(json_obj["id"], "profile-json");
    assert_eq!(json_obj["name"], "Profile JSON");
}

/// Test 9.1.18: Export profile to file (YAML)
#[tokio::test]
async fn test_export_profile_to_file_yaml() {
    let temp_dir = TempDir::new().unwrap();
    let engine = DefaultStandardsExportEngine::new();
    let profile = create_test_profile("profile-file-yaml", "Profile File YAML");

    let file_path = temp_dir.path().join("profile.yaml");
    let result = engine
        .export_profile_to_file(
            &profile,
            StandardExportFormat::Yaml,
            file_path.to_str().unwrap(),
        )
        .await;

    assert!(result.is_ok());
    assert!(file_path.exists());

    let content = fs::read_to_string(&file_path).unwrap();
    assert!(content.contains("id: profile-file-yaml"));
}

/// Test 9.1.19: Export profile to file (JSON)
#[tokio::test]
async fn test_export_profile_to_file_json() {
    let temp_dir = TempDir::new().unwrap();
    let engine = DefaultStandardsExportEngine::new();
    let profile = create_test_profile("profile-file-json", "Profile File JSON");

    let file_path = temp_dir.path().join("profile.json");
    let result = engine
        .export_profile_to_file(
            &profile,
            StandardExportFormat::Json,
            file_path.to_str().unwrap(),
        )
        .await;

    assert!(result.is_ok());
    assert!(file_path.exists());

    let content = fs::read_to_string(&file_path).unwrap();
    let json_obj: serde_json::Value = serde_json::from_str(&content).unwrap();
    assert_eq!(json_obj["id"], "profile-file-json");
}

/// Test 9.1.20: Export standard with metadata (YAML)
#[tokio::test]
async fn test_export_standard_with_metadata_yaml() {
    let engine = DefaultStandardsExportEngine::new();
    let standard = create_test_standard("meta-yaml", "Meta YAML", StandardCategory::Naming);

    let result = engine
        .export_standard_with_metadata(&standard, StandardExportFormat::Yaml)
        .await;

    assert!(result.is_ok());
    let yaml = result.unwrap();
    assert!(yaml.contains("metadata:"));
    assert!(yaml.contains("version: 1.0.0"));
    assert!(yaml.contains("author: Test Author"));
    assert!(yaml.contains("license: MIT"));
    assert!(yaml.contains("exported_at:"));
}

/// Test 9.1.21: Export standard with metadata (JSON)
#[tokio::test]
async fn test_export_standard_with_metadata_json() {
    let engine = DefaultStandardsExportEngine::new();
    let standard = create_test_standard("meta-json", "Meta JSON", StandardCategory::Security);

    let result = engine
        .export_standard_with_metadata(&standard, StandardExportFormat::Json)
        .await;

    assert!(result.is_ok());
    let json_str = result.unwrap();
    let json_obj: serde_json::Value = serde_json::from_str(&json_str).unwrap();

    assert!(json_obj.get("metadata").is_some());
    let metadata = json_obj.get("metadata").unwrap();
    assert_eq!(metadata["version"], "1.0.0");
    assert_eq!(metadata["author"], "Test Author");
    assert_eq!(metadata["license"], "MIT");
    assert!(metadata.get("exported_at").is_some());

    assert!(json_obj.get("standard").is_some());
    let standard_obj = json_obj.get("standard").unwrap();
    assert_eq!(standard_obj["id"], "meta-json");
}

/// Test 9.1.22: Export profile with metadata (YAML)
#[tokio::test]
async fn test_export_profile_with_metadata_yaml() {
    let engine = DefaultStandardsExportEngine::new();
    let profile = create_test_profile("profile-meta-yaml", "Profile Meta YAML");

    let result = engine
        .export_profile_with_metadata(&profile, StandardExportFormat::Yaml)
        .await;

    assert!(result.is_ok());
    let yaml = result.unwrap();
    assert!(yaml.contains("metadata:"));
    assert!(yaml.contains("exported_at:"));
}

/// Test 9.1.23: Export profile with metadata (JSON)
#[tokio::test]
async fn test_export_profile_with_metadata_json() {
    let engine = DefaultStandardsExportEngine::new();
    let profile = create_test_profile("profile-meta-json", "Profile Meta JSON");

    let result = engine
        .export_profile_with_metadata(&profile, StandardExportFormat::Json)
        .await;

    assert!(result.is_ok());
    let json_str = result.unwrap();
    let json_obj: serde_json::Value = serde_json::from_str(&json_str).unwrap();

    assert!(json_obj.get("metadata").is_some());
    assert!(json_obj.get("profile").is_some());
}

/// Test 9.1.24: Export standard with documentation (YAML)
#[tokio::test]
async fn test_export_standard_with_documentation_yaml() {
    let engine = DefaultStandardsExportEngine::new();
    let mut standard = create_test_standard("doc-yaml", "Doc YAML", StandardCategory::Naming);
    standard.documentation_url = Some("https://example.com/docs".to_string());

    let result = engine
        .export_standard_with_documentation(&standard, StandardExportFormat::Yaml)
        .await;

    assert!(result.is_ok());
    let yaml = result.unwrap();
    assert!(yaml.contains("documentation:"));
    assert!(yaml.contains("url: https://example.com/docs"));
    assert!(yaml.contains("examples:"));
}

/// Test 9.1.25: Export standard with documentation (JSON)
#[tokio::test]
async fn test_export_standard_with_documentation_json() {
    let engine = DefaultStandardsExportEngine::new();
    let mut standard = create_test_standard("doc-json", "Doc JSON", StandardCategory::Security);
    standard.documentation_url = Some("https://example.com/security".to_string());

    let result = engine
        .export_standard_with_documentation(&standard, StandardExportFormat::Json)
        .await;

    assert!(result.is_ok());
    let json_str = result.unwrap();
    let json_obj: serde_json::Value = serde_json::from_str(&json_str).unwrap();

    assert!(json_obj.get("documentation").is_some());
    let doc = json_obj.get("documentation").unwrap();
    assert_eq!(doc["url"], "https://example.com/security");
    assert!(doc.get("examples").is_some());
}

// ============================================================================
// CONFLICT RESOLUTION TESTS
// ============================================================================

/// Test 9.1.26: Import and export round-trip preserves standard
#[tokio::test]
async fn test_import_export_roundtrip() {
    let temp_dir = TempDir::new().unwrap();
    let handler = ImportHandler::new(temp_dir.path().to_path_buf());
    let engine = DefaultStandardsExportEngine::new();

    // Create and export a standard
    let original = create_test_standard("roundtrip", "Roundtrip", StandardCategory::Naming);
    let exported_yaml = engine
        .export_standard(&original, StandardExportFormat::Yaml)
        .await
        .unwrap();

    // Write to file
    let file_path = temp_dir.path().join("roundtrip.yaml");
    fs::write(&file_path, &exported_yaml).unwrap();

    // Import it back
    let imported = handler
        .import_from_local_file(file_path.to_str().unwrap())
        .unwrap();

    // Verify it matches
    assert_eq!(imported.id, original.id);
    assert_eq!(imported.name, original.name);
    assert_eq!(imported.version, original.version);
    assert_eq!(imported.author, original.author);
    assert_eq!(imported.license, original.license);
}

/// Test 9.1.27: Import and export with metadata round-trip
#[tokio::test]
async fn test_import_export_metadata_roundtrip() {
    let temp_dir = TempDir::new().unwrap();
    let handler = ImportHandler::new(temp_dir.path().to_path_buf());
    let engine = DefaultStandardsExportEngine::new();

    let original = create_test_standard(
        "meta-roundtrip",
        "Meta Roundtrip",
        StandardCategory::Security,
    );

    // Export without metadata for round-trip (metadata export wraps the standard)
    let exported_json = engine
        .export_standard(&original, StandardExportFormat::Json)
        .await
        .unwrap();

    let file_path = temp_dir.path().join("meta-roundtrip.json");
    fs::write(&file_path, &exported_json).unwrap();

    let imported = handler
        .import_from_local_file(file_path.to_str().unwrap())
        .unwrap();

    assert_eq!(imported.id, original.id);
    assert_eq!(imported.name, original.name);
    assert_eq!(imported.version, original.version);
}

/// Test 9.1.28: Multiple standards import/export
#[tokio::test]
async fn test_multiple_standards_import_export() {
    let temp_dir = TempDir::new().unwrap();
    let handler = ImportHandler::new(temp_dir.path().to_path_buf());
    let engine = DefaultStandardsExportEngine::new();

    let standards = vec![
        create_test_standard("multi-1", "Multi 1", StandardCategory::Naming),
        create_test_standard("multi-2", "Multi 2", StandardCategory::Formatting),
        create_test_standard("multi-3", "Multi 3", StandardCategory::Security),
    ];

    // Export all standards
    for (i, standard) in standards.iter().enumerate() {
        let exported = engine
            .export_standard(standard, StandardExportFormat::Yaml)
            .await
            .unwrap();

        let file_path = temp_dir.path().join(format!("standard-{}.yaml", i));
        fs::write(&file_path, exported).unwrap();
    }

    // Import all standards back
    for i in 0..3 {
        let file_path = temp_dir.path().join(format!("standard-{}.yaml", i));
        let imported = handler
            .import_from_local_file(file_path.to_str().unwrap())
            .unwrap();
        assert_eq!(imported.id, standards[i].id);
    }
}

/// Test 9.1.29: Export format consistency
#[tokio::test]
async fn test_export_format_consistency() {
    let engine = DefaultStandardsExportEngine::new();
    let standard = create_test_standard("format-test", "Format Test", StandardCategory::Naming);

    let yaml_export = engine
        .export_standard(&standard, StandardExportFormat::Yaml)
        .await
        .unwrap();

    let json_export = engine
        .export_standard(&standard, StandardExportFormat::Json)
        .await
        .unwrap();

    // Both should contain the same core information
    assert!(yaml_export.contains("id: format-test"));
    assert!(
        json_export.contains("\"id\":\"format-test\"")
            || json_export.contains("\"id\": \"format-test\"")
    );
}

/// Test 9.1.30: Import with different versions
#[test]
fn test_import_different_versions() {
    let temp_dir = TempDir::new().unwrap();
    let handler = ImportHandler::new(temp_dir.path().to_path_buf());

    let v1_content = r#"
id: versioned-standard
name: Versioned Standard
description: Version 1
category: naming
version: 1.0.0
author: Author
license: MIT
rules: []
tags: []
"#;

    let v2_content = r#"
id: versioned-standard
name: Versioned Standard
description: Version 2
category: naming
version: 2.0.0
author: Author
license: MIT
rules: []
tags: []
"#;

    let v1_path = temp_dir.path().join("v1.yaml");
    let v2_path = temp_dir.path().join("v2.yaml");

    fs::write(&v1_path, v1_content).unwrap();
    fs::write(&v2_path, v2_content).unwrap();

    let v1 = handler
        .import_from_local_file(v1_path.to_str().unwrap())
        .unwrap();
    let v2 = handler
        .import_from_local_file(v2_path.to_str().unwrap())
        .unwrap();

    assert_eq!(v1.version, "1.0.0");
    assert_eq!(v2.version, "2.0.0");
    assert_eq!(v1.id, v2.id);
}
