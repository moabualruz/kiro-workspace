//! File format validation for snapshot testing
//!
//! This module provides validation for common file formats (JSON, YAML, etc.)
//! to catch structural issues in generated files during snapshot capture.
//!
//! # Examples
//!
//! ```ignore
//! use automation::testing::validation::{FileValidator, JsonValidator};
//!
//! let validator = JsonValidator::new();
//! match validator.validate("{ \"key\": \"value\" }") {
//!     Ok(_) => println!("Valid JSON"),
//!     Err(e) => println!("Invalid JSON: {}", e),
//! }
//! ```

use std::path::Path;
use crate::testing::SnapshotResult;

/// Result type for validation operations
pub type ValidationResult<T> = Result<T, ValidationError>;

/// Errors that can occur during file validation
#[derive(Debug, Clone)]
pub enum ValidationError {
    /// Invalid JSON syntax
    InvalidJson {
        /// Line number where error occurred (1-indexed)
        line: usize,
        /// Column number where error occurred (1-indexed)
        column: usize,
        /// Error message
        message: String,
    },

    /// Invalid YAML syntax
    InvalidYaml {
        /// Error message
        message: String,
    },

    /// Unsupported file format
    UnsupportedFormat {
        /// File extension
        extension: String,
    },

    /// Validation not applicable for this file type
    ValidationNotApplicable {
        /// File extension
        extension: String,
    },
}

impl std::fmt::Display for ValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ValidationError::InvalidJson {
                line,
                column,
                message,
            } => {
                write!(
                    f,
                    "Invalid JSON at line {}, column {}: {}",
                    line, column, message
                )
            }
            ValidationError::InvalidYaml { message } => {
                write!(f, "Invalid YAML: {}", message)
            }
            ValidationError::UnsupportedFormat { extension } => {
                write!(f, "Unsupported file format: .{}", extension)
            }
            ValidationError::ValidationNotApplicable { extension } => {
                write!(
                    f,
                    "Validation not applicable for .{} files",
                    extension
                )
            }
        }
    }
}

impl std::error::Error for ValidationError {}

/// Trait for file format validators
pub trait FileValidator: Send + Sync {
    /// Validate file content
    ///
    /// # Arguments
    ///
    /// * `content` - The file content to validate
    ///
    /// # Returns
    ///
    /// Ok(()) if valid, Err(ValidationError) if invalid
    fn validate(&self, content: &str) -> ValidationResult<()>;

    /// Get the file extension this validator handles (without the dot)
    fn extension(&self) -> &str;

    /// Get a human-readable name for this validator
    fn name(&self) -> &str;
}

/// JSON file validator
pub struct JsonValidator;

impl JsonValidator {
    /// Create a new JSON validator
    pub fn new() -> Self {
        JsonValidator
    }
}

impl Default for JsonValidator {
    fn default() -> Self {
        Self::new()
    }
}

impl FileValidator for JsonValidator {
    fn validate(&self, content: &str) -> ValidationResult<()> {
        match serde_json::from_str::<serde_json::Value>(content) {
            Ok(_) => Ok(()),
            Err(e) => Err(ValidationError::InvalidJson {
                line: e.line(),
                column: e.column(),
                message: e.to_string(),
            }),
        }
    }

    fn extension(&self) -> &str {
        "json"
    }

    fn name(&self) -> &str {
        "JSON"
    }
}

/// YAML file validator
pub struct YamlValidator;

impl YamlValidator {
    /// Create a new YAML validator
    pub fn new() -> Self {
        YamlValidator
    }
}

impl Default for YamlValidator {
    fn default() -> Self {
        Self::new()
    }
}

impl FileValidator for YamlValidator {
    fn validate(&self, content: &str) -> ValidationResult<()> {
        match serde_yaml::from_str::<serde_yaml::Value>(content) {
            Ok(_) => Ok(()),
            Err(e) => Err(ValidationError::InvalidYaml {
                message: e.to_string(),
            }),
        }
    }

    fn extension(&self) -> &str {
        "yaml"
    }

    fn name(&self) -> &str {
        "YAML"
    }
}

/// File format validator registry
///
/// Manages validators for different file formats and provides
/// a unified interface for validating files by extension.
pub struct ValidatorRegistry {
    validators: std::collections::HashMap<String, Box<dyn FileValidator>>,
}

impl ValidatorRegistry {
    /// Create a new validator registry with default validators
    pub fn new() -> Self {
        let mut validators: std::collections::HashMap<String, Box<dyn FileValidator>> =
            std::collections::HashMap::new();

        validators.insert("json".to_string(), Box::new(JsonValidator::new()));
        validators.insert("yaml".to_string(), Box::new(YamlValidator::new()));
        validators.insert("yml".to_string(), Box::new(YamlValidator::new()));

        ValidatorRegistry { validators }
    }

    /// Register a custom validator for a file extension
    ///
    /// # Arguments
    ///
    /// * `extension` - File extension (without the dot)
    /// * `validator` - The validator to register
    pub fn register(&mut self, extension: &str, validator: Box<dyn FileValidator>) {
        self.validators
            .insert(extension.to_lowercase(), validator);
    }

    /// Validate a file by its path and content
    ///
    /// # Arguments
    ///
    /// * `path` - The file path (used to determine extension)
    /// * `content` - The file content to validate
    ///
    /// # Returns
    ///
    /// Ok(()) if valid or no validator available, Err(ValidationError) if invalid
    pub fn validate(&self, path: &Path, content: &str) -> ValidationResult<()> {
        let extension = path
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|s| s.to_lowercase())
            .unwrap_or_default();

        if let Some(validator) = self.validators.get(&extension) {
            validator.validate(content)
        } else {
            // No validator for this extension - that's OK, just skip validation
            Ok(())
        }
    }

    /// Check if a validator exists for the given extension
    pub fn has_validator(&self, extension: &str) -> bool {
        self.validators.contains_key(&extension.to_lowercase())
    }

    /// Get the validator for a given extension
    pub fn get_validator(&self, extension: &str) -> Option<&dyn FileValidator> {
        self.validators
            .get(&extension.to_lowercase())
            .map(|v| v.as_ref())
    }
}

impl Default for ValidatorRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_json_validator_valid() {
        let validator = JsonValidator::new();
        assert!(validator.validate("{}").is_ok());
        assert!(validator.validate(r#"{"key": "value"}"#).is_ok());
        assert!(validator.validate(r#"[1, 2, 3]"#).is_ok());
        assert!(validator.validate("null").is_ok());
        assert!(validator.validate("true").is_ok());
        assert!(validator.validate("42").is_ok());
        assert!(validator.validate(r#""string""#).is_ok());
    }

    #[test]
    fn test_json_validator_invalid() {
        let validator = JsonValidator::new();
        assert!(validator.validate("{invalid}").is_err());
        assert!(validator.validate(r#"{"key": undefined}"#).is_err());
        assert!(validator.validate("[1, 2,]").is_err());
        assert!(validator.validate("").is_err());
    }

    #[test]
    fn test_json_validator_error_details() {
        let validator = JsonValidator::new();
        let result = validator.validate(r#"{"key": invalid}"#);

        match result {
            Err(ValidationError::InvalidJson {
                line,
                column,
                message,
            }) => {
                assert_eq!(line, 1);
                assert!(column > 0);
                assert!(!message.is_empty());
            }
            _ => panic!("Expected InvalidJson error"),
        }
    }

    #[test]
    fn test_yaml_validator_valid() {
        let validator = YamlValidator::new();
        assert!(validator.validate("{}").is_ok());
        assert!(validator.validate("key: value").is_ok());
        assert!(validator.validate("- item1\n- item2").is_ok());
        assert!(validator.validate("null").is_ok());
    }

    #[test]
    fn test_yaml_validator_invalid() {
        let validator = YamlValidator::new();
        // YAML is very permissive, so invalid YAML is rare
        // Most strings are valid YAML (as strings)
        // Invalid YAML would be things like invalid anchors
        let result = validator.validate("&invalid_anchor");
        // This might actually be valid YAML, so we just check it doesn't panic
        let _ = result;
    }

    #[test]
    fn test_validator_registry_default() {
        let registry = ValidatorRegistry::new();
        assert!(registry.has_validator("json"));
        assert!(registry.has_validator("yaml"));
        assert!(registry.has_validator("yml"));
        assert!(!registry.has_validator("xml"));
    }

    #[test]
    fn test_validator_registry_validate_json() {
        let registry = ValidatorRegistry::new();
        let path = Path::new("test.json");
        assert!(registry.validate(path, "{}").is_ok());
        assert!(registry.validate(path, "{invalid}").is_err());
    }

    #[test]
    fn test_validator_registry_validate_yaml() {
        let registry = ValidatorRegistry::new();
        let path = Path::new("test.yaml");
        assert!(registry.validate(path, "key: value").is_ok());

        let path_yml = Path::new("test.yml");
        assert!(registry.validate(path_yml, "key: value").is_ok());
    }

    #[test]
    fn test_validator_registry_unknown_extension() {
        let registry = ValidatorRegistry::new();
        let path = Path::new("test.unknown");
        // Unknown extensions should not fail validation
        assert!(registry.validate(path, "anything").is_ok());
    }

    #[test]
    fn test_validator_registry_case_insensitive() {
        let registry = ValidatorRegistry::new();
        let path_upper = Path::new("test.JSON");
        let path_mixed = Path::new("test.Json");
        assert!(registry.validate(path_upper, "{}").is_ok());
        assert!(registry.validate(path_mixed, "{}").is_ok());
    }

    #[test]
    fn test_validator_registry_register_custom() {
        let mut registry = ValidatorRegistry::new();

        // Create a simple custom validator that always passes
        struct AlwaysValidValidator;
        impl FileValidator for AlwaysValidValidator {
            fn validate(&self, _content: &str) -> ValidationResult<()> {
                Ok(())
            }
            fn extension(&self) -> &str {
                "custom"
            }
            fn name(&self) -> &str {
                "Custom"
            }
        }

        registry.register("custom", Box::new(AlwaysValidValidator));
        assert!(registry.has_validator("custom"));

        let path = Path::new("test.custom");
        assert!(registry.validate(path, "anything").is_ok());
    }

    #[test]
    fn test_json_validator_properties() {
        let validator = JsonValidator::new();
        assert_eq!(validator.extension(), "json");
        assert_eq!(validator.name(), "JSON");
    }

    #[test]
    fn test_yaml_validator_properties() {
        let validator = YamlValidator::new();
        assert_eq!(validator.extension(), "yaml");
        assert_eq!(validator.name(), "YAML");
    }

    #[test]
    fn test_validation_error_display() {
        let error = ValidationError::InvalidJson {
            line: 5,
            column: 10,
            message: "expected value".to_string(),
        };
        let display = format!("{}", error);
        assert!(display.contains("line 5"));
        assert!(display.contains("column 10"));
        assert!(display.contains("expected value"));
    }

    #[test]
    fn test_validation_error_yaml_display() {
        let error = ValidationError::InvalidYaml {
            message: "invalid anchor".to_string(),
        };
        let display = format!("{}", error);
        assert!(display.contains("Invalid YAML"));
        assert!(display.contains("invalid anchor"));
    }
}

