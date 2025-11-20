//! Standards Validation Pipeline Integration
//!
//! Integrates standards validation into the code generation pipeline.
//! Validates generated code against configured standards and blocks generation
//! on critical violations.

use crate::generation::{GeneratedFile, GenerationError, GenerationResult};
use crate::standards::{
    GenerationBlocker, GenerationBlockerConfig, StandardsValidator, ValidationResult,
    ViolationSeverity, StandardDefinition, StandardRuleDefinition, StandardViolation,
};
use crate::standards::errors::StandardsEnforcementResult;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

/// Standards validation pipeline integration
pub struct StandardsValidationPipeline {
    /// Standards validator
    validator: Arc<dyn StandardsValidator>,

    /// Generation blocker
    blocker: GenerationBlocker,

    /// Language detection cache
    language_cache: HashMap<String, String>,
}

impl StandardsValidationPipeline {
    /// Create a new standards validation pipeline
    pub fn new(
        validator: Arc<dyn StandardsValidator>,
        blocker_config: GenerationBlockerConfig,
    ) -> Self {
        Self {
            validator,
            blocker: GenerationBlocker::new(blocker_config),
            language_cache: HashMap::new(),
        }
    }

    /// Create with default configuration
    pub fn with_defaults(validator: Arc<dyn StandardsValidator>) -> Self {
        Self::new(validator, GenerationBlockerConfig::default())
    }

    /// Detect language from file path
    fn detect_language(&self, file_path: &PathBuf) -> GenerationResult<String> {
        let extension = file_path
            .extension()
            .and_then(|ext| ext.to_str())
            .ok_or_else(|| {
                GenerationError::validation_failed(format!(
                    "Cannot determine language for file: {}",
                    file_path.display()
                ))
            })?;

        let language = match extension {
            "ts" | "tsx" => "typescript",
            "js" | "jsx" => "javascript",
            "py" => "python",
            "rs" => "rust",
            "go" => "go",
            "java" => "java",
            "kt" => "kotlin",
            "cs" => "csharp",
            "php" => "php",
            "rb" => "ruby",
            "swift" => "swift",
            "dart" => "dart",
            _ => {
                return Err(GenerationError::validation_failed(format!(
                    "Unsupported file extension: {}",
                    extension
                )))
            }
        };

        Ok(language.to_string())
    }

    /// Validate a single generated file
    pub fn validate_file(
        &self,
        file: &GeneratedFile,
    ) -> GenerationResult<ValidationResult> {
        let language = self.detect_language(&file.path)?;

        self.validator
            .validate_code(&file.content, &language)
            .map_err(|e| {
                GenerationError::validation_failed(format!(
                    "Standards validation failed for {}: {}",
                    file.path.display(),
                    e
                ))
            })
    }

    /// Validate all generated files
    pub fn validate_files(
        &self,
        files: &[GeneratedFile],
    ) -> GenerationResult<PipelineValidationResult> {
        let mut all_violations = Vec::new();
        let mut file_results = HashMap::new();
        let mut total_files = 0;
        let mut files_with_violations = 0;

        for file in files {
            total_files += 1;

            match self.validate_file(file) {
                Ok(result) => {
                    if !result.violations.is_empty() {
                        files_with_violations += 1;
                        all_violations.extend(result.violations.clone());
                    }
                    file_results.insert(file.path.clone(), result);
                }
                Err(e) => {
                    return Err(e);
                }
            }
        }

        // Check if generation should be blocked
        let should_block = self.blocker.should_block(&all_violations);
        let blocking_reason = self.blocker.get_blocking_reason(&all_violations);

        // Generate violation summary
        let summary = self.blocker.get_violation_summary(&all_violations);

        Ok(PipelineValidationResult {
            passed: !should_block,
            total_files,
            files_with_violations,
            total_violations: all_violations.len(),
            violations: all_violations,
            file_results,
            summary,
            blocking_reason,
        })
    }

    /// Get violation report for display
    pub fn generate_violation_report(
        &self,
        result: &PipelineValidationResult,
    ) -> String {
        let mut report = String::new();

        report.push_str("Standards Validation Report\n");
        report.push_str("============================\n\n");

        report.push_str(&format!(
            "Total Files: {}\n",
            result.total_files
        ));
        report.push_str(&format!(
            "Files with Violations: {}\n",
            result.files_with_violations
        ));
        report.push_str(&format!(
            "Total Violations: {}\n\n",
            result.total_violations
        ));

        report.push_str(&format!(
            "Critical: {}\n",
            result.summary.critical
        ));
        report.push_str(&format!(
            "Errors: {}\n",
            result.summary.errors
        ));
        report.push_str(&format!(
            "Warnings: {}\n",
            result.summary.warnings
        ));
        report.push_str(&format!(
            "Info: {}\n\n",
            result.summary.info
        ));

        if result.summary.should_block {
            report.push_str("Status: BLOCKED\n");
            if let Some(reason) = &result.blocking_reason {
                report.push_str(&format!("Reason: {}\n", reason));
            }
        } else if result.total_violations > 0 {
            report.push_str("Status: ALLOWED WITH WARNINGS\n");
        } else {
            report.push_str("Status: PASSED\n");
        }

        report.push_str("\n");

        // Group violations by file
        let mut violations_by_file: HashMap<PathBuf, Vec<_>> = HashMap::new();
        for violation in &result.violations {
            violations_by_file
                .entry(PathBuf::from(&violation.location.file))
                .or_insert_with(Vec::new)
                .push(violation);
        }

        // Sort files by path
        let mut files: Vec<_> = violations_by_file.keys().collect();
        files.sort();

        for file_path in files {
            let violations = &violations_by_file[file_path];
            report.push_str(&format!("\nFile: {}\n", file_path.display()));
            report.push_str(&format!("Violations: {}\n", violations.len()));

            for violation in violations {
                let severity_str = match violation.severity {
                    ViolationSeverity::Critical => "CRITICAL",
                    ViolationSeverity::Error => "ERROR",
                    ViolationSeverity::Warning => "WARNING",
                    ViolationSeverity::Info => "INFO",
                };

                report.push_str(&format!(
                    "  [{}] {}:{} - {} ({})\n",
                    severity_str,
                    violation.location.line,
                    violation.location.column,
                    violation.message,
                    violation.rule_id
                ));
            }
        }

        report
    }

    /// Check if generation should be blocked
    pub fn should_block_generation(&self, result: &PipelineValidationResult) -> bool {
        result.summary.should_block
    }

    /// Get error message for blocked generation
    pub fn get_error_message(&self, result: &PipelineValidationResult) -> String {
        if let Some(reason) = &result.blocking_reason {
            format!("Generation blocked: {}", reason)
        } else {
            "Generation blocked due to standards violations".to_string()
        }
    }
}

/// Result of pipeline validation
#[derive(Debug, Clone)]
pub struct PipelineValidationResult {
    /// Whether validation passed
    pub passed: bool,

    /// Total files validated
    pub total_files: usize,

    /// Files with violations
    pub files_with_violations: usize,

    /// Total violations found
    pub total_violations: usize,

    /// All violations
    pub violations: Vec<crate::standards::StandardViolation>,

    /// Results per file
    pub file_results: HashMap<PathBuf, ValidationResult>,

    /// Violation summary
    pub summary: crate::standards::generation_blocker::ViolationSummary,

    /// Reason for blocking (if blocked)
    pub blocking_reason: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::CodeLocation;

    struct MockValidator;

    impl StandardsValidator for MockValidator {
        fn validate_code(
            &self,
            _code: &str,
            _language: &str,
        ) -> StandardsEnforcementResult<ValidationResult> {
            Ok(ValidationResult::new())
        }

        fn validate_against_standard(
            &self,
            _code: &str,
            _standard: &StandardDefinition,
        ) -> StandardsEnforcementResult<Vec<StandardViolation>> {
            Ok(Vec::new())
        }

        fn validate_rule(
            &self,
            _code: &str,
            _standard_id: &str,
            _standard_name: &str,
            _rule: &StandardRuleDefinition,
        ) -> StandardsEnforcementResult<Vec<StandardViolation>> {
            Ok(Vec::new())
        }
    }

    #[test]
    fn test_detect_language_typescript() {
        let pipeline = StandardsValidationPipeline::with_defaults(Arc::new(MockValidator));
        let path = PathBuf::from("src/services/user.service.ts");
        let language = pipeline.detect_language(&path).unwrap();
        assert_eq!(language, "typescript");
    }

    #[test]
    fn test_detect_language_python() {
        let pipeline = StandardsValidationPipeline::with_defaults(Arc::new(MockValidator));
        let path = PathBuf::from("src/models/user.py");
        let language = pipeline.detect_language(&path).unwrap();
        assert_eq!(language, "python");
    }

    #[test]
    fn test_detect_language_rust() {
        let pipeline = StandardsValidationPipeline::with_defaults(Arc::new(MockValidator));
        let path = PathBuf::from("src/lib.rs");
        let language = pipeline.detect_language(&path).unwrap();
        assert_eq!(language, "rust");
    }

    #[test]
    fn test_detect_language_unsupported() {
        let pipeline = StandardsValidationPipeline::with_defaults(Arc::new(MockValidator));
        let path = PathBuf::from("src/file.unknown");
        let result = pipeline.detect_language(&path);
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_files_no_violations() {
        let pipeline = StandardsValidationPipeline::with_defaults(Arc::new(MockValidator));
        let files = vec![GeneratedFile {
            path: PathBuf::from("src/test.ts"),
            content: "const x = 1;".to_string(),
            source_template: "test".to_string(),
            source_boilerplate: None,
            generated_at: "2024-01-01T00:00:00Z".to_string(),
            was_modified: false,
        }];

        let result = pipeline.validate_files(&files).unwrap();
        assert!(result.passed);
        assert_eq!(result.total_files, 1);
        assert_eq!(result.total_violations, 0);
    }

    #[test]
    fn test_generate_violation_report() {
        let pipeline = StandardsValidationPipeline::with_defaults(Arc::new(MockValidator));
        let result = PipelineValidationResult {
            passed: true,
            total_files: 1,
            files_with_violations: 0,
            total_violations: 0,
            violations: Vec::new(),
            file_results: HashMap::new(),
            summary: crate::standards::generation_blocker::ViolationSummary {
                total: 0,
                critical: 0,
                errors: 0,
                warnings: 0,
                info: 0,
                should_block: false,
            },
            blocking_reason: None,
        };

        let report = pipeline.generate_violation_report(&result);
        assert!(report.contains("Standards Validation Report"));
        assert!(report.contains("PASSED"));
    }
}
