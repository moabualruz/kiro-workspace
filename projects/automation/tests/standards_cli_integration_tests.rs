//! Integration tests for Standards CLI Commands
//!
//! Tests for:
//! - standards list command
//! - standards validate command
//! - standards enforce command
//! - standards config command
//! - standards report command
//! - standards exception command

use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;
use workspace_tools::commands::standards_cli::StandardsCliHandler;

/// Test helper to create a temporary directory for test files
fn create_test_dir() -> TempDir {
    TempDir::new().expect("Failed to create temp directory")
}

/// Test helper to create a test file
fn create_test_file(dir: &TempDir, name: &str, content: &str) -> PathBuf {
    let path = dir.path().join(name);
    fs::write(&path, content).expect("Failed to write test file");
    path
}

#[tokio::test]
async fn test_standards_list_command_integration() {
    let handler = StandardsCliHandler::new(None);
    let result = handler.handle_list(None).await;
    assert!(result.is_ok(), "List command should succeed");
}

#[tokio::test]
async fn test_standards_list_with_language_filter() {
    let handler = StandardsCliHandler::new(None);
    let result = handler.handle_list(Some("typescript".to_string())).await;
    assert!(result.is_ok(), "List with language filter should succeed");
}

#[tokio::test]
async fn test_standards_validate_all_integration() {
    let handler = StandardsCliHandler::new(None);
    let result = handler.handle_validate(None, true, "text").await;
    assert!(result.is_ok(), "Validate all should succeed");
}

#[tokio::test]
async fn test_standards_validate_specific_standard() {
    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_validate(Some("naming-conventions".to_string()), false, "text")
        .await;
    assert!(result.is_ok(), "Validate specific standard should succeed");
}

#[tokio::test]
async fn test_standards_validate_nonexistent_standard() {
    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_validate(Some("nonexistent-standard".to_string()), false, "text")
        .await;
    assert!(result.is_err(), "Validate nonexistent standard should fail");
}

#[tokio::test]
async fn test_standards_validate_json_format() {
    let handler = StandardsCliHandler::new(None);
    let result = handler.handle_validate(None, true, "json").await;
    assert!(result.is_ok(), "Validate with JSON format should succeed");
}

#[tokio::test]
async fn test_standards_validate_invalid_format() {
    let handler = StandardsCliHandler::new(None);
    let result = handler.handle_validate(None, true, "invalid").await;
    assert!(
        result.is_ok(),
        "Validate with invalid format should still succeed (just warn)"
    );
}

#[tokio::test]
async fn test_standards_define_interactive_integration() {
    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_define(
            Some("test-standard".to_string()),
            Some("naming".to_string()),
            None,
            true,
        )
        .await;
    assert!(result.is_ok(), "Interactive define should succeed");
}

#[tokio::test]
async fn test_standards_define_from_file() {
    let temp_dir = create_test_dir();
    let file_path = create_test_file(&temp_dir, "standard.yaml", "name: test\ncategory: naming");

    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_define(
            None,
            None,
            Some(file_path.to_string_lossy().to_string()),
            false,
        )
        .await;
    assert!(result.is_ok(), "Define from file should succeed");
}

#[tokio::test]
async fn test_standards_define_from_nonexistent_file() {
    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_define(
            None,
            None,
            Some("/nonexistent/file.yaml".to_string()),
            false,
        )
        .await;
    assert!(result.is_err(), "Define from nonexistent file should fail");
}

#[tokio::test]
async fn test_standards_define_no_options() {
    let handler = StandardsCliHandler::new(None);
    let result = handler.handle_define(None, None, None, false).await;
    assert!(
        result.is_ok(),
        "Define with no options should succeed (just show usage)"
    );
}

#[tokio::test]
async fn test_standards_version_list_integration() {
    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_version("naming-conventions", true, false, None, false)
        .await;
    assert!(result.is_ok(), "Version list should succeed");
}

#[tokio::test]
async fn test_standards_version_changelog() {
    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_version("naming-conventions", false, true, None, false)
        .await;
    assert!(result.is_ok(), "Version changelog should succeed");
}

#[tokio::test]
async fn test_standards_version_deprecate() {
    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_version(
            "naming-conventions",
            false,
            false,
            Some("0.9.0".to_string()),
            false,
        )
        .await;
    assert!(result.is_ok(), "Version deprecate should succeed");
}

#[tokio::test]
async fn test_standards_version_guidance() {
    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_version("naming-conventions", false, false, None, true)
        .await;
    assert!(result.is_ok(), "Version guidance should succeed");
}

#[tokio::test]
async fn test_standards_version_no_options() {
    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_version("naming-conventions", false, false, None, false)
        .await;
    assert!(
        result.is_ok(),
        "Version with no options should succeed (just show usage)"
    );
}

#[tokio::test]
async fn test_standards_profile_list_integration() {
    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_profile(None, false, true, None, None, None, None)
        .await;
    assert!(result.is_ok(), "Profile list should succeed");
}

#[tokio::test]
async fn test_standards_profile_create() {
    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_profile(
            Some("typescript-strict".to_string()),
            true,
            false,
            None,
            None,
            Some("typescript".to_string()),
            Some("naming-conventions,formatting".to_string()),
        )
        .await;
    assert!(result.is_ok(), "Profile create should succeed");
}

#[tokio::test]
async fn test_standards_profile_show() {
    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_profile(
            None,
            false,
            false,
            Some("typescript-strict".to_string()),
            None,
            None,
            None,
        )
        .await;
    assert!(result.is_ok(), "Profile show should succeed");
}

#[tokio::test]
async fn test_standards_profile_apply() {
    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_profile(
            Some("typescript-strict".to_string()),
            false,
            false,
            None,
            Some("my-project".to_string()),
            None,
            None,
        )
        .await;
    assert!(result.is_ok(), "Profile apply should succeed");
}

#[tokio::test]
async fn test_standards_import_local_file() {
    let temp_dir = create_test_dir();
    let file_path = create_test_file(&temp_dir, "standards.yaml", "standards: []");

    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_import(
            &file_path.to_string_lossy(),
            true,
            false,
            false,
            "ask",
            false,
        )
        .await;
    assert!(result.is_ok(), "Import from local file should succeed");
}

#[tokio::test]
async fn test_standards_import_with_conflict_resolution() {
    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_import("./standards.yaml", true, false, false, "replace", false)
        .await;
    assert!(
        result.is_ok(),
        "Import with conflict resolution should succeed"
    );
}

#[tokio::test]
async fn test_standards_import_invalid_conflict_strategy() {
    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_import("./standards.yaml", true, false, false, "invalid", false)
        .await;
    assert!(
        result.is_err(),
        "Import with invalid conflict strategy should fail"
    );
}

#[tokio::test]
async fn test_standards_export_yaml_format() {
    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_export("naming-conventions", "yaml", None, false, false, false)
        .await;
    assert!(result.is_ok(), "Export YAML should succeed");
}

#[tokio::test]
async fn test_standards_export_json_format() {
    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_export("naming-conventions", "json", None, false, false, false)
        .await;
    assert!(result.is_ok(), "Export JSON should succeed");
}

#[tokio::test]
async fn test_standards_export_to_file() {
    let temp_dir = create_test_dir();
    let output_path = temp_dir.path().join("export.yaml");

    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_export(
            "naming-conventions",
            "yaml",
            Some(output_path.to_string_lossy().to_string()),
            false,
            false,
            false,
        )
        .await;
    assert!(result.is_ok(), "Export to file should succeed");
    assert!(output_path.exists(), "Export file should be created");
}

#[tokio::test]
async fn test_standards_export_with_docs_and_examples() {
    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_export("naming-conventions", "yaml", None, true, true, false)
        .await;
    assert!(
        result.is_ok(),
        "Export with docs and examples should succeed"
    );
}

#[tokio::test]
async fn test_standards_export_invalid_format() {
    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_export("naming-conventions", "invalid", None, false, false, false)
        .await;
    assert!(result.is_err(), "Export with invalid format should fail");
}

#[tokio::test]
async fn test_standards_audit_query_integration() {
    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_audit_query(Some("naming-conventions".to_string()), None, None, None)
        .await;
    assert!(result.is_ok(), "Audit query should succeed");
}

#[tokio::test]
async fn test_standards_audit_query_no_filter() {
    let handler = StandardsCliHandler::new(None);
    let result = handler.handle_audit_query(None, None, None, None).await;
    assert!(result.is_ok(), "Audit query without filter should succeed");
}

#[tokio::test]
async fn test_standards_compliance_report_text_format() {
    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_compliance_report("text".to_string(), None)
        .await;
    assert!(
        result.is_ok(),
        "Compliance report text format should succeed"
    );
}

#[tokio::test]
async fn test_standards_compliance_report_json_format() {
    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_compliance_report("json".to_string(), None)
        .await;
    assert!(
        result.is_ok(),
        "Compliance report JSON format should succeed"
    );
}

#[tokio::test]
async fn test_standards_compliance_report_export() {
    let temp_dir = create_test_dir();
    let output_path = temp_dir.path().join("report.json");

    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_compliance_report(
            "json".to_string(),
            Some(output_path.to_string_lossy().to_string()),
        )
        .await;
    assert!(result.is_ok(), "Compliance report export should succeed");
    assert!(output_path.exists(), "Report file should be created");
}

#[tokio::test]
async fn test_standards_config_get_all() {
    let handler = StandardsCliHandler::new(None);
    let result = handler.handle_config("get", None, None).await;
    assert!(result.is_ok(), "Config get all should succeed");
}

#[tokio::test]
async fn test_standards_config_get_specific_key() {
    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_config("get", Some("strict_mode".to_string()), None)
        .await;
    assert!(result.is_ok(), "Config get specific key should succeed");
}

#[tokio::test]
async fn test_standards_config_set() {
    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_config(
            "set",
            Some("strict_mode".to_string()),
            Some("false".to_string()),
        )
        .await;
    assert!(result.is_ok(), "Config set should succeed");
}

#[tokio::test]
async fn test_standards_config_set_missing_value() {
    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_config("set", Some("strict_mode".to_string()), None)
        .await;
    assert!(
        result.is_ok(),
        "Config set with missing value should succeed (just show message)"
    );
}

#[tokio::test]
async fn test_standards_config_reset() {
    let handler = StandardsCliHandler::new(None);
    let result = handler.handle_config("reset", None, None).await;
    assert!(result.is_ok(), "Config reset should succeed");
}

#[tokio::test]
async fn test_standards_config_invalid_action() {
    let handler = StandardsCliHandler::new(None);
    let result = handler.handle_config("invalid", None, None).await;
    assert!(
        result.is_ok(),
        "Config with invalid action should succeed (just show message)"
    );
}

#[tokio::test]
async fn test_standards_exception_request() {
    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_exception(
            "request",
            None,
            Some("Need temporary exception".to_string()),
        )
        .await;
    assert!(result.is_ok(), "Exception request should succeed");
}

#[tokio::test]
async fn test_standards_exception_list() {
    let handler = StandardsCliHandler::new(None);
    let result = handler.handle_exception("list", None, None).await;
    assert!(result.is_ok(), "Exception list should succeed");
}

#[tokio::test]
async fn test_standards_exception_approve() {
    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_exception("approve", Some("EXC-001".to_string()), None)
        .await;
    assert!(result.is_ok(), "Exception approve should succeed");
}

#[tokio::test]
async fn test_standards_exception_approve_missing_id() {
    let handler = StandardsCliHandler::new(None);
    let result = handler.handle_exception("approve", None, None).await;
    assert!(
        result.is_ok(),
        "Exception approve without ID should succeed (just show message)"
    );
}

#[tokio::test]
async fn test_standards_exception_reject() {
    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_exception(
            "reject",
            Some("EXC-002".to_string()),
            Some("Not needed".to_string()),
        )
        .await;
    assert!(result.is_ok(), "Exception reject should succeed");
}

#[tokio::test]
async fn test_standards_exception_invalid_action() {
    let handler = StandardsCliHandler::new(None);
    let result = handler.handle_exception("invalid", None, None).await;
    assert!(
        result.is_ok(),
        "Exception with invalid action should succeed (just show message)"
    );
}

#[tokio::test]
async fn test_standards_enable_command_integration() {
    let handler = StandardsCliHandler::new(None);
    let result = handler.handle_enable("naming-conventions").await;
    // Should fail because standard doesn't exist in empty registry
    assert!(result.is_err(), "Enable should fail with empty registry");
}

#[tokio::test]
async fn test_standards_disable_command_integration() {
    let handler = StandardsCliHandler::new(None);
    let result = handler.handle_disable("naming-conventions").await;
    // Should fail because standard doesn't exist in empty registry
    assert!(result.is_err(), "Disable should fail with empty registry");
}

#[tokio::test]
async fn test_standards_validate_code_file() {
    let temp_dir = create_test_dir();
    let file_path = create_test_file(&temp_dir, "test.ts", "const x = 1;");

    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_validate_code(
            &file_path.to_string_lossy(),
            Some("naming-conventions".to_string()),
        )
        .await;
    assert!(result.is_ok(), "Validate code file should succeed");
}

#[tokio::test]
async fn test_standards_validate_code_nonexistent_file() {
    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_validate_code("/nonexistent/file.ts", None)
        .await;
    assert!(
        result.is_err(),
        "Validate nonexistent code file should fail"
    );
}

#[tokio::test]
async fn test_standards_enforce_code_file() {
    let temp_dir = create_test_dir();
    let file_path = create_test_file(&temp_dir, "test.ts", "const x = 1;");

    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_enforce(
            &file_path.to_string_lossy(),
            Some("naming-conventions".to_string()),
            false,
        )
        .await;
    assert!(result.is_ok(), "Enforce code file should succeed");
}

#[tokio::test]
async fn test_standards_enforce_with_auto_fix() {
    let temp_dir = create_test_dir();
    let file_path = create_test_file(&temp_dir, "test.ts", "const x = 1;");

    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_enforce(&file_path.to_string_lossy(), None, true)
        .await;
    assert!(result.is_ok(), "Enforce with auto-fix should succeed");
}

#[tokio::test]
async fn test_standards_enforce_nonexistent_file() {
    let handler = StandardsCliHandler::new(None);
    let result = handler
        .handle_enforce("/nonexistent/file.ts", None, false)
        .await;
    assert!(result.is_err(), "Enforce nonexistent file should fail");
}
