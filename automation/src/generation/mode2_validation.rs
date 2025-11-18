//! Mode 2 validation system
//!
//! Implements comprehensive validation for Mode 2 (Local LLM Refinement) output.
//! Validates that refined code maintains quality, compliance, and doesn't introduce regressions.

use crate::generation::error::GenerationResult;
use crate::generation::orchestrator::{ValidationError, ValidationWarning};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Mode 2 validation configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mode2ValidationConfig {
    /// Whether to validate syntax
    pub validate_syntax: bool,

    /// Whether to validate schema compliance
    pub validate_schema: bool,

    /// Whether to validate rule compliance
    pub validate_rules: bool,

    /// Whether to detect regressions
    pub detect_regressions: bool,

    /// Whether to verify improvements
    pub verify_improvements: bool,

    /// Minimum similarity threshold (0.0 to 1.0)
    pub min_similarity: f32,

    /// Maximum similarity threshold (0.0 to 1.0)
    pub max_similarity: f32,

    /// Whether to allow breaking changes
    pub allow_breaking_changes: bool,

    /// Forbidden keywords in refined code
    pub forbidden_keywords: Vec<String>,

    /// Required keywords in refined code
    pub required_keywords: Vec<String>,
}

impl Default for Mode2ValidationConfig {
    fn default() -> Self {
        Self {
            validate_syntax: true,
            validate_schema: true,
            validate_rules: true,
            detect_regressions: true,
            verify_improvements: true,
            min_similarity: 0.3,
            max_similarity: 0.95,
            allow_breaking_changes: false,
            forbidden_keywords: vec![
                "TODO".to_string(),
                "FIXME".to_string(),
                "HACK".to_string(),
                "XXX".to_string(),
            ],
            required_keywords: Vec::new(),
        }
    }
}

/// Validation result for a single file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileValidationResult {
    /// File path
    pub file_path: String,

    /// Whether validation passed
    pub passed: bool,

    /// Syntax validation result
    pub syntax_valid: bool,

    /// Schema validation result
    pub schema_valid: bool,

    /// Rule compliance result
    pub rules_compliant: bool,

    /// Regression detection result
    pub no_regressions: bool,

    /// Improvement verification result
    pub improvements_verified: bool,

    /// Similarity score (0.0 to 1.0)
    pub similarity_score: f32,

    /// Validation errors
    pub errors: Vec<ValidationError>,

    /// Validation warnings
    pub warnings: Vec<ValidationWarning>,

    /// Detected improvements
    pub improvements: Vec<String>,

    /// Detected regressions
    pub regressions: Vec<String>,
}

/// Mode 2 validator
pub struct Mode2Validator {
    /// Validation configuration
    config: Mode2ValidationConfig,
}

impl Mode2Validator {
    /// Create a new Mode 2 validator
    pub fn new(config: Mode2ValidationConfig) -> Self {
        Self { config }
    }

    /// Validate refined code against original code
    pub fn validate(
        &self,
        file_path: &str,
        original_code: &str,
        refined_code: &str,
        rules: &HashMap<String, String>,
    ) -> GenerationResult<FileValidationResult> {
        let mut errors = Vec::new();
        let mut warnings = Vec::new();
        let mut improvements = Vec::new();
        let mut regressions = Vec::new();

        // Syntax validation
        let syntax_valid = if self.config.validate_syntax {
            self.validate_syntax(refined_code, &mut errors, &mut warnings)
        } else {
            true
        };

        // Schema validation
        let schema_valid = if self.config.validate_schema {
            self.validate_schema(refined_code, &mut errors, &mut warnings)
        } else {
            true
        };

        // Rule compliance validation
        let rules_compliant = if self.config.validate_rules {
            self.validate_rules(refined_code, rules, &mut errors, &mut warnings)
        } else {
            true
        };

        // Regression detection
        let (no_regressions, detected_regressions) = if self.config.detect_regressions {
            self.detect_regressions(original_code, refined_code, &mut errors, &mut warnings)
        } else {
            (true, Vec::new())
        };
        regressions = detected_regressions;

        // Improvement verification
        let (improvements_verified, detected_improvements) = if self.config.verify_improvements {
            self.verify_improvements(original_code, refined_code, &mut warnings)
        } else {
            (true, Vec::new())
        };
        improvements = detected_improvements;

        // Calculate similarity
        let similarity_score = self.calculate_similarity(original_code, refined_code);

        // Check similarity thresholds
        if similarity_score < self.config.min_similarity {
            warnings.push(ValidationWarning {
                file: file_path.to_string(),
                message: format!(
                    "Refined code differs significantly from original (similarity: {:.2}%)",
                    similarity_score * 100.0
                ),
                code: "LOW_SIMILARITY".to_string(),
                line: None,
            });
        }

        if similarity_score > self.config.max_similarity {
            warnings.push(ValidationWarning {
                file: file_path.to_string(),
                message: format!(
                    "Refined code is too similar to original (similarity: {:.2}%)",
                    similarity_score * 100.0
                ),
                code: "HIGH_SIMILARITY".to_string(),
                line: None,
            });
        }

        // Check for forbidden keywords
        for keyword in &self.config.forbidden_keywords {
            if refined_code.contains(keyword) {
                errors.push(ValidationError {
                    file: file_path.to_string(),
                    message: format!("Forbidden keyword found: {}", keyword),
                    code: "FORBIDDEN_KEYWORD".to_string(),
                    line: None,
                });
            }
        }

        // Check for required keywords
        for keyword in &self.config.required_keywords {
            if !refined_code.contains(keyword) {
                errors.push(ValidationError {
                    file: file_path.to_string(),
                    message: format!("Required keyword missing: {}", keyword),
                    code: "MISSING_KEYWORD".to_string(),
                    line: None,
                });
            }
        }

        let passed =
            errors.is_empty() && syntax_valid && schema_valid && rules_compliant && no_regressions;

        Ok(FileValidationResult {
            file_path: file_path.to_string(),
            passed,
            syntax_valid,
            schema_valid,
            rules_compliant,
            no_regressions,
            improvements_verified,
            similarity_score,
            errors,
            warnings,
            improvements,
            regressions,
        })
    }

    /// Validate syntax of refined code
    fn validate_syntax(
        &self,
        code: &str,
        errors: &mut Vec<ValidationError>,
        warnings: &mut Vec<ValidationWarning>,
    ) -> bool {
        // Check for empty code
        if code.is_empty() {
            errors.push(ValidationError {
                file: "unknown".to_string(),
                message: "Refined code is empty".to_string(),
                code: "EMPTY_CODE".to_string(),
                line: None,
            });
            return false;
        }

        // Check for unmatched braces
        let open_braces = code.matches('{').count();
        let close_braces = code.matches('}').count();
        if open_braces != close_braces {
            errors.push(ValidationError {
                file: "unknown".to_string(),
                message: format!(
                    "Unmatched braces: {} open, {} close",
                    open_braces, close_braces
                ),
                code: "UNMATCHED_BRACES".to_string(),
                line: None,
            });
            return false;
        }

        // Check for unmatched parentheses
        let open_parens = code.matches('(').count();
        let close_parens = code.matches(')').count();
        if open_parens != close_parens {
            errors.push(ValidationError {
                file: "unknown".to_string(),
                message: format!(
                    "Unmatched parentheses: {} open, {} close",
                    open_parens, close_parens
                ),
                code: "UNMATCHED_PARENS".to_string(),
                line: None,
            });
            return false;
        }

        // Check for unmatched brackets
        let open_brackets = code.matches('[').count();
        let close_brackets = code.matches(']').count();
        if open_brackets != close_brackets {
            errors.push(ValidationError {
                file: "unknown".to_string(),
                message: format!(
                    "Unmatched brackets: {} open, {} close",
                    open_brackets, close_brackets
                ),
                code: "UNMATCHED_BRACKETS".to_string(),
                line: None,
            });
            return false;
        }

        // Check for unresolved placeholders
        if code.contains("{{") && code.contains("}}") {
            warnings.push(ValidationWarning {
                file: "unknown".to_string(),
                message: "Unresolved template placeholders found".to_string(),
                code: "UNRESOLVED_PLACEHOLDERS".to_string(),
                line: None,
            });
        }

        true
    }

    /// Validate schema compliance of refined code
    fn validate_schema(
        &self,
        _code: &str,
        _errors: &mut Vec<ValidationError>,
        _warnings: &mut Vec<ValidationWarning>,
    ) -> bool {
        // TODO: Implement schema validation based on project schema
        // For now, always return true
        true
    }

    /// Validate rule compliance of refined code
    fn validate_rules(
        &self,
        code: &str,
        rules: &HashMap<String, String>,
        errors: &mut Vec<ValidationError>,
        _warnings: &mut Vec<ValidationWarning>,
    ) -> bool {
        let mut compliant = true;

        // Check each rule
        for (rule_name, rule_pattern) in rules {
            // Simple pattern matching (in production, use regex)
            if rule_pattern.starts_with("!") {
                // Negative rule: pattern should NOT be found
                let pattern = &rule_pattern[1..];
                if code.contains(pattern) {
                    errors.push(ValidationError {
                        file: "unknown".to_string(),
                        message: format!(
                            "Rule violation: {} (found forbidden pattern: {})",
                            rule_name, pattern
                        ),
                        code: "RULE_VIOLATION".to_string(),
                        line: None,
                    });
                    compliant = false;
                }
            } else {
                // Positive rule: pattern SHOULD be found
                if !code.contains(rule_pattern) {
                    errors.push(ValidationError {
                        file: "unknown".to_string(),
                        message: format!(
                            "Rule violation: {} (missing required pattern: {})",
                            rule_name, rule_pattern
                        ),
                        code: "RULE_VIOLATION".to_string(),
                        line: None,
                    });
                    compliant = false;
                }
            }
        }

        compliant
    }

    /// Detect regressions in refined code
    fn detect_regressions(
        &self,
        original: &str,
        refined: &str,
        errors: &mut Vec<ValidationError>,
        _warnings: &mut Vec<ValidationWarning>,
    ) -> (bool, Vec<String>) {
        let mut regressions = Vec::new();
        let mut has_regressions = false;

        // Check for removed functionality
        let original_lines: std::collections::HashSet<_> = original.lines().collect();
        let refined_lines: std::collections::HashSet<_> = refined.lines().collect();

        for line in &original_lines {
            if !line.is_empty() && !refined_lines.contains(line) {
                // Check if this is a significant line (not just whitespace)
                if line.trim().len() > 5 {
                    regressions.push(format!("Removed line: {}", line));
                    has_regressions = true;
                }
            }
        }

        // Check for new errors
        if refined.contains("ERROR") || refined.contains("error") {
            regressions.push("Potential error keywords found".to_string());
            has_regressions = true;
        }

        // Check for breaking changes
        if !self.config.allow_breaking_changes {
            if refined.contains("BREAKING") || refined.contains("breaking") {
                errors.push(ValidationError {
                    file: "unknown".to_string(),
                    message: "Breaking changes detected".to_string(),
                    code: "BREAKING_CHANGE".to_string(),
                    line: None,
                });
                has_regressions = true;
            }
        }

        (!has_regressions, regressions)
    }

    /// Verify improvements in refined code
    fn verify_improvements(
        &self,
        original: &str,
        refined: &str,
        _warnings: &mut Vec<ValidationWarning>,
    ) -> (bool, Vec<String>) {
        let mut improvements = Vec::new();

        // Check for readability improvements
        let original_lines = original.lines().count();
        let refined_lines = refined.lines().count();
        if refined_lines > original_lines {
            improvements.push("readability".to_string());
        }

        // Check for performance improvements
        if refined.contains("cache") || refined.contains("optimize") || refined.contains("parallel")
        {
            improvements.push("performance".to_string());
        }

        // Check for security improvements
        if refined.contains("validate")
            || refined.contains("sanitize")
            || refined.contains("escape")
        {
            improvements.push("security".to_string());
        }

        // Check for documentation improvements
        if refined.matches("///").count() > original.matches("///").count() {
            improvements.push("documentation".to_string());
        }

        // Check for test improvements
        if refined.matches("#[test]").count() > original.matches("#[test]").count() {
            improvements.push("testing".to_string());
        }

        let verified = !improvements.is_empty();
        (verified, improvements)
    }

    /// Calculate similarity between two strings (0.0 to 1.0)
    fn calculate_similarity(&self, original: &str, refined: &str) -> f32 {
        // Simple similarity calculation based on common lines
        let original_lines: std::collections::HashSet<_> = original.lines().collect();
        let refined_lines: std::collections::HashSet<_> = refined.lines().collect();

        let common_lines = original_lines.intersection(&refined_lines).count();
        let total_lines = original_lines.union(&refined_lines).count();

        if total_lines == 0 {
            1.0
        } else {
            common_lines as f32 / total_lines as f32
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mode2_validation_config_default() {
        let config = Mode2ValidationConfig::default();
        assert!(config.validate_syntax);
        assert!(config.validate_schema);
        assert!(config.validate_rules);
        assert!(config.detect_regressions);
        assert!(config.verify_improvements);
        assert_eq!(config.min_similarity, 0.3);
        assert_eq!(config.max_similarity, 0.95);
        assert!(!config.allow_breaking_changes);
    }

    #[test]
    fn test_mode2_validator_creation() {
        let config = Mode2ValidationConfig::default();
        let validator = Mode2Validator::new(config);
        assert!(validator.config.validate_syntax);
    }

    #[test]
    fn test_validate_syntax_empty_code() {
        let validator = Mode2Validator::new(Mode2ValidationConfig::default());
        let mut errors = Vec::new();
        let mut warnings = Vec::new();

        let result = validator.validate_syntax("", &mut errors, &mut warnings);
        assert!(!result);
        assert_eq!(errors.len(), 1);
    }

    #[test]
    fn test_validate_syntax_valid_code() {
        let validator = Mode2Validator::new(Mode2ValidationConfig::default());
        let mut errors = Vec::new();
        let mut warnings = Vec::new();

        let code = "fn main() { println!(\"Hello\"); }";
        let result = validator.validate_syntax(code, &mut errors, &mut warnings);
        assert!(result);
        assert_eq!(errors.len(), 0);
    }

    #[test]
    fn test_validate_syntax_unmatched_braces() {
        let validator = Mode2Validator::new(Mode2ValidationConfig::default());
        let mut errors = Vec::new();
        let mut warnings = Vec::new();

        let code = "fn main() { println!(\"Hello\"); ";
        let result = validator.validate_syntax(code, &mut errors, &mut warnings);
        assert!(!result);
        assert_eq!(errors.len(), 1);
    }

    #[test]
    fn test_validate_syntax_unmatched_parentheses() {
        let validator = Mode2Validator::new(Mode2ValidationConfig::default());
        let mut errors = Vec::new();
        let mut warnings = Vec::new();

        let code = "fn main() { println!(\"Hello\"; }";
        let result = validator.validate_syntax(code, &mut errors, &mut warnings);
        assert!(!result);
        assert_eq!(errors.len(), 1);
    }

    #[test]
    fn test_calculate_similarity_identical() {
        let validator = Mode2Validator::new(Mode2ValidationConfig::default());
        let code = "fn main() {\n    println!(\"Hello\");\n}";
        let similarity = validator.calculate_similarity(code, code);
        assert_eq!(similarity, 1.0);
    }

    #[test]
    fn test_calculate_similarity_different() {
        let validator = Mode2Validator::new(Mode2ValidationConfig::default());
        let original = "fn main() {}";
        let refined = "fn main() {\n    println!(\"Hello\");\n}";
        let similarity = validator.calculate_similarity(original, refined);
        assert!(similarity > 0.0 && similarity < 1.0);
    }

    #[test]
    fn test_file_validation_result_passed() {
        let result = FileValidationResult {
            file_path: "src/main.rs".to_string(),
            passed: true,
            syntax_valid: true,
            schema_valid: true,
            rules_compliant: true,
            no_regressions: true,
            improvements_verified: true,
            similarity_score: 0.8,
            errors: Vec::new(),
            warnings: Vec::new(),
            improvements: vec!["readability".to_string()],
            regressions: Vec::new(),
        };

        assert!(result.passed);
        assert!(result.syntax_valid);
        assert_eq!(result.improvements.len(), 1);
    }

    #[test]
    fn test_file_validation_result_failed() {
        let error = ValidationError {
            file: "src/main.rs".to_string(),
            message: "Syntax error".to_string(),
            code: "SYNTAX_ERROR".to_string(),
            line: Some(10),
        };

        let result = FileValidationResult {
            file_path: "src/main.rs".to_string(),
            passed: false,
            syntax_valid: false,
            schema_valid: true,
            rules_compliant: true,
            no_regressions: true,
            improvements_verified: false,
            similarity_score: 0.5,
            errors: vec![error],
            warnings: Vec::new(),
            improvements: Vec::new(),
            regressions: Vec::new(),
        };

        assert!(!result.passed);
        assert!(!result.syntax_valid);
        assert_eq!(result.errors.len(), 1);
    }
}
