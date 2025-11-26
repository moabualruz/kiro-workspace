//! StandardsValidator trait implementation
//!
//! This module provides the implementation of the StandardsValidator trait
//! for standards validation operations, enabling dependency injection.

use crate::core::abstractions::standards_validator::{
    StandardDefinition, StandardRuleDefinition, StandardViolation, StandardsValidator,
    StandardsValidatorError, StandardsValidatorResult, ValidationResult, ViolationSeverity,
    CodeLocation,
};
use async_trait::async_trait;
use std::collections::HashMap;
use tokio::sync::Mutex;

/// Wrapper to make standards validation implement StandardsValidator
pub struct StandardsValidatorAdapter {
    standards: Mutex<Vec<StandardDefinition>>,
    loaded: Mutex<bool>,
}

impl StandardsValidatorAdapter {
    /// Create a new StandardsValidator adapter
    pub fn new() -> Self {
        Self {
            standards: Mutex::new(Vec::new()),
            loaded: Mutex::new(false),
        }
    }

    /// Create a new StandardsValidator adapter with initial standards
    pub fn with_standards(standards: Vec<StandardDefinition>) -> Self {
        Self {
            standards: Mutex::new(standards),
            loaded: Mutex::new(true),
        }
    }
}

impl Default for StandardsValidatorAdapter {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl StandardsValidator for StandardsValidatorAdapter {
    async fn validate_code(
        &self,
        code: &str,
        _language: &str,
        file_path: &str,
    ) -> StandardsValidatorResult<ValidationResult> {
        let standards = self.standards.lock().await;

        if standards.is_empty() {
            return Err(StandardsValidatorError::configuration_error(
                "No standards loaded. Call load_standards first.",
            ));
        }

        let mut all_violations = Vec::new();
        let mut violations_by_severity: HashMap<String, usize> = HashMap::new();

        // Validate against each standard
        for standard in standards.iter() {
            let violations = self
                .validate_against_standard(code, standard, file_path)
                .await?;

            for violation in violations {
                let severity_key = match violation.severity {
                    ViolationSeverity::Error => "error",
                    ViolationSeverity::Warning => "warning",
                    ViolationSeverity::Info => "info",
                };

                *violations_by_severity.entry(severity_key.to_string()).or_insert(0) += 1;
                all_violations.push(violation);
            }
        }

        let passed = all_violations.iter().all(|v| v.severity != ViolationSeverity::Error);
        let total_violations = all_violations.len();

        Ok(ValidationResult {
            passed,
            violations: all_violations,
            total_violations,
            violations_by_severity,
        })
    }

    async fn validate_against_standard(
        &self,
        code: &str,
        standard: &StandardDefinition,
        file_path: &str,
    ) -> StandardsValidatorResult<Vec<StandardViolation>> {
        let mut violations = Vec::new();

        for rule in &standard.rules {
            let rule_violations = self
                .validate_rule(code, &standard.id, &standard.name, rule, file_path)
                .await?;

            violations.extend(rule_violations);
        }

        Ok(violations)
    }

    async fn validate_rule(
        &self,
        code: &str,
        standard_id: &str,
        standard_name: &str,
        rule: &StandardRuleDefinition,
        file_path: &str,
    ) -> StandardsValidatorResult<Vec<StandardViolation>> {
        let mut violations = Vec::new();

        // Try to compile the pattern as a regex
        match regex::Regex::new(&rule.pattern) {
            Ok(regex) => {
                // Find all matches in the code
                for (line_num, line) in code.lines().enumerate() {
                    if regex.is_match(line) {
                        let column = regex
                            .find(line)
                            .map(|m| m.start())
                            .unwrap_or(0);

                        violations.push(StandardViolation {
                            standard_id: standard_id.to_string(),
                            standard_name: standard_name.to_string(),
                            rule_id: rule.id.clone(),
                            rule_name: rule.name.clone(),
                            message: format!(
                                "Rule '{}' violated: {}",
                                rule.name, rule.description
                            ),
                            severity: rule.severity,
                            location: CodeLocation::new(
                                file_path,
                                line_num + 1,
                                column,
                                line.to_string(),
                            ),
                            suggested_fix: None,
                        });
                    }
                }
            }
            Err(e) => {
                return Err(StandardsValidatorError::rule_error(format!(
                    "Invalid regex pattern '{}': {}",
                    rule.pattern, e
                )));
            }
        }

        Ok(violations)
    }

    async fn load_standards(&self, _config_path: &str) -> StandardsValidatorResult<()> {
        // In a real implementation, this would load standards from a configuration file
        // For now, we'll just mark as loaded
        let mut loaded = self.loaded.lock().await;
        *loaded = true;

        Ok(())
    }

    fn get_standards(&self) -> Vec<StandardDefinition> {
        // Note: This is a blocking operation on an async mutex, which is not ideal
        // In a real implementation, this should be async or use a different approach
        Vec::new()
    }

    async fn reset(&self) -> StandardsValidatorResult<()> {
        let mut standards = self.standards.lock().await;
        standards.clear();

        let mut loaded = self.loaded.lock().await;
        *loaded = false;

        Ok(())
    }
}

