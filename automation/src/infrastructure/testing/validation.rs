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
use crate::infrastructure::testing::SnapshotResult;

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

