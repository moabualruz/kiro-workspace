//! Mock implementation of StandardsValidator trait
//!
//! Provides a configurable mock for testing standards validation behavior
//! without requiring actual validation infrastructure.

use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use workspace_tools::core::abstractions::standards_validator::{
    CodeLocation, StandardDefinition, StandardRuleDefinition, StandardViolation,
    StandardsValidator, StandardsValidatorError, StandardsValidatorResult, ValidationResult,
    ViolationSeverity,
};

/// Mock implementation of StandardsValidator trait
///
/// Allows configuring mock behavior for testing:
/// - Success/failure scenarios
/// - Custom violations
/// - Standards configuration
/// - Validation result configuration
///
/// # Example
///
/// ```ignore
/// let mock = MockStandardsValidator::new();
/// mock.set_validation_passed(false);
/// mock.add_violation("NAMING_CONVENTION", "Variable name should be snake_case");
///
/// let result = mock.validate_code("let MyVar = 5;", "rust", "main.rs").await;
/// assert!(!result.unwrap().passed);
/// ```
pub struct MockStandardsValidator {
    /// Whether validation should pass
    validation_passed: Arc<Mutex<bool>>,
    /// Violations to return
    violations: Arc<Mutex<Vec<StandardViolation>>>,
    /// Standards to return
    standards: Arc<Mutex<Vec<StandardDefinition>>>,
    /// Whether to fail on load_standards
    should_fail_load: Arc<Mutex<bool>>,
    /// Call count for tracking
    call_count: Arc<Mutex<usize>>,
}

impl MockStandardsValidator {
    /// Create a new mock standards validator with default behavior (pass)
    pub fn new() -> Self {
        Self {
            validation_passed: Arc::new(Mutex::new(true)),
            violations: Arc::new(Mutex::new(vec![])),
            standards: Arc::new(Mutex::new(vec![])),
            should_fail_load: Arc::new(Mutex::new(false)),
            call_count: Arc::new(Mutex::new(0)),
        }
    }

    /// Set whether validation should pass
    pub fn set_validation_passed(&self, passed: bool) {
        *self.validation_passed.lock().unwrap() = passed;
    }

    /// Add a violation to the mock output
    pub fn add_violation(
        &self,
        standard_id: impl Into<String>,
        standard_name: impl Into<String>,
        rule_id: impl Into<String>,
        rule_name: impl Into<String>,
        message: impl Into<String>,
        severity: ViolationSeverity,
    ) {
        let violation = StandardViolation {
            standard_id: standard_id.into(),
            standard_name: standard_name.into(),
            rule_id: rule_id.into(),
            rule_name: rule_name.into(),
            message: message.into(),
            severity,
            location: CodeLocation::new("test.rs", 1, 1, "test code"),
            suggested_fix: None,
        };
        self.violations.lock().unwrap().push(violation);
    }

    /// Clear all violations
    pub fn clear_violations(&self) {
        self.violations.lock().unwrap().clear();
    }

    /// Add a standard definition
    pub fn add_standard(&self, standard: StandardDefinition) {
        self.standards.lock().unwrap().push(standard);
    }

    /// Set whether load_standards should fail
    pub fn set_should_fail_load(&self, should_fail: bool) {
        *self.should_fail_load.lock().unwrap() = should_fail;
    }

    /// Get the number of times validate_code was called
    pub fn get_call_count(&self) -> usize {
        *self.call_count.lock().unwrap()
    }

    /// Reset call count
    pub fn reset_call_count(&self) {
        *self.call_count.lock().unwrap() = 0;
    }
}

impl Default for MockStandardsValidator {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl StandardsValidator for MockStandardsValidator {
    async fn validate_code(
        &self,
        _code: &str,
        _language: &str,
        _file_path: &str,
    ) -> StandardsValidatorResult<ValidationResult> {
        // Increment call count
        *self.call_count.lock().unwrap() += 1;

        let passed = *self.validation_passed.lock().unwrap();
        let violations = self.violations.lock().unwrap().clone();

        let mut violations_by_severity = HashMap::new();
        for violation in &violations {
            let severity_str = match violation.severity {
                ViolationSeverity::Error => "error",
                ViolationSeverity::Warning => "warning",
                ViolationSeverity::Info => "info",
            };
            *violations_by_severity
                .entry(severity_str.to_string())
                .or_insert(0) += 1;
        }

        Ok(ValidationResult {
            passed,
            violations: violations.clone(),
            total_violations: violations.len(),
            violations_by_severity,
        })
    }

    async fn validate_against_standard(
        &self,
        _code: &str,
        _standard: &StandardDefinition,
        _file_path: &str,
    ) -> StandardsValidatorResult<Vec<StandardViolation>> {
        Ok(self.violations.lock().unwrap().clone())
    }

    async fn validate_rule(
        &self,
        _code: &str,
        _standard_id: &str,
        _standard_name: &str,
        _rule: &StandardRuleDefinition,
        _file_path: &str,
    ) -> StandardsValidatorResult<Vec<StandardViolation>> {
        Ok(self.violations.lock().unwrap().clone())
    }

    async fn load_standards(&self, _config_path: &str) -> StandardsValidatorResult<()> {
        if *self.should_fail_load.lock().unwrap() {
            return Err(StandardsValidatorError::configuration_error(
                "Mock load_standards failed",
            ));
        }
        Ok(())
    }

    fn get_standards(&self) -> Vec<StandardDefinition> {
        self.standards.lock().unwrap().clone()
    }

    async fn reset(&self) -> StandardsValidatorResult<()> {
        *self.validation_passed.lock().unwrap() = true;
        self.violations.lock().unwrap().clear();
        self.standards.lock().unwrap().clear();
        *self.should_fail_load.lock().unwrap() = false;
        *self.call_count.lock().unwrap() = 0;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_mock_default_pass() {
        let mock = MockStandardsValidator::new();
        let result = mock.validate_code("let x = 5;", "rust", "main.rs").await;
        assert!(result.is_ok());
        assert!(result.unwrap().passed);
    }

    #[tokio::test]
    async fn test_mock_can_fail() {
        let mock = MockStandardsValidator::new();
        mock.set_validation_passed(false);

        let result = mock.validate_code("let x = 5;", "rust", "main.rs").await;
        assert!(result.is_ok());
        assert!(!result.unwrap().passed);
    }

    #[tokio::test]
    async fn test_mock_tracks_calls() {
        let mock = MockStandardsValidator::new();
        assert_eq!(mock.get_call_count(), 0);

        let _ = mock.validate_code("let x = 5;", "rust", "main.rs").await;
        assert_eq!(mock.get_call_count(), 1);

        let _ = mock.validate_code("let y = 10;", "rust", "lib.rs").await;
        assert_eq!(mock.get_call_count(), 2);
    }

    #[tokio::test]
    async fn test_mock_violations() {
        let mock = MockStandardsValidator::new();
        mock.set_validation_passed(false);
        mock.add_violation(
            "NAMING",
            "Naming Convention",
            "SNAKE_CASE",
            "Snake Case Rule",
            "Variable should be snake_case",
            ViolationSeverity::Error,
        );

        let result = mock
            .validate_code("let MyVar = 5;", "rust", "main.rs")
            .await
            .unwrap();
        assert_eq!(result.violations.len(), 1);
        assert_eq!(result.total_violations, 1);
    }

    #[tokio::test]
    async fn test_mock_load_standards() {
        let mock = MockStandardsValidator::new();
        let result = mock.load_standards("config.yaml").await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_mock_load_standards_fail() {
        let mock = MockStandardsValidator::new();
        mock.set_should_fail_load(true);

        let result = mock.load_standards("config.yaml").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_mock_reset() {
        let mock = MockStandardsValidator::new();
        mock.set_validation_passed(false);
        mock.add_violation(
            "NAMING",
            "Naming Convention",
            "SNAKE_CASE",
            "Snake Case Rule",
            "Variable should be snake_case",
            ViolationSeverity::Error,
        );

        let _ = mock.reset().await;

        assert!(*mock.validation_passed.lock().unwrap());
        assert_eq!(mock.violations.lock().unwrap().len(), 0);
        assert_eq!(mock.get_call_count(), 0);
    }
}
