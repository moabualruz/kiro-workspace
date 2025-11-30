//! Default implementation of OutputValidator
//!
//! This module provides a concrete implementation of the OutputValidator trait
//! that validates LLM-refined code against requirements and quality standards.

use async_trait::async_trait;
use std::sync::Arc;

use crate::infrastructure::llm_integration::error::Result;
use crate::infrastructure::llm_integration::validator::{
    IssueSeverity, OutputValidator, ValidationIssue, ValidationResult,
};

use super::breaking_changes::BreakingChangeDetector;
use super::syntax::SyntaxValidator;

/// Default implementation of OutputValidator
///
/// This validator performs comprehensive validation of LLM-refined code, including:
/// - Syntax validation for multiple languages
/// - Requirement compliance checking
/// - Breaking change detection
/// - Detailed error reporting
pub struct DefaultOutputValidator {
    /// Syntax validator for language-specific checks
    syntax_validator: Arc<SyntaxValidator>,
}

impl DefaultOutputValidator {
    /// Create a new default output validator
    pub fn new() -> Self {
        Self {
            syntax_validator: Arc::new(SyntaxValidator::new()),
        }
    }

    /// Check if code meets requirements
    fn check_requirements(&self, refined: &str, requirements: &[String]) -> Vec<ValidationIssue> {
        let mut issues = Vec::new();

        for requirement in requirements {
            // Check for common requirement patterns
            if requirement.contains("no_unsafe") && refined.contains("unsafe") {
                issues.push(ValidationIssue {
                    severity: IssueSeverity::Error,
                    description: "Code contains 'unsafe' block which violates requirement"
                        .to_string(),
                    location: None,
                    suggestion: Some("Remove unsafe blocks or reconsider requirement".to_string()),
                });
            }

            if requirement.contains("no_unwrap") && refined.contains("unwrap()") {
                issues.push(ValidationIssue {
                    severity: IssueSeverity::Error,
                    description: "Code contains 'unwrap()' which violates requirement".to_string(),
                    location: None,
                    suggestion: Some("Use proper error handling instead of unwrap()".to_string()),
                });
            }

            if requirement.contains("must_compile") {
                // Basic check for common compilation issues
                if refined.contains("fn ") && !refined.contains("{") {
                    issues.push(ValidationIssue {
                        severity: IssueSeverity::Error,
                        description: "Code may not compile: missing function body".to_string(),
                        location: None,
                        suggestion: Some("Ensure all functions have bodies".to_string()),
                    });
                }
            }

            if requirement.contains("must_be_idiomatic") {
                // Check for common non-idiomatic patterns
                if refined.contains("let mut x = 0; while x < 10 { x = x + 1; }") {
                    issues.push(ValidationIssue {
                        severity: IssueSeverity::Warning,
                        description: "Code uses non-idiomatic loop pattern".to_string(),
                        location: None,
                        suggestion: Some(
                            "Use 'for' loop instead of 'while' with manual increment".to_string(),
                        ),
                    });
                }
            }

            if requirement.contains("must_have_docs") {
                // Check for documentation
                let doc_comments = refined.matches("///").count() + refined.matches("//!").count();
                if doc_comments == 0 && refined.contains("fn ") {
                    issues.push(ValidationIssue {
                        severity: IssueSeverity::Warning,
                        description: "Code lacks documentation comments".to_string(),
                        location: None,
                        suggestion: Some(
                            "Add documentation comments (/// or //) to public items".to_string(),
                        ),
                    });
                }
            }

            if requirement.contains("no_panics") && refined.contains("panic!") {
                issues.push(ValidationIssue {
                    severity: IssueSeverity::Error,
                    description: "Code contains panic! which violates requirement".to_string(),
                    location: None,
                    suggestion: Some("Use Result or Option instead of panic!".to_string()),
                });
            }
        }

        issues
    }

    /// Validate code structure and format
    fn validate_structure(&self, code: &str) -> Vec<ValidationIssue> {
        let mut issues = Vec::new();

        // Check for empty code
        if code.trim().is_empty() {
            issues.push(ValidationIssue {
                severity: IssueSeverity::Error,
                description: "Code is empty".to_string(),
                location: None,
                suggestion: Some("Provide non-empty code".to_string()),
            });
        }

        // Check for very long lines (potential readability issue)
        for (line_num, line) in code.lines().enumerate() {
            if line.len() > 120 {
                issues.push(ValidationIssue {
                    severity: IssueSeverity::Warning,
                    description: format!(
                        "Line {} is very long ({} characters)",
                        line_num + 1,
                        line.len()
                    ),
                    location: Some(format!("line {}", line_num + 1)),
                    suggestion: Some("Consider breaking long lines for readability".to_string()),
                });
            }
        }

        // Check for excessive nesting
        let max_nesting = Self::calculate_max_nesting(code);
        if max_nesting > 5 {
            issues.push(ValidationIssue {
                severity: IssueSeverity::Warning,
                description: format!("Code has excessive nesting depth ({})", max_nesting),
                location: None,
                suggestion: Some("Consider refactoring to reduce nesting depth".to_string()),
            });
        }

        issues
    }

    /// Calculate maximum nesting depth in code
    fn calculate_max_nesting(code: &str) -> usize {
        let mut max_depth: usize = 0;
        let mut current_depth: usize = 0;

        for ch in code.chars() {
            match ch {
                '{' | '[' | '(' => {
                    current_depth += 1;
                    max_depth = max_depth.max(current_depth);
                },
                '}' | ']' | ')' => {
                    current_depth = current_depth.saturating_sub(1);
                },
                _ => {},
            }
        }

        max_depth
    }
}

impl Default for DefaultOutputValidator {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl OutputValidator for DefaultOutputValidator {
    async fn validate(
        &self,
        original: &str,
        refined: &str,
        requirements: &[String],
    ) -> Result<ValidationResult> {
        let mut issues = Vec::new();

        // Step 1: Validate syntax
        // Detect language from context or code patterns
        let language = Self::detect_language(refined);
        if let Err(e) = self.syntax_validator.validate(refined, &language) {
            issues.push(ValidationIssue {
                severity: IssueSeverity::Error,
                description: format!("Syntax error: {}", e),
                location: None,
                suggestion: Some("Fix syntax errors in the code".to_string()),
            });
        }

        // Step 2: Check requirements compliance
        let requirement_issues = self.check_requirements(refined, requirements);
        issues.extend(requirement_issues);

        // Step 3: Validate structure
        let structure_issues = self.validate_structure(refined);
        issues.extend(structure_issues);

        // Step 4: Detect breaking changes
        let breaking_changes =
            BreakingChangeDetector::detect(original, refined).unwrap_or_default();

        // Determine if code is valid
        let has_errors = issues.iter().any(|i| i.severity == IssueSeverity::Error);
        let is_valid = !has_errors && breaking_changes.is_empty();

        // Calculate confidence score
        let confidence = if is_valid {
            0.95
        } else if breaking_changes.is_empty() {
            0.7 // Warnings but no breaking changes
        } else {
            0.3 // Has breaking changes
        };

        Ok(ValidationResult {
            is_valid,
            issues,
            breaking_changes,
            confidence,
        })
    }

    fn validate_syntax(&self, code: &str) -> Result<()> {
        let language = Self::detect_language(code);
        self.syntax_validator.validate(code, &language)
    }

    fn check_breaking_changes(&self, original: &str, refined: &str) -> Result<Vec<String>> {
        BreakingChangeDetector::detect(original, refined)
    }
}

impl DefaultOutputValidator {
    /// Detect programming language from code
    fn detect_language(code: &str) -> String {
        // Check for Rust patterns
        if code.contains("fn ") && code.contains("let ") && code.contains(":") {
            return "Rust".to_string();
        }

        // Check for TypeScript/JavaScript patterns
        if code.contains("function ") || code.contains("const ") || code.contains("=>") {
            return "TypeScript".to_string();
        }

        // Check for Python patterns
        if code.contains("def ") && code.contains(":") && !code.contains("fn ") {
            return "Python".to_string();
        }

        // Check for Go patterns
        if code.contains("func ") && code.contains("package ") {
            return "Go".to_string();
        }

        // Default to Rust
        "Rust".to_string()
    }
}
