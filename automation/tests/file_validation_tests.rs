//! Integration tests for file format validation in snapshot testing
//!
//! Tests the validation of JSON and YAML files during snapshot capture.

#[cfg(test)]
mod file_validation_tests {
    use std::fs;
    use tempfile::TempDir;
    use workspace_tools::testing::fs_snapshot::FileSystemSnapshot;
    use workspace_tools::testing::validation::{
        FileValidator, JsonValidator, ValidatorRegistry, YamlValidator,
    };

    #[test]
    fn test_json_validation_valid_file() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let root = temp_dir.path();

        // Create valid JSON file
        fs::write(
            root.join("config.json"),
            r#"{"key": "value", "number": 42}"#,
        )
        .expect("Failed to write JSON file");

        // Capture snapshot with validation
        let snapshot = FileSystemSnapshot::capture(root).expect("Failed to capture snapshot");

        // Verify snapshot was created
        assert!(!snapshot.entries().is_empty());

        // Convert to string to verify format
        let snapshot_str = snapshot.to_snapshot_string();
        assert!(snapshot_str.contains("config.json"));
    }

    #[test]
    fn test_json_validation_invalid_file() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let root = temp_dir.path();

        // Create invalid JSON file
        fs::write(root.join("config.json"), r#"{"key": invalid}"#)
            .expect("Failed to write JSON file");

        // Capture snapshot with validation
        let snapshot = FileSystemSnapshot::capture(root).expect("Failed to capture snapshot");

        // Verify snapshot was created (validation errors don't fail capture)
        assert!(!snapshot.entries().is_empty());

        // Convert to string to verify validation error is reported
        let snapshot_str = snapshot.to_snapshot_string();
        assert!(snapshot_str.contains("config.json"));
        // Should contain validation error indicator
        assert!(snapshot_str.contains("Validation Error") || snapshot_str.contains("Invalid JSON"));
    }

    #[test]
    fn test_yaml_validation_valid_file() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let root = temp_dir.path();

        // Create valid YAML file
        fs::write(
            root.join("config.yaml"),
            "key: value\nnumber: 42\nlist:\n  - item1\n  - item2",
        )
        .expect("Failed to write YAML file");

        // Capture snapshot with validation
        let snapshot = FileSystemSnapshot::capture(root).expect("Failed to capture snapshot");

        // Verify snapshot was created
        assert!(!snapshot.entries().is_empty());

        // Convert to string to verify format
        let snapshot_str = snapshot.to_snapshot_string();
        assert!(snapshot_str.contains("config.yaml"));
    }

    #[test]
    fn test_validation_disabled() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let root = temp_dir.path();

        // Create invalid JSON file
        fs::write(root.join("config.json"), r#"{"key": invalid}"#)
            .expect("Failed to write JSON file");

        // Capture snapshot without validation
        let snapshot = FileSystemSnapshot::capture_with_validation(root, false)
            .expect("Failed to capture snapshot");

        // Verify validation is disabled
        assert!(!snapshot.entries().is_empty());

        // Convert to string - should not show validation errors
        let snapshot_str = snapshot.to_snapshot_string();
        assert!(snapshot_str.contains("config.json"));
    }

    #[test]
    fn test_validator_registry() {
        let registry = ValidatorRegistry::new();

        // Test JSON validator
        assert!(registry.has_validator("json"));
        assert!(registry
            .validate(std::path::Path::new("test.json"), "{}")
            .is_ok());
        assert!(registry
            .validate(std::path::Path::new("test.json"), "{invalid}")
            .is_err());

        // Test YAML validator
        assert!(registry.has_validator("yaml"));
        assert!(registry.has_validator("yml"));
        assert!(registry
            .validate(std::path::Path::new("test.yaml"), "key: value")
            .is_ok());

        // Test unknown extension (should not fail)
        assert!(!registry.has_validator("unknown"));
        assert!(registry
            .validate(std::path::Path::new("test.unknown"), "anything")
            .is_ok());
    }

    #[test]
    fn test_json_validator_directly() {
        let validator = JsonValidator::new();

        // Valid JSON
        assert!(validator.validate("{}").is_ok());
        assert!(validator.validate(r#"{"key": "value"}"#).is_ok());
        assert!(validator.validate("[1, 2, 3]").is_ok());
        assert!(validator.validate("null").is_ok());
        assert!(validator.validate("true").is_ok());
        assert!(validator.validate("42").is_ok());

        // Invalid JSON
        assert!(validator.validate("{invalid}").is_err());
        assert!(validator.validate(r#"{"key": undefined}"#).is_err());
        assert!(validator.validate("[1, 2,]").is_err());
        assert!(validator.validate("").is_err());
    }

    #[test]
    fn test_yaml_validator_directly() {
        let validator = YamlValidator::new();

        // Valid YAML
        assert!(validator.validate("{}").is_ok());
        assert!(validator.validate("key: value").is_ok());
        assert!(validator.validate("- item1\n- item2").is_ok());
        assert!(validator.validate("null").is_ok());
    }

    #[test]
    fn test_mixed_file_types() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let root = temp_dir.path();

        // Create multiple file types
        fs::write(root.join("config.json"), r#"{"valid": true}"#).expect("Failed to write JSON");
        fs::write(root.join("settings.yaml"), "debug: true\nport: 8080")
            .expect("Failed to write YAML");
        fs::write(root.join("readme.txt"), "This is a text file").expect("Failed to write text");

        // Capture snapshot
        let snapshot = FileSystemSnapshot::capture(root).expect("Failed to capture snapshot");

        // Verify all files are captured
        let snapshot_str = snapshot.to_snapshot_string();
        assert!(snapshot_str.contains("config.json"));
        assert!(snapshot_str.contains("settings.yaml"));
        assert!(snapshot_str.contains("readme.txt"));
    }
}
