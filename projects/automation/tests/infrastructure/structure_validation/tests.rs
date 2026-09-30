//! Unit tests for structure validation core types and configuration

#[cfg(test)]
#[allow(clippy::module_inception)]
mod tests {
    use std::fs;
    use std::io::Write;
    use tempfile::TempDir;
    use workspace_tools::infrastructure::structure_validation::config::*;
    use workspace_tools::infrastructure::structure_validation::error::*;
    use workspace_tools::infrastructure::structure_validation::report::*;

    // ============================================================================
    // Configuration Tests
    // ============================================================================

    #[test]
    fn test_language_parsing_valid() {
        assert_eq!("rust".parse::<Language>().unwrap(), Language::Rust);
        assert_eq!(
            "typescript".parse::<Language>().unwrap(),
            Language::TypeScript
        );
        assert_eq!("ts".parse::<Language>().unwrap(), Language::TypeScript);
        assert_eq!("python".parse::<Language>().unwrap(), Language::Python);
        assert_eq!("py".parse::<Language>().unwrap(), Language::Python);
        assert_eq!("go".parse::<Language>().unwrap(), Language::Go);
        assert_eq!("java".parse::<Language>().unwrap(), Language::Java);
        assert_eq!("kotlin".parse::<Language>().unwrap(), Language::Kotlin);
        assert_eq!("kt".parse::<Language>().unwrap(), Language::Kotlin);
        assert_eq!("php".parse::<Language>().unwrap(), Language::Php);
        assert_eq!("dart".parse::<Language>().unwrap(), Language::Dart);
    }

    #[test]
    fn test_language_parsing_invalid() {
        let result = "invalid".parse::<Language>();
        assert!(result.is_err());
        if let Err(e) = result {
            assert!(e.suggestion().is_some());
        }
    }

    #[test]
    fn test_language_display() {
        assert_eq!(Language::Rust.to_string(), "rust");
        assert_eq!(Language::TypeScript.to_string(), "typescript");
        assert_eq!(Language::Python.to_string(), "python");
    }

    #[test]
    fn test_workspace_config_rust_defaults() {
        let config = WorkspaceConfig::new(Language::Rust);
        assert_eq!(config.language, Language::Rust);
        assert!(config.required_directories.contains(&"src".to_string()));
        assert!(config.required_directories.contains(&"tests".to_string()));
        assert!(config.required_directories.contains(&"docs".to_string()));
    }

    #[test]
    fn test_workspace_config_typescript_defaults() {
        let config = WorkspaceConfig::new(Language::TypeScript);
        assert_eq!(config.language, Language::TypeScript);
        assert!(config.required_directories.contains(&"src".to_string()));
        assert!(config.required_directories.contains(&"tests".to_string()));
    }

    #[test]
    fn test_workspace_config_python_defaults() {
        let config = WorkspaceConfig::new(Language::Python);
        assert_eq!(config.language, Language::Python);
        assert!(config.required_directories.contains(&"src".to_string()));
    }

    #[test]
    fn test_workspace_config_go_defaults() {
        let config = WorkspaceConfig::new(Language::Go);
        assert_eq!(config.language, Language::Go);
        assert!(config.required_directories.contains(&"cmd".to_string()));
        assert!(config.required_directories.contains(&"pkg".to_string()));
    }

    #[test]
    fn test_test_config_patterns_rust() {
        let config = TestConfig::new();
        let patterns = config.patterns_for_language(&Language::Rust);
        assert!(!patterns.is_empty());
        assert!(patterns.iter().any(|p| p.contains("_test.rs")));
    }

    #[test]
    fn test_test_config_patterns_typescript() {
        let config = TestConfig::new();
        let patterns = config.patterns_for_language(&Language::TypeScript);
        assert!(!patterns.is_empty());
        assert!(patterns.iter().any(|p| p.contains("test.ts")));
    }

    #[test]
    fn test_test_config_patterns_python() {
        let config = TestConfig::new();
        let patterns = config.patterns_for_language(&Language::Python);
        assert!(!patterns.is_empty());
        assert!(patterns.iter().any(|p| p.contains("test_")));
    }

    #[test]
    fn test_documentation_config_defaults() {
        let config = DocumentationConfig::new();
        assert!(config.required_files.contains(&"README.md".to_string()));
        assert!(config
            .required_files
            .contains(&"CONTRIBUTING.md".to_string()));
        assert!(config.required_files.contains(&"CHANGELOG.md".to_string()));
    }

    #[test]
    fn test_import_config_defaults() {
        let config = ImportConfig::new();
        assert!(config.enabled);
        assert!(config.allowed_circular.is_empty());
    }

    #[test]
    fn test_structure_validation_config_creation() {
        let config = StructureValidationConfig::new(Language::Rust);
        assert_eq!(config.workspace.language, Language::Rust);
        assert!(!config.tests.patterns.is_empty());
        assert!(!config.documentation.required_files.is_empty());
        assert!(config.imports.enabled);
    }

    #[test]
    fn test_structure_validation_config_validation() {
        let config = StructureValidationConfig::default();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_structure_validation_config_invalid() {
        let mut config = StructureValidationConfig::default();
        config.workspace.required_directories.clear();
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_yaml_config_loading() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("config.yaml");

        // Create a valid YAML that matches the StructureValidationConfig structure
        let yaml_content = r#"workspace:
  language: rust
  framework: null
  required_directories:
    - src
    - tests
tests:
  patterns: {}
  expected_directory: tests
documentation:
  required_files:
    - README.md
imports:
  enabled: true
  allowed_circular: []
"#;

        let mut file = fs::File::create(&config_path).unwrap();
        file.write_all(yaml_content.as_bytes()).unwrap();

        let config = StructureValidationConfig::from_yaml_file(&config_path);
        assert!(config.is_ok());
        if let Ok(cfg) = config {
            assert_eq!(cfg.workspace.language, Language::Rust);
        }
    }

    #[test]
    fn test_yaml_config_loading_missing_file() {
        let result = StructureValidationConfig::from_yaml_file("/nonexistent/path/config.yaml");
        assert!(result.is_err());
        if let Err(e) = result {
            assert!(e.suggestion().is_some());
        }
    }

    #[test]
    fn test_json_config_loading() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("config.json");

        let json_content = r#"{
  "workspace": {
    "language": "rust",
    "required_directories": ["src", "tests"]
  },
  "tests": {
    "patterns": {},
    "expected_directory": "tests"
  },
  "documentation": {
    "required_files": ["README.md"]
  },
  "imports": {
    "enabled": true,
    "allowed_circular": []
  }
}"#;

        let mut file = fs::File::create(&config_path).unwrap();
        file.write_all(json_content.as_bytes()).unwrap();

        let config = StructureValidationConfig::from_json_file(&config_path);
        assert!(config.is_ok());
    }

    #[test]
    fn test_json_config_loading_missing_file() {
        let result = StructureValidationConfig::from_json_file("/nonexistent/path/config.json");
        assert!(result.is_err());
    }

    // ============================================================================
    // Error Handling Tests
    // ============================================================================

    #[test]
    fn test_configuration_error_creation() {
        let error = StructureValidationError::configuration("Test error");
        assert_eq!(error.exit_code(), 2);
        assert!(error.suggestion().is_none());
    }

    #[test]
    fn test_configuration_error_with_suggestion() {
        let error =
            StructureValidationError::configuration_with_suggestion("Test error", "Try this fix");
        assert_eq!(error.exit_code(), 2);
        assert_eq!(error.suggestion(), Some("Try this fix"));
    }

    #[test]
    fn test_file_system_error_creation() {
        let error = StructureValidationError::file_system("./test.txt", "File not found");
        assert_eq!(error.exit_code(), 3);
    }

    #[test]
    fn test_file_system_error_with_suggestion() {
        let error = StructureValidationError::file_system_with_suggestion(
            "./test.txt",
            "File not found",
            "Create the file",
        );
        assert_eq!(error.exit_code(), 3);
        assert_eq!(error.suggestion(), Some("Create the file"));
    }

    #[test]
    fn test_parse_error_creation() {
        let error = StructureValidationError::parse("./test.rs", 42, "Syntax error");
        assert_eq!(error.exit_code(), 4);
    }

    #[test]
    fn test_parse_error_with_suggestion() {
        let error = StructureValidationError::parse_with_suggestion(
            "./test.rs",
            42,
            "Syntax error",
            "Check syntax",
        );
        assert_eq!(error.exit_code(), 4);
        assert_eq!(error.suggestion(), Some("Check syntax"));
    }

    #[test]
    fn test_validation_error_creation() {
        let error = StructureValidationError::validation("Validation failed");
        assert_eq!(error.exit_code(), 1);
    }

    #[test]
    fn test_io_error_creation() {
        let error = StructureValidationError::io("IO error");
        assert_eq!(error.exit_code(), 3);
    }

    #[test]
    fn test_error_display() {
        let error = StructureValidationError::configuration("Test error");
        let display = format!("{}", error);
        assert!(display.contains("Configuration error"));
        assert!(display.contains("Test error"));
    }

    // ============================================================================
    // Report Types Tests
    // ============================================================================

    #[test]
    fn test_violation_creation() {
        let violation = Violation::new("missing_file", ViolationSeverity::Error, "File not found");
        assert_eq!(violation.violation_type, "missing_file");
        assert_eq!(violation.severity, ViolationSeverity::Error);
        assert_eq!(violation.message, "File not found");
        assert!(violation.location.is_none());
        assert!(violation.suggestion.is_none());
    }

    #[test]
    fn test_violation_with_location() {
        let violation = Violation::new("missing_file", ViolationSeverity::Error, "File not found")
            .with_location("./README.md");
        assert_eq!(violation.location, Some("./README.md".to_string()));
    }

    #[test]
    fn test_violation_with_suggestion() {
        let violation = Violation::new("missing_file", ViolationSeverity::Error, "File not found")
            .with_suggestion("Create the file");
        assert_eq!(violation.suggestion, Some("Create the file".to_string()));
    }

    #[test]
    fn test_violation_severity_display() {
        assert_eq!(ViolationSeverity::Warning.to_string(), "warning");
        assert_eq!(ViolationSeverity::Error.to_string(), "error");
    }

    #[test]
    fn test_validation_result_creation() {
        let result = ValidationResult::new("test_validator");
        assert_eq!(result.validator, "test_validator");
        assert_eq!(result.status, ValidationStatus::Pass);
        assert!(result.violations.is_empty());
        assert!(result.passed());
    }

    #[test]
    fn test_validation_result_add_error_violation() {
        let mut result = ValidationResult::new("test_validator");
        result.add_violation(Violation::new(
            "error",
            ViolationSeverity::Error,
            "Test error",
        ));
        assert_eq!(result.status, ValidationStatus::Fail);
        assert!(!result.passed());
        assert_eq!(result.violations.len(), 1);
    }

    #[test]
    fn test_validation_result_add_warning_violation() {
        let mut result = ValidationResult::new("test_validator");
        result.add_violation(Violation::new(
            "warning",
            ViolationSeverity::Warning,
            "Test warning",
        ));
        assert_eq!(result.status, ValidationStatus::Pass);
        assert!(result.passed());
        assert_eq!(result.violations.len(), 1);
    }

    #[test]
    fn test_validation_result_exit_code() {
        let mut result = ValidationResult::new("test_validator");
        assert_eq!(result.exit_code(), 0);

        result.add_violation(Violation::new(
            "error",
            ViolationSeverity::Error,
            "Test error",
        ));
        assert_eq!(result.exit_code(), 1);
    }

    #[test]
    fn test_validation_status_display() {
        assert_eq!(ValidationStatus::Pass.to_string(), "pass");
        assert_eq!(ValidationStatus::Fail.to_string(), "fail");
    }

    #[test]
    fn test_validation_report_creation() {
        let report = ValidationReport::new();
        assert_eq!(report.results.len(), 0);
        assert_eq!(report.overall_status, ValidationStatus::Pass);
        assert!(report.passed());
    }

    #[test]
    fn test_validation_report_add_passing_result() {
        let mut report = ValidationReport::new();
        let result = ValidationResult::new("validator1");
        report.add_result(result);

        assert_eq!(report.results.len(), 1);
        assert_eq!(report.overall_status, ValidationStatus::Pass);
        assert!(report.passed());
    }

    #[test]
    fn test_validation_report_add_failing_result() {
        let mut report = ValidationReport::new();
        let mut result = ValidationResult::new("validator1");
        result.add_violation(Violation::new(
            "error",
            ViolationSeverity::Error,
            "Test error",
        ));
        report.add_result(result);

        assert_eq!(report.results.len(), 1);
        assert_eq!(report.overall_status, ValidationStatus::Fail);
        assert!(!report.passed());
    }

    #[test]
    fn test_validation_report_violation_counts() {
        let mut report = ValidationReport::new();

        let mut result1 = ValidationResult::new("validator1");
        result1.add_violation(Violation::new("error", ViolationSeverity::Error, "Error 1"));
        report.add_result(result1);

        let mut result2 = ValidationResult::new("validator2");
        result2.add_violation(Violation::new(
            "warning",
            ViolationSeverity::Warning,
            "Warning 1",
        ));
        result2.add_violation(Violation::new("error", ViolationSeverity::Error, "Error 2"));
        report.add_result(result2);

        assert_eq!(report.violation_count(), 3);
        assert_eq!(report.error_count(), 2);
        assert_eq!(report.warning_count(), 1);
    }

    #[test]
    fn test_validation_report_exit_code() {
        let report = ValidationReport::new();
        assert_eq!(report.exit_code(), 0);

        let mut report = ValidationReport::new();
        let mut result = ValidationResult::new("validator1");
        result.add_violation(Violation::new(
            "error",
            ViolationSeverity::Error,
            "Test error",
        ));
        report.add_result(result);
        assert_eq!(report.exit_code(), 1);
    }

    #[test]
    fn test_validation_report_duration_aggregation() {
        let mut report = ValidationReport::new();

        let mut result1 = ValidationResult::new("validator1");
        result1.set_duration(std::time::Duration::from_millis(100));
        report.add_result(result1);

        let mut result2 = ValidationResult::new("validator2");
        result2.set_duration(std::time::Duration::from_millis(200));
        report.add_result(result2);

        assert_eq!(report.total_duration_ms, 300);
    }

    // ============================================================================
    // Serialization Tests
    // ============================================================================

    #[test]
    fn test_violation_serialization() {
        let violation = Violation::new("error", ViolationSeverity::Error, "Test error")
            .with_location("./test.rs")
            .with_suggestion("Fix it");

        let json = serde_json::to_string(&violation).unwrap();
        let deserialized: Violation = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.violation_type, violation.violation_type);
        assert_eq!(deserialized.severity, violation.severity);
        assert_eq!(deserialized.message, violation.message);
    }

    #[test]
    fn test_validation_result_serialization() {
        let mut result = ValidationResult::new("test_validator");
        result.add_violation(Violation::new(
            "error",
            ViolationSeverity::Error,
            "Test error",
        ));

        let json = serde_json::to_string(&result).unwrap();
        let deserialized: ValidationResult = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.validator, result.validator);
        assert_eq!(deserialized.status, result.status);
        assert_eq!(deserialized.violations.len(), result.violations.len());
    }

    #[test]
    fn test_validation_report_serialization() {
        let mut report = ValidationReport::new();
        let mut result = ValidationResult::new("validator1");
        result.add_violation(Violation::new(
            "error",
            ViolationSeverity::Error,
            "Test error",
        ));
        report.add_result(result);

        let json = serde_json::to_string(&report).unwrap();
        let deserialized: ValidationReport = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.results.len(), report.results.len());
        assert_eq!(deserialized.overall_status, report.overall_status);
    }
}
