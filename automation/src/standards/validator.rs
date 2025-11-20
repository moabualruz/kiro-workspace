use crate::standards::configuration::{StandardDefinition, StandardRuleDefinition};
use crate::standards::enforcement_types::{
    CodeLocation, StandardViolation, ValidationResult, ViolationSeverity,
};
use crate::standards::errors::{StandardsEnforcementError, StandardsEnforcementResult};
use regex::Regex;
use std::collections::HashMap;
use std::sync::Mutex;

/// Trait for validating code against standards
pub trait StandardsValidator: Send + Sync {
    /// Validate code against all standards
    fn validate_code(&self, code: &str, language: &str) -> StandardsEnforcementResult<ValidationResult>;

    /// Validate code against a specific standard
    fn validate_against_standard(
        &self,
        code: &str,
        standard: &StandardDefinition,
    ) -> StandardsEnforcementResult<Vec<StandardViolation>>;

    /// Validate code against a specific rule
    fn validate_rule(
        &self,
        code: &str,
        standard_id: &str,
        standard_name: &str,
        rule: &StandardRuleDefinition,
    ) -> StandardsEnforcementResult<Vec<StandardViolation>>;
}

/// Basic implementation of StandardsValidator using regex pattern matching
pub struct BasicStandardsValidator {
    /// Compiled regex patterns for rules (cached for performance)
    pattern_cache: Mutex<HashMap<String, Regex>>,
}

impl BasicStandardsValidator {
    /// Create a new BasicStandardsValidator
    pub fn new() -> Self {
        Self {
            pattern_cache: Mutex::new(HashMap::new()),
        }
    }

    /// Get or compile a regex pattern
    fn get_pattern(&self, pattern: &str) -> StandardsEnforcementResult<Regex> {
        let mut cache = self.pattern_cache.lock().unwrap();
        
        if let Some(regex) = cache.get(pattern) {
            return Ok(regex.clone());
        }

        let regex = Regex::new(pattern).map_err(|e| {
            StandardsEnforcementError::ValidationError(format!("Invalid regex pattern: {}", e))
        })?;

        cache.insert(pattern.to_string(), regex.clone());
        Ok(regex)
    }

    /// Extract code location information from code
    fn extract_location(
        &self,
        code: &str,
        match_text: &str,
        file: &str,
    ) -> CodeLocation {
        let mut line = 1;
        let mut column = 1;
        let mut context = String::new();

        for (i, ch) in code.chars().enumerate() {
            if code[i..].starts_with(match_text) {
                // Found the match, extract context
                let start = if i > 40 { i - 40 } else { 0 };
                let end = if i + match_text.len() + 40 < code.len() {
                    i + match_text.len() + 40
                } else {
                    code.len()
                };
                context = code[start..end].to_string();
                break;
            }

            if ch == '\n' {
                line += 1;
                column = 1;
            } else {
                column += 1;
            }
        }

        CodeLocation::new(file.to_string(), line, column, context)
    }

    /// Extract code snippet around a location
    fn extract_snippet(&self, code: &str, line: usize) -> String {
        let lines: Vec<&str> = code.lines().collect();
        if line > 0 && line <= lines.len() {
            lines[line - 1].to_string()
        } else {
            String::new()
        }
    }
}

impl Default for BasicStandardsValidator {
    fn default() -> Self {
        Self::new()
    }
}

/// Naming convention patterns
#[derive(Debug, Clone)]
pub enum NamingPattern {
    /// camelCase: starts with lowercase, no separators
    CamelCase,
    /// PascalCase: starts with uppercase, no separators
    PascalCase,
    /// snake_case: lowercase with underscores
    SnakeCase,
    /// SCREAMING_SNAKE_CASE: uppercase with underscores
    ScreamingSnakeCase,
    /// kebab-case: lowercase with hyphens
    KebabCase,
}

impl NamingPattern {
    /// Get the regex pattern for this naming convention
    pub fn pattern(&self) -> &'static str {
        match self {
            NamingPattern::CamelCase => r"^[a-z][a-zA-Z0-9]*$",
            NamingPattern::PascalCase => r"^[A-Z][a-zA-Z0-9]*$",
            NamingPattern::SnakeCase => r"^[a-z_][a-z0-9_]*$",
            NamingPattern::ScreamingSnakeCase => r"^[A-Z_][A-Z0-9_]*$",
            NamingPattern::KebabCase => r"^[a-z][a-z0-9-]*$",
        }
    }

    /// Get a human-readable description
    pub fn description(&self) -> &'static str {
        match self {
            NamingPattern::CamelCase => "camelCase",
            NamingPattern::PascalCase => "PascalCase",
            NamingPattern::SnakeCase => "snake_case",
            NamingPattern::ScreamingSnakeCase => "SCREAMING_SNAKE_CASE",
            NamingPattern::KebabCase => "kebab-case",
        }
    }
}

/// Validator for naming conventions
pub struct NamingConventionValidator;

/// Validator for formatting rules
pub struct FormattingRuleValidator;

/// Validator for documentation requirements
pub struct DocumentationValidator;

impl DocumentationValidator {
    /// Check for missing documentation on public functions
    pub fn check_function_documentation(code: &str) -> Vec<(usize, String)> {
        let mut violations = Vec::new();
        let lines: Vec<&str> = code.lines().collect();

        // Pattern to match function declarations
        let function_pattern = Regex::new(r"(?:pub\s+)?(?:async\s+)?fn\s+([a-zA-Z_][a-zA-Z0-9_]*)\s*\(").unwrap();

        for (line_idx, line) in lines.iter().enumerate() {
            if let Some(cap) = function_pattern.captures(line) {
                let func_name = cap.get(1).unwrap().as_str().to_string();

                // Check if there's a doc comment on the previous line
                let has_doc = if line_idx > 0 {
                    let prev_line = lines[line_idx - 1].trim();
                    prev_line.starts_with("///") || prev_line.starts_with("/**")
                } else {
                    false
                };

                if !has_doc {
                    violations.push((line_idx + 1, func_name));
                }
            }
        }

        violations
    }

    /// Check for missing documentation on public classes/structs
    pub fn check_class_documentation(code: &str) -> Vec<(usize, String)> {
        let mut violations = Vec::new();
        let lines: Vec<&str> = code.lines().collect();

        // Pattern to match class/struct declarations
        let class_pattern = Regex::new(r"(?:pub\s+)?(?:struct|class|interface)\s+([a-zA-Z_][a-zA-Z0-9_]*)\s*[{<]").unwrap();

        for (line_idx, line) in lines.iter().enumerate() {
            if let Some(cap) = class_pattern.captures(line) {
                let class_name = cap.get(1).unwrap().as_str().to_string();

                // Check if there's a doc comment on the previous line
                let has_doc = if line_idx > 0 {
                    let prev_line = lines[line_idx - 1].trim();
                    prev_line.starts_with("///") || prev_line.starts_with("/**")
                } else {
                    false
                };

                if !has_doc {
                    violations.push((line_idx + 1, class_name));
                }
            }
        }

        violations
    }

    /// Check for missing JSDoc comments
    pub fn check_jsdoc_comments(code: &str) -> Vec<(usize, String)> {
        let mut violations = Vec::new();
        let lines: Vec<&str> = code.lines().collect();

        // Pattern to match functions without JSDoc
        let function_pattern = Regex::new(r"(?:export\s+)?(?:async\s+)?function\s+([a-zA-Z_][a-zA-Z0-9_]*)\s*\(").unwrap();

        for (line_idx, line) in lines.iter().enumerate() {
            if let Some(cap) = function_pattern.captures(line) {
                let func_name = cap.get(1).unwrap().as_str().to_string();

                // Check if there's a JSDoc comment on the previous line
                let has_jsdoc = if line_idx > 0 {
                    let prev_line = lines[line_idx - 1].trim();
                    prev_line.starts_with("/**") || prev_line.contains("*/")
                } else {
                    false
                };

                if !has_jsdoc {
                    violations.push((line_idx + 1, func_name));
                }
            }
        }

        violations
    }

    /// Check for missing docstrings in Python
    pub fn check_python_docstrings(code: &str) -> Vec<(usize, String)> {
        let mut violations = Vec::new();
        let lines: Vec<&str> = code.lines().collect();

        // Pattern to match Python function definitions
        let function_pattern = Regex::new(r"def\s+([a-zA-Z_][a-zA-Z0-9_]*)\s*\(").unwrap();

        for (line_idx, line) in lines.iter().enumerate() {
            if let Some(cap) = function_pattern.captures(line) {
                let func_name = cap.get(1).unwrap().as_str().to_string();

                // Check if there's a docstring on the next line
                let has_docstring = if line_idx + 1 < lines.len() {
                    let next_line = lines[line_idx + 1].trim();
                    next_line.starts_with("\"\"\"") || next_line.starts_with("'''")
                } else {
                    false
                };

                if !has_docstring {
                    violations.push((line_idx + 1, func_name));
                }
            }
        }

        violations
    }

    /// Generate remediation suggestion for missing documentation
    pub fn suggest_documentation_fix(element_type: &str, element_name: &str) -> String {
        match element_type {
            "function" => format!(
                "Add JSDoc comment above function '{}'. Example:\n/// {}\n/// @param {{type}} paramName - Description\n/// @returns {{type}} Description",
                element_name, element_name
            ),
            "class" => format!(
                "Add documentation comment above class '{}'. Example:\n/// {}\n/// Description of the class",
                element_name, element_name
            ),
            "method" => format!(
                "Add documentation comment above method '{}'. Example:\n/// {}\n/// Description of the method",
                element_name, element_name
            ),
            _ => format!("Add documentation for '{}'", element_name),
        }
    }

    /// Check if code has any documentation
    pub fn has_any_documentation(code: &str) -> bool {
        code.contains("///") || code.contains("/**") || code.contains("//") || code.contains("\"\"\"")
    }
}

impl FormattingRuleValidator {
    /// Check line length violations
    pub fn check_line_length(code: &str, max_length: usize) -> Vec<(usize, usize)> {
        let mut violations = Vec::new();
        for (line_num, line) in code.lines().enumerate() {
            if line.len() > max_length {
                violations.push((line_num + 1, line.len()));
            }
        }
        violations
    }

    /// Check indentation violations
    pub fn check_indentation(code: &str, expected_indent: usize) -> Vec<(usize, usize)> {
        let mut violations = Vec::new();
        for (line_num, line) in code.lines().enumerate() {
            if line.is_empty() || line.chars().all(|c| c.is_whitespace()) {
                continue;
            }

            let leading_spaces = line.len() - line.trim_start().len();
            if leading_spaces > 0 && leading_spaces % expected_indent != 0 {
                violations.push((line_num + 1, leading_spaces));
            }
        }
        violations
    }

    /// Check for trailing whitespace
    pub fn check_trailing_whitespace(code: &str) -> Vec<usize> {
        let mut violations = Vec::new();
        for (line_num, line) in code.lines().enumerate() {
            if line.ends_with(' ') || line.ends_with('\t') {
                violations.push(line_num + 1);
            }
        }
        violations
    }

    /// Check for multiple consecutive blank lines
    pub fn check_multiple_blank_lines(code: &str, max_consecutive: usize) -> Vec<(usize, usize)> {
        let mut violations = Vec::new();
        let mut blank_count = 0;
        let mut blank_start = 0;

        for (line_num, line) in code.lines().enumerate() {
            if line.trim().is_empty() {
                if blank_count == 0 {
                    blank_start = line_num + 1;
                }
                blank_count += 1;
            } else {
                if blank_count > max_consecutive {
                    violations.push((blank_start, blank_count));
                }
                blank_count = 0;
            }
        }

        if blank_count > max_consecutive {
            violations.push((blank_start, blank_count));
        }

        violations
    }

    /// Check for tabs vs spaces
    pub fn check_tab_usage(code: &str, allow_tabs: bool) -> Vec<usize> {
        let mut violations = Vec::new();
        for (line_num, line) in code.lines().enumerate() {
            if !allow_tabs && line.contains('\t') {
                violations.push(line_num + 1);
            }
        }
        violations
    }

    /// Generate remediation suggestion for line length
    pub fn suggest_line_length_fix(line: &str, max_length: usize) -> String {
        format!(
            "Line is {} characters long, exceeds maximum of {}. Consider breaking into multiple lines.",
            line.len(),
            max_length
        )
    }

    /// Generate remediation suggestion for indentation
    pub fn suggest_indentation_fix(expected_indent: usize) -> String {
        format!(
            "Indentation should be a multiple of {} spaces.",
            expected_indent
        )
    }

    /// Generate remediation suggestion for trailing whitespace
    pub fn suggest_trailing_whitespace_fix() -> String {
        "Remove trailing whitespace from the end of the line.".to_string()
    }

    /// Generate remediation suggestion for multiple blank lines
    pub fn suggest_multiple_blank_lines_fix(max_consecutive: usize) -> String {
        format!(
            "Remove extra blank lines. Maximum consecutive blank lines allowed: {}.",
            max_consecutive
        )
    }

    /// Generate remediation suggestion for tabs
    pub fn suggest_tab_fix() -> String {
        "Replace tabs with spaces for consistent indentation.".to_string()
    }
}

impl NamingConventionValidator {
    /// Check if a name matches a naming pattern
    pub fn matches_pattern(name: &str, pattern: &NamingPattern) -> bool {
        let regex = Regex::new(pattern.pattern()).unwrap();
        regex.is_match(name)
    }

    /// Extract identifiers from code (variables, functions, classes)
    pub fn extract_identifiers(code: &str) -> Vec<(String, usize, usize)> {
        let mut identifiers = Vec::new();

        // Pattern to match identifiers: let/const/var/function/class followed by identifier
        let patterns = vec![
            (r"(?:let|const|var)\s+([a-zA-Z_$][a-zA-Z0-9_$]*)", "variable"),
            (r"function\s+([a-zA-Z_$][a-zA-Z0-9_$]*)", "function"),
            (r"class\s+([a-zA-Z_$][a-zA-Z0-9_$]*)", "class"),
            (r"interface\s+([a-zA-Z_$][a-zA-Z0-9_$]*)", "interface"),
            (r"type\s+([a-zA-Z_$][a-zA-Z0-9_$]*)", "type"),
        ];

        for (pattern_str, _kind) in patterns {
            if let Ok(regex) = Regex::new(pattern_str) {
                for cap in regex.captures_iter(code) {
                    if let Some(name_match) = cap.get(1) {
                        let name = name_match.as_str().to_string();
                        let line = code[..name_match.start()].matches('\n').count() + 1;
                        let column = name_match.start()
                            - code[..name_match.start()].rfind('\n').unwrap_or(0);
                        identifiers.push((name, line, column));
                    }
                }
            }
        }

        identifiers
    }

    /// Generate a remediation suggestion for a naming violation
    pub fn suggest_fix(name: &str, pattern: &NamingPattern) -> String {
        match pattern {
            NamingPattern::CamelCase => {
                let mut result = String::new();
                let mut capitalize_next = false;
                for ch in name.chars() {
                    if ch == '_' || ch == '-' {
                        capitalize_next = true;
                    } else if capitalize_next {
                        result.push(ch.to_uppercase().next().unwrap());
                        capitalize_next = false;
                    } else if result.is_empty() {
                        result.push(ch.to_lowercase().next().unwrap());
                    } else {
                        result.push(ch);
                    }
                }
                result
            }
            NamingPattern::PascalCase => {
                let mut result = String::new();
                let mut capitalize_next = true;
                for ch in name.chars() {
                    if ch == '_' || ch == '-' {
                        capitalize_next = true;
                    } else if capitalize_next {
                        result.push(ch.to_uppercase().next().unwrap());
                        capitalize_next = false;
                    } else {
                        result.push(ch);
                    }
                }
                result
            }
            NamingPattern::SnakeCase => {
                let mut result = String::new();
                for (i, ch) in name.chars().enumerate() {
                    if i > 0 && ch.is_uppercase() {
                        result.push('_');
                        result.push(ch.to_lowercase().next().unwrap());
                    } else if ch == '-' {
                        result.push('_');
                    } else {
                        result.push(ch.to_lowercase().next().unwrap());
                    }
                }
                result
            }
            NamingPattern::ScreamingSnakeCase => {
                let mut result = String::new();
                let mut prev_was_upper = false;
                for (i, ch) in name.chars().enumerate() {
                    if ch == '_' || ch == '-' {
                        result.push('_');
                        prev_was_upper = false;
                    } else if i > 0 && ch.is_uppercase() && !prev_was_upper && !result.ends_with('_') {
                        result.push('_');
                        result.push(ch.to_uppercase().next().unwrap());
                        prev_was_upper = true;
                    } else {
                        result.push(ch.to_uppercase().next().unwrap());
                        prev_was_upper = ch.is_uppercase();
                    }
                }
                result
            }
            NamingPattern::KebabCase => {
                let mut result = String::new();
                for (i, ch) in name.chars().enumerate() {
                    if i > 0 && ch.is_uppercase() {
                        result.push('-');
                        result.push(ch.to_lowercase().next().unwrap());
                    } else if ch == '_' {
                        result.push('-');
                    } else {
                        result.push(ch.to_lowercase().next().unwrap());
                    }
                }
                result
            }
        }
    }
}

impl StandardsValidator for BasicStandardsValidator {
    fn validate_code(&self, _code: &str, _language: &str) -> StandardsEnforcementResult<ValidationResult> {
        // This is a basic implementation that returns an empty result
        // Subclasses or more specific implementations would validate against standards
        Ok(ValidationResult::new())
    }

    fn validate_against_standard(
        &self,
        code: &str,
        standard: &StandardDefinition,
    ) -> StandardsEnforcementResult<Vec<StandardViolation>> {
        let mut violations = Vec::new();

        for rule in &standard.rules {
            let rule_violations = self.validate_rule(code, &standard.id, &standard.name, rule)?;
            violations.extend(rule_violations);
        }

        Ok(violations)
    }

    fn validate_rule(
        &self,
        code: &str,
        standard_id: &str,
        standard_name: &str,
        rule: &StandardRuleDefinition,
    ) -> StandardsEnforcementResult<Vec<StandardViolation>> {
        let mut violations = Vec::new();

        // Compile the pattern
        let regex = self.get_pattern(&rule.pattern)?;

        // Find all matches in the code
        for mat in regex.find_iter(code) {
            let match_text = mat.as_str();
            let location = self.extract_location(code, match_text, "generated_code");
            let snippet = self.extract_snippet(code, location.line);

            let severity = ViolationSeverity::from_severity(rule.severity);

            let violation = StandardViolation::new(
                standard_id.to_string(),
                standard_name.to_string(),
                rule.id.clone(),
                severity,
                location,
                rule.description.clone(),
                snippet,
            );

            violations.push(violation);
        }

        Ok(violations)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::configuration::{Severity, StandardCategory};

    fn create_test_standard() -> StandardDefinition {
        StandardDefinition {
            id: "naming".to_string(),
            name: "Naming Conventions".to_string(),
            description: "Enforce consistent naming patterns".to_string(),
            category: StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "Test".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "camel-case".to_string(),
                name: "camelCase Variables".to_string(),
                description: "Variable names must use camelCase".to_string(),
                pattern: r"let\s+([A-Z][a-zA-Z0-9]*)\s*=".to_string(),
                severity: Severity::Warning,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec![],
            documentation_url: None,
        }
    }

    #[test]
    fn test_validator_creation() {
        let validator = BasicStandardsValidator::new();
        assert_eq!(validator.pattern_cache.lock().unwrap().len(), 0);
    }

    #[test]
    fn test_validate_rule_with_match() {
        let validator = BasicStandardsValidator::new();
        let standard = create_test_standard();
        let rule = &standard.rules[0];

        let code = "let MyVariable = 5;";
        let violations = validator
            .validate_rule(code, &standard.id, &standard.name, rule)
            .unwrap();

        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].standard_id, "naming");
        assert_eq!(violations[0].rule_id, "camel-case");
    }

    #[test]
    fn test_validate_rule_no_match() {
        let validator = BasicStandardsValidator::new();
        let standard = create_test_standard();
        let rule = &standard.rules[0];

        let code = "let myVariable = 5;";
        let violations = validator
            .validate_rule(code, &standard.id, &standard.name, rule)
            .unwrap();

        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_validate_against_standard() {
        let validator = BasicStandardsValidator::new();
        let standard = create_test_standard();

        let code = "let MyVariable = 5;\nlet anotherVar = 10;";
        let violations = validator
            .validate_against_standard(code, &standard)
            .unwrap();

        assert_eq!(violations.len(), 1);
    }

    #[test]
    fn test_pattern_caching() {
        let validator = BasicStandardsValidator::new();
        let pattern = r"let\s+([A-Z][a-zA-Z0-9]*)\s*=";

        // First call should compile and cache
        let _ = validator.get_pattern(pattern);
        assert_eq!(validator.pattern_cache.lock().unwrap().len(), 1);

        // Second call should use cache
        let _ = validator.get_pattern(pattern);
        assert_eq!(validator.pattern_cache.lock().unwrap().len(), 1);
    }

    #[test]
    fn test_invalid_pattern() {
        let validator = BasicStandardsValidator::new();
        let invalid_pattern = r"[invalid(";

        let result = validator.get_pattern(invalid_pattern);
        assert!(result.is_err());
    }

    #[test]
    fn test_code_location_extraction() {
        let validator = BasicStandardsValidator::new();
        let code = "let MyVariable = 5;";
        let location = validator.extract_location(code, "MyVariable", "test.ts");

        assert_eq!(location.file, "test.ts");
        assert_eq!(location.line, 1);
        assert!(location.column > 0);
    }

    #[test]
    fn test_multiline_code_location() {
        let validator = BasicStandardsValidator::new();
        let code = "let x = 1;\nlet MyVariable = 5;\nlet z = 3;";
        let location = validator.extract_location(code, "MyVariable", "test.ts");

        assert_eq!(location.line, 2);
    }

    #[test]
    fn test_snippet_extraction() {
        let validator = BasicStandardsValidator::new();
        let code = "let x = 1;\nlet MyVariable = 5;\nlet z = 3;";
        let snippet = validator.extract_snippet(code, 2);

        assert_eq!(snippet, "let MyVariable = 5;");
    }

    #[test]
    fn test_violation_severity_conversion() {
        let validator = BasicStandardsValidator::new();
        let standard = create_test_standard();
        let rule = &standard.rules[0];

        let code = "let MyVariable = 5;";
        let violations = validator
            .validate_rule(code, &standard.id, &standard.name, rule)
            .unwrap();

        assert_eq!(violations[0].severity, ViolationSeverity::Warning);
    }

    #[test]
    fn test_naming_pattern_camel_case() {
        assert!(NamingConventionValidator::matches_pattern(
            "myVariable",
            &NamingPattern::CamelCase
        ));
        assert!(!NamingConventionValidator::matches_pattern(
            "MyVariable",
            &NamingPattern::CamelCase
        ));
        assert!(!NamingConventionValidator::matches_pattern(
            "my_variable",
            &NamingPattern::CamelCase
        ));
    }

    #[test]
    fn test_naming_pattern_pascal_case() {
        assert!(NamingConventionValidator::matches_pattern(
            "MyVariable",
            &NamingPattern::PascalCase
        ));
        assert!(!NamingConventionValidator::matches_pattern(
            "myVariable",
            &NamingPattern::PascalCase
        ));
        assert!(!NamingConventionValidator::matches_pattern(
            "My_Variable",
            &NamingPattern::PascalCase
        ));
    }

    #[test]
    fn test_naming_pattern_snake_case() {
        assert!(NamingConventionValidator::matches_pattern(
            "my_variable",
            &NamingPattern::SnakeCase
        ));
        assert!(!NamingConventionValidator::matches_pattern(
            "myVariable",
            &NamingPattern::SnakeCase
        ));
        assert!(!NamingConventionValidator::matches_pattern(
            "MyVariable",
            &NamingPattern::SnakeCase
        ));
    }

    #[test]
    fn test_naming_pattern_screaming_snake_case() {
        assert!(NamingConventionValidator::matches_pattern(
            "MY_VARIABLE",
            &NamingPattern::ScreamingSnakeCase
        ));
        assert!(!NamingConventionValidator::matches_pattern(
            "my_variable",
            &NamingPattern::ScreamingSnakeCase
        ));
        assert!(!NamingConventionValidator::matches_pattern(
            "MyVariable",
            &NamingPattern::ScreamingSnakeCase
        ));
    }

    #[test]
    fn test_naming_pattern_kebab_case() {
        assert!(NamingConventionValidator::matches_pattern(
            "my-variable",
            &NamingPattern::KebabCase
        ));
        assert!(!NamingConventionValidator::matches_pattern(
            "myVariable",
            &NamingPattern::KebabCase
        ));
        assert!(!NamingConventionValidator::matches_pattern(
            "my_variable",
            &NamingPattern::KebabCase
        ));
    }

    #[test]
    fn test_extract_identifiers() {
        let code = "let myVar = 5;\nconst MyClass = class {};\nfunction doSomething() {}";
        let identifiers = NamingConventionValidator::extract_identifiers(code);

        assert!(identifiers.iter().any(|(name, _, _)| name == "myVar"));
        assert!(identifiers.iter().any(|(name, _, _)| name == "MyClass"));
        assert!(identifiers.iter().any(|(name, _, _)| name == "doSomething"));
    }

    #[test]
    fn test_suggest_fix_to_camel_case() {
        let fixed = NamingConventionValidator::suggest_fix("my_variable", &NamingPattern::CamelCase);
        assert_eq!(fixed, "myVariable");

        let fixed = NamingConventionValidator::suggest_fix("MyVariable", &NamingPattern::CamelCase);
        assert_eq!(fixed, "myVariable");
    }

    #[test]
    fn test_suggest_fix_to_pascal_case() {
        let fixed = NamingConventionValidator::suggest_fix("my_variable", &NamingPattern::PascalCase);
        assert_eq!(fixed, "MyVariable");

        let fixed = NamingConventionValidator::suggest_fix("myVariable", &NamingPattern::PascalCase);
        assert_eq!(fixed, "MyVariable");
    }

    #[test]
    fn test_suggest_fix_to_snake_case() {
        let fixed = NamingConventionValidator::suggest_fix("myVariable", &NamingPattern::SnakeCase);
        assert_eq!(fixed, "my_variable");

        let fixed = NamingConventionValidator::suggest_fix("MyVariable", &NamingPattern::SnakeCase);
        assert_eq!(fixed, "my_variable");
    }

    #[test]
    fn test_suggest_fix_to_screaming_snake_case() {
        let fixed = NamingConventionValidator::suggest_fix("myVariable", &NamingPattern::ScreamingSnakeCase);
        assert_eq!(fixed, "MY_VARIABLE");
    }

    #[test]
    fn test_suggest_fix_to_kebab_case() {
        let fixed = NamingConventionValidator::suggest_fix("myVariable", &NamingPattern::KebabCase);
        assert_eq!(fixed, "my-variable");

        let fixed = NamingConventionValidator::suggest_fix("my_variable", &NamingPattern::KebabCase);
        assert_eq!(fixed, "my-variable");
    }

    #[test]
    fn test_naming_pattern_description() {
        assert_eq!(NamingPattern::CamelCase.description(), "camelCase");
        assert_eq!(NamingPattern::PascalCase.description(), "PascalCase");
        assert_eq!(NamingPattern::SnakeCase.description(), "snake_case");
        assert_eq!(NamingPattern::ScreamingSnakeCase.description(), "SCREAMING_SNAKE_CASE");
        assert_eq!(NamingPattern::KebabCase.description(), "kebab-case");
    }

    #[test]
    fn test_check_line_length() {
        let code = "short line\nvery long line that exceeds the maximum length limit\nok";
        let violations = FormattingRuleValidator::check_line_length(code, 20);

        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].0, 2); // Line 2
        assert!(violations[0].1 > 20); // Length exceeds 20
    }

    #[test]
    fn test_check_line_length_no_violations() {
        let code = "short\nlines\nhere";
        let violations = FormattingRuleValidator::check_line_length(code, 20);

        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_check_indentation() {
        let code = "function test() {\n  let x = 1;\n   let y = 2;\n}";
        let violations = FormattingRuleValidator::check_indentation(code, 2);

        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].0, 3); // Line 3 has 3 spaces (not multiple of 2)
    }

    #[test]
    fn test_check_indentation_no_violations() {
        let code = "function test() {\n  let x = 1;\n  let y = 2;\n}";
        let violations = FormattingRuleValidator::check_indentation(code, 2);

        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_check_trailing_whitespace() {
        let code = "line without trailing\nline with trailing  \nclean line";
        let violations = FormattingRuleValidator::check_trailing_whitespace(code);

        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0], 2);
    }

    #[test]
    fn test_check_trailing_whitespace_no_violations() {
        let code = "clean line\nanother clean\nno trailing";
        let violations = FormattingRuleValidator::check_trailing_whitespace(code);

        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_check_multiple_blank_lines() {
        let code = "line 1\n\n\n\nline 2\n\nline 3";
        let violations = FormattingRuleValidator::check_multiple_blank_lines(code, 1);

        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].0, 2); // Starts at line 2
        assert_eq!(violations[0].1, 3); // 3 consecutive blank lines
    }

    #[test]
    fn test_check_multiple_blank_lines_no_violations() {
        let code = "line 1\n\nline 2\n\nline 3";
        let violations = FormattingRuleValidator::check_multiple_blank_lines(code, 1);

        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_check_tab_usage() {
        let code = "line without tabs\nline\twith\ttabs\nclean line";
        let violations = FormattingRuleValidator::check_tab_usage(code, false);

        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0], 2);
    }

    #[test]
    fn test_check_tab_usage_allowed() {
        let code = "line without tabs\nline\twith\ttabs\nclean line";
        let violations = FormattingRuleValidator::check_tab_usage(code, true);

        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_suggest_line_length_fix() {
        let suggestion = FormattingRuleValidator::suggest_line_length_fix("very long line", 10);
        assert!(suggestion.contains("exceeds maximum"));
    }

    #[test]
    fn test_suggest_indentation_fix() {
        let suggestion = FormattingRuleValidator::suggest_indentation_fix(2);
        assert!(suggestion.contains("multiple of 2"));
    }

    #[test]
    fn test_suggest_trailing_whitespace_fix() {
        let suggestion = FormattingRuleValidator::suggest_trailing_whitespace_fix();
        assert!(suggestion.contains("trailing whitespace"));
    }

    #[test]
    fn test_suggest_multiple_blank_lines_fix() {
        let suggestion = FormattingRuleValidator::suggest_multiple_blank_lines_fix(1);
        assert!(suggestion.contains("Maximum consecutive blank lines"));
    }

    #[test]
    fn test_suggest_tab_fix() {
        let suggestion = FormattingRuleValidator::suggest_tab_fix();
        assert!(suggestion.contains("Replace tabs"));
    }

    #[test]
    fn test_check_function_documentation() {
        let code = "/// This is documented\nfn documented() {}\n\nfn undocumented() {}";
        let violations = DocumentationValidator::check_function_documentation(code);

        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].1, "undocumented");
    }

    #[test]
    fn test_check_function_documentation_all_documented() {
        let code = "/// Function 1\nfn func1() {}\n\n/// Function 2\nfn func2() {}";
        let violations = DocumentationValidator::check_function_documentation(code);

        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_check_class_documentation() {
        let code = "/// This is documented\nstruct Documented {}\n\nstruct Undocumented {}";
        let violations = DocumentationValidator::check_class_documentation(code);

        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].1, "Undocumented");
    }

    #[test]
    fn test_check_class_documentation_all_documented() {
        let code = "/// Struct 1\nstruct Struct1 {}\n\n/// Struct 2\nstruct Struct2 {}";
        let violations = DocumentationValidator::check_class_documentation(code);

        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_check_jsdoc_comments() {
        let code = "/**\n * Documented function\n */\nfunction documented() {}\n\nfunction undocumented() {}";
        let violations = DocumentationValidator::check_jsdoc_comments(code);

        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].1, "undocumented");
    }

    #[test]
    fn test_check_python_docstrings() {
        let code = "def documented():\n    \"\"\"This is documented\"\"\"\n    pass\n\ndef undocumented():\n    pass";
        let violations = DocumentationValidator::check_python_docstrings(code);

        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].1, "undocumented");
    }

    #[test]
    fn test_suggest_documentation_fix_function() {
        let suggestion = DocumentationValidator::suggest_documentation_fix("function", "myFunc");
        assert!(suggestion.contains("myFunc"));
        assert!(suggestion.contains("JSDoc"));
    }

    #[test]
    fn test_suggest_documentation_fix_class() {
        let suggestion = DocumentationValidator::suggest_documentation_fix("class", "MyClass");
        assert!(suggestion.contains("MyClass"));
        assert!(suggestion.contains("class"));
    }

    #[test]
    fn test_has_any_documentation() {
        let code_with_docs = "/// This is documented\nfn test() {}";
        assert!(DocumentationValidator::has_any_documentation(code_with_docs));

        let code_without_docs = "fn test() {}";
        assert!(!DocumentationValidator::has_any_documentation(code_without_docs));
    }
}
