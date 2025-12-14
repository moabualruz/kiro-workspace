//! Code generation abstraction
//!
//! Defines the trait-based abstraction for code generation operations.
//! This allows high-level modules to depend on the abstraction rather than
//! concrete implementations like `GenerationOrchestrator`.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// Error type for code generation operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeGeneratorError {
    /// Error message
    pub message: String,
    /// Error code for categorization
    pub code: String,
}

impl CodeGeneratorError {
    /// Create a new code generator error
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
        }
    }

    /// Create a validation error
    pub fn validation_failed(message: impl Into<String>) -> Self {
        Self::new("VALIDATION_FAILED", message)
    }

    /// Create a generation error
    pub fn generation_failed(message: impl Into<String>) -> Self {
        Self::new("GENERATION_FAILED", message)
    }

    /// Create a template error
    pub fn template_error(message: impl Into<String>) -> Self {
        Self::new("TEMPLATE_ERROR", message)
    }

    /// Create a boilerplate error
    pub fn boilerplate_error(message: impl Into<String>) -> Self {
        Self::new("BOILERPLATE_ERROR", message)
    }
}

impl std::fmt::Display for CodeGeneratorError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}] {}", self.code, self.message)
    }
}

impl std::error::Error for CodeGeneratorError {}

/// Result type for code generation operations
pub type CodeGeneratorResult<T> = Result<T, CodeGeneratorError>;

/// Generated file with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedFile {
    /// File path relative to project root
    pub path: PathBuf,
    /// File content
    pub content: String,
    /// Template that generated this file
    pub source_template: String,
    /// Boilerplate that generated this file (if any)
    pub source_boilerplate: Option<String>,
    /// Generation timestamp
    pub generated_at: String,
    /// Whether file was modified from template
    pub was_modified: bool,
}

/// Generation configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerationConfig {
    /// Project ID for generation
    pub project_id: String,
    /// Whether to validate output
    pub validate_output: bool,
    /// Whether to update metadata
    pub update_metadata: bool,
    /// Whether to create audit trail
    pub create_audit_trail: bool,
    /// Maximum number of retries on failure
    pub max_retries: u32,
    /// Whether to rollback on validation failure
    pub rollback_on_validation_failure: bool,
}

impl Default for GenerationConfig {
    fn default() -> Self {
        Self {
            project_id: String::new(),
            validate_output: true,
            update_metadata: true,
            create_audit_trail: true,
            max_retries: 3,
            rollback_on_validation_failure: true,
        }
    }
}

/// Template context for generation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateContext {
    /// Context variables for placeholder substitution
    pub variables: HashMap<String, String>,
    /// Nested context for complex substitutions
    pub nested: HashMap<String, HashMap<String, String>>,
}

/// Validation results from generation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResults {
    /// Whether validation passed
    pub passed: bool,
    /// Validation errors
    pub errors: Vec<ValidationError>,
    /// Validation warnings
    pub warnings: Vec<ValidationWarning>,
    /// Total files validated
    pub total_files: usize,
    /// Files with errors
    pub files_with_errors: usize,
    /// Files with warnings
    pub files_with_warnings: usize,
}

/// Validation error
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationError {
    /// File path
    pub file: String,
    /// Error message
    pub message: String,
    /// Error code
    pub code: String,
    /// Line number (if applicable)
    pub line: Option<usize>,
}

/// Validation warning
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationWarning {
    /// File path
    pub file: String,
    /// Warning message
    pub message: String,
    /// Warning code
    pub code: String,
    /// Line number (if applicable)
    pub line: Option<usize>,
}

/// Generation statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerationStatistics {
    /// Total files generated
    pub total_files: usize,
    /// Total lines of code generated
    pub total_lines: usize,
    /// Templates applied
    pub templates_applied: usize,
    /// Boilerplates applied
    pub boilerplates_applied: usize,
    /// Generation duration in milliseconds
    pub duration_ms: u64,
    /// Conflicts resolved
    pub conflicts_resolved: usize,
}

/// Generation output containing all generated artifacts
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerationOutput {
    /// Generated files
    pub files: Vec<GeneratedFile>,
    /// Metadata updates to apply
    pub metadata_updates: HashMap<String, serde_json::Value>,
    /// Validation results
    pub validation_results: ValidationResults,
    /// Generation statistics
    pub statistics: GenerationStatistics,
}

/// Trait abstraction for code generation operations
///
/// This trait defines the contract for code generation, allowing high-level modules
/// to depend on this abstraction rather than concrete implementations.
///
/// # Example
///
/// ```ignore
/// use crate::core::abstractions::CodeGenerator;
/// use std::sync::Arc;
///
/// async fn generate_project(
///     generator: Arc<dyn CodeGenerator>,
///     config: GenerationConfig,
/// ) -> Result<(), Box<dyn std::error::Error>> {
///     let output = generator.generate(config).await?;
///     println!("Generated {} files", output.files.len());
///     Ok(())
/// }
/// ```
#[async_trait]
pub trait CodeGenerator: Send + Sync {
    /// Execute the code generation pipeline
    ///
    /// This method orchestrates the complete generation process:
    /// 1. Input validation
    /// 2. Template loading
    /// 3. Conflict resolution
    /// 4. Template application
    /// 5. Boilerplate application
    /// 6. Output validation
    /// 7. Metadata updates
    /// 8. Audit trail creation
    ///
    /// # Arguments
    ///
    /// * `config` - Generation configuration
    /// * `context` - Template context with project information
    ///
    /// # Returns
    ///
    /// Returns `GenerationOutput` containing all generated files, metadata updates,
    /// validation results, and statistics.
    ///
    /// # Errors
    ///
    /// Returns `CodeGeneratorError` if:
    /// - Input validation fails
    /// - Template loading fails
    /// - Conflict resolution fails
    /// - Template application fails
    /// - Output validation fails (if configured)
    /// - Metadata updates fail
    async fn generate(
        &self,
        config: GenerationConfig,
        context: TemplateContext,
    ) -> CodeGeneratorResult<GenerationOutput>;

    /// Validate generation configuration
    ///
    /// Checks that the configuration is valid before generation begins.
    ///
    /// # Arguments
    ///
    /// * `config` - Configuration to validate
    ///
    /// # Errors
    ///
    /// Returns `CodeGeneratorError` if configuration is invalid.
    async fn validate_config(&self, config: &GenerationConfig) -> CodeGeneratorResult<()>;

    /// Validate template context
    ///
    /// Checks that the template context is valid and complete.
    ///
    /// # Arguments
    ///
    /// * `context` - Context to validate
    ///
    /// # Errors
    ///
    /// Returns `CodeGeneratorError` if context is invalid.
    async fn validate_context(&self, context: &TemplateContext) -> CodeGeneratorResult<()>;

    /// Get generation statistics for the last generation
    ///
    /// Returns statistics about the most recent generation operation.
    /// Returns `None` if no generation has been performed yet.
    fn get_last_statistics(&self) -> Option<GenerationStatistics>;

    /// Reset the generator state
    ///
    /// Clears any cached state from previous generations.
    async fn reset(&self) -> CodeGeneratorResult<()>;
}
