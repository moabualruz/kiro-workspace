//! Mock implementation of CodeGenerator trait
//!
//! Provides a configurable mock for testing code generation behavior
//! without requiring actual generation infrastructure.

use workspace_tools::core::abstractions::code_generator::{
    CodeGenerator, CodeGeneratorError, CodeGeneratorResult, GeneratedFile, GenerationConfig,
    GenerationOutput, GenerationStatistics, TemplateContext, ValidationError, ValidationResults,
    ValidationWarning,
};
use async_trait::async_trait;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// Mock implementation of CodeGenerator trait
///
/// Allows configuring mock behavior for testing:
/// - Success/failure scenarios
/// - Custom output generation
/// - Validation result configuration
/// - Statistics tracking
///
/// # Example
///
/// ```ignore
/// let mock = MockCodeGenerator::new();
/// mock.set_should_fail(false);
/// mock.add_generated_file("src/main.rs", "fn main() {}");
///
/// let result = mock.generate(config, context).await;
/// assert!(result.is_ok());
/// ```
pub struct MockCodeGenerator {
    /// Whether generation should fail
    should_fail: Arc<Mutex<bool>>,
    /// Error to return if should_fail is true
    error_message: Arc<Mutex<String>>,
    /// Generated files to return
    generated_files: Arc<Mutex<Vec<GeneratedFile>>>,
    /// Validation results to return
    validation_passed: Arc<Mutex<bool>>,
    /// Validation errors to return
    validation_errors: Arc<Mutex<Vec<ValidationError>>>,
    /// Validation warnings to return
    validation_warnings: Arc<Mutex<Vec<ValidationWarning>>>,
    /// Last statistics
    last_statistics: Arc<Mutex<Option<GenerationStatistics>>>,
    /// Call count for tracking
    call_count: Arc<Mutex<usize>>,
}

impl MockCodeGenerator {
    /// Create a new mock code generator with default behavior (success)
    pub fn new() -> Self {
        Self {
            should_fail: Arc::new(Mutex::new(false)),
            error_message: Arc::new(Mutex::new("Mock generation failed".to_string())),
            generated_files: Arc::new(Mutex::new(vec![])),
            validation_passed: Arc::new(Mutex::new(true)),
            validation_errors: Arc::new(Mutex::new(vec![])),
            validation_warnings: Arc::new(Mutex::new(vec![])),
            last_statistics: Arc::new(Mutex::new(None)),
            call_count: Arc::new(Mutex::new(0)),
        }
    }

    /// Configure whether generation should fail
    pub fn set_should_fail(&self, should_fail: bool) {
        *self.should_fail.lock().unwrap() = should_fail;
    }

    /// Set the error message to return on failure
    pub fn set_error_message(&self, message: impl Into<String>) {
        *self.error_message.lock().unwrap() = message.into();
    }

    /// Add a generated file to the mock output
    pub fn add_generated_file(&self, path: impl Into<String>, content: impl Into<String>) {
        let file = GeneratedFile {
            path: PathBuf::from(path.into()),
            content: content.into(),
            source_template: "mock_template".to_string(),
            source_boilerplate: None,
            generated_at: chrono::Utc::now().to_rfc3339(),
            was_modified: false,
        };
        self.generated_files.lock().unwrap().push(file);
    }

    /// Clear all generated files
    pub fn clear_generated_files(&self) {
        self.generated_files.lock().unwrap().clear();
    }

    /// Set validation results
    pub fn set_validation_passed(&self, passed: bool) {
        *self.validation_passed.lock().unwrap() = passed;
    }

    /// Add a validation error
    pub fn add_validation_error(&self, file: impl Into<String>, message: impl Into<String>) {
        let error = ValidationError {
            file: file.into(),
            message: message.into(),
            code: "MOCK_ERROR".to_string(),
            line: None,
        };
        self.validation_errors.lock().unwrap().push(error);
    }

    /// Add a validation warning
    pub fn add_validation_warning(&self, file: impl Into<String>, message: impl Into<String>) {
        let warning = ValidationWarning {
            file: file.into(),
            message: message.into(),
            code: "MOCK_WARNING".to_string(),
            line: None,
        };
        self.validation_warnings.lock().unwrap().push(warning);
    }

    /// Get the number of times generate was called
    pub fn get_call_count(&self) -> usize {
        *self.call_count.lock().unwrap()
    }

    /// Reset call count
    pub fn reset_call_count(&self) {
        *self.call_count.lock().unwrap() = 0;
    }
}

impl Default for MockCodeGenerator {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl CodeGenerator for MockCodeGenerator {
    async fn generate(
        &self,
        _config: GenerationConfig,
        _context: TemplateContext,
    ) -> CodeGeneratorResult<GenerationOutput> {
        // Increment call count
        *self.call_count.lock().unwrap() += 1;

        // Check if should fail
        if *self.should_fail.lock().unwrap() {
            let error_msg = self.error_message.lock().unwrap().clone();
            return Err(CodeGeneratorError::generation_failed(error_msg));
        }

        // Get generated files
        let files = self.generated_files.lock().unwrap().clone();

        // Get validation results
        let validation_passed = *self.validation_passed.lock().unwrap();
        let errors = self.validation_errors.lock().unwrap().clone();
        let warnings = self.validation_warnings.lock().unwrap().clone();

        let mut violations_by_severity = HashMap::new();
        violations_by_severity.insert("error".to_string(), errors.len());
        violations_by_severity.insert("warning".to_string(), warnings.len());

        let validation_results = ValidationResults {
            passed: validation_passed,
            errors,
            warnings,
            total_files: files.len(),
            files_with_errors: if validation_passed { 0 } else { 1 },
            files_with_warnings: 0,
        };

        // Create statistics
        let statistics = GenerationStatistics {
            total_files: files.len(),
            total_lines: files.iter().map(|f| f.content.lines().count()).sum(),
            templates_applied: 1,
            boilerplates_applied: 0,
            duration_ms: 100,
            conflicts_resolved: 0,
        };

        // Store statistics
        *self.last_statistics.lock().unwrap() = Some(statistics.clone());

        Ok(GenerationOutput {
            files,
            metadata_updates: HashMap::new(),
            validation_results,
            statistics,
        })
    }

    async fn validate_config(&self, _config: &GenerationConfig) -> CodeGeneratorResult<()> {
        if *self.should_fail.lock().unwrap() {
            let error_msg = self.error_message.lock().unwrap().clone();
            return Err(CodeGeneratorError::validation_failed(error_msg));
        }
        Ok(())
    }

    async fn validate_context(&self, _context: &TemplateContext) -> CodeGeneratorResult<()> {
        if *self.should_fail.lock().unwrap() {
            let error_msg = self.error_message.lock().unwrap().clone();
            return Err(CodeGeneratorError::validation_failed(error_msg));
        }
        Ok(())
    }

    fn get_last_statistics(&self) -> Option<GenerationStatistics> {
        self.last_statistics.lock().unwrap().clone()
    }

    async fn reset(&self) -> CodeGeneratorResult<()> {
        *self.should_fail.lock().unwrap() = false;
        *self.error_message.lock().unwrap() = "Mock generation failed".to_string();
        self.generated_files.lock().unwrap().clear();
        *self.validation_passed.lock().unwrap() = true;
        self.validation_errors.lock().unwrap().clear();
        self.validation_warnings.lock().unwrap().clear();
        *self.last_statistics.lock().unwrap() = None;
        *self.call_count.lock().unwrap() = 0;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_mock_default_success() {
        let mock = MockCodeGenerator::new();
        let config = GenerationConfig::default();
        let context = TemplateContext {
            variables: HashMap::new(),
            nested: HashMap::new(),
        };

        let result = mock.generate(config, context).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_mock_can_fail() {
        let mock = MockCodeGenerator::new();
        mock.set_should_fail(true);
        mock.set_error_message("Test error");

        let config = GenerationConfig::default();
        let context = TemplateContext {
            variables: HashMap::new(),
            nested: HashMap::new(),
        };

        let result = mock.generate(config, context).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_mock_tracks_calls() {
        let mock = MockCodeGenerator::new();
        assert_eq!(mock.get_call_count(), 0);

        let config = GenerationConfig::default();
        let context = TemplateContext {
            variables: HashMap::new(),
            nested: HashMap::new(),
        };

        let _ = mock.generate(config.clone(), context.clone()).await;
        assert_eq!(mock.get_call_count(), 1);

        let _ = mock.generate(config, context).await;
        assert_eq!(mock.get_call_count(), 2);
    }

    #[tokio::test]
    async fn test_mock_generated_files() {
        let mock = MockCodeGenerator::new();
        mock.add_generated_file("src/main.rs", "fn main() {}");
        mock.add_generated_file("src/lib.rs", "pub fn lib() {}");

        let config = GenerationConfig::default();
        let context = TemplateContext {
            variables: HashMap::new(),
            nested: HashMap::new(),
        };

        let result = mock.generate(config, context).await.unwrap();
        assert_eq!(result.files.len(), 2);
        assert_eq!(result.files[0].path, PathBuf::from("src/main.rs"));
        assert_eq!(result.files[1].path, PathBuf::from("src/lib.rs"));
    }

    #[tokio::test]
    async fn test_mock_reset() {
        let mock = MockCodeGenerator::new();
        mock.set_should_fail(true);
        mock.add_generated_file("src/main.rs", "fn main() {}");

        let _ = mock.reset().await;

        assert!(!*mock.should_fail.lock().unwrap());
        assert_eq!(mock.generated_files.lock().unwrap().len(), 0);
        assert_eq!(mock.get_call_count(), 0);
    }
}
