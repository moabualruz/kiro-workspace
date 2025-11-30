use crate::infrastructure::standards::configuration::{StandardDefinition, StandardRuleDefinition};
use crate::infrastructure::standards::enforcement_types::{
    CodeLocation, StandardViolation, ValidationResult, ViolationSeverity,
};
use crate::infrastructure::standards::errors::{
    StandardsEnforcementError, StandardsEnforcementResult,
};
use regex::Regex;
use std::collections::HashMap;
use std::sync::Mutex;

/// Trait for validating code against standards
pub trait StandardsValidator: Send + Sync {
    /// Validate code against all standards
    fn validate_code(
        &self,
        code: &str,
        language: &str,
    ) -> StandardsEnforcementResult<ValidationResult>;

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
        let mut cache = self.pattern_cache.lock().map_err(|e| {
            StandardsEnforcementError::ValidationError(format!("Lock error: {}", e))
        })?;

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
    fn extract_location(&self, code: &str, match_text: &str, file: &str) -> CodeLocation {
        let mut line = 1;
        let mut column = 1;
        let mut context = String::new();

        for (byte_idx, ch) in code.char_indices() {
            if code[byte_idx..].starts_with(match_text) {
                // Found the match, extract context
                let start = byte_idx.saturating_sub(40);
                let end = if byte_idx + match_text.len() + 40 < code.len() {
                    byte_idx + match_text.len() + 40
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
    Camel,
    /// PascalCase: starts with uppercase, no separators
    Pascal,
    /// snake_case: lowercase with underscores
    Snake,
    /// SCREAMING_SNAKE_CASE: uppercase with underscores
    ScreamingSnake,
    /// kebab-case: lowercase with hyphens
    Kebab,
}

impl NamingPattern {
    /// Get the regex pattern for this naming convention
    pub fn pattern(&self) -> &'static str {
        match self {
            NamingPattern::Camel => r"^[a-z][a-zA-Z0-9]*$",
            NamingPattern::Pascal => r"^[A-Z][a-zA-Z0-9]*$",
            NamingPattern::Snake => r"^[a-z_][a-z0-9_]*$",
            NamingPattern::ScreamingSnake => r"^[A-Z_][A-Z0-9_]*$",
            NamingPattern::Kebab => r"^[a-z][a-z0-9-]*$",
        }
    }

    /// Get a human-readable description
    pub fn description(&self) -> &'static str {
        match self {
            NamingPattern::Camel => "camelCase",
            NamingPattern::Pascal => "PascalCase",
            NamingPattern::Snake => "snake_case",
            NamingPattern::ScreamingSnake => "SCREAMING_SNAKE_CASE",
            NamingPattern::Kebab => "kebab-case",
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
        let function_pattern =
            Regex::new(r"(?:pub\s+)?(?:async\s+)?fn\s+([a-zA-Z_][a-zA-Z0-9_]*)\s*\(")
                .expect("valid regex pattern");

        for (line_idx, line) in lines.iter().enumerate() {
            if let Some(cap) = function_pattern.captures(line) {
                let func_name = cap
                    .get(1)
                    .expect("capture group exists")
                    .as_str()
                    .to_string();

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
        let class_pattern =
            Regex::new(r"(?:pub\s+)?(?:struct|class|interface)\s+([a-zA-Z_][a-zA-Z0-9_]*)\s*[{<]")
                .expect("valid regex pattern");

        for (line_idx, line) in lines.iter().enumerate() {
            if let Some(cap) = class_pattern.captures(line) {
                let class_name = cap
                    .get(1)
                    .expect("capture group exists")
                    .as_str()
                    .to_string();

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
        let function_pattern =
            Regex::new(r"(?:export\s+)?(?:async\s+)?function\s+([a-zA-Z_][a-zA-Z0-9_]*)\s*\(")
                .expect("valid regex pattern");

        for (line_idx, line) in lines.iter().enumerate() {
            if let Some(cap) = function_pattern.captures(line) {
                let func_name = cap
                    .get(1)
                    .expect("capture group exists")
                    .as_str()
                    .to_string();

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
        let function_pattern =
            Regex::new(r"def\s+([a-zA-Z_][a-zA-Z0-9_]*)\s*\(").expect("valid regex pattern");

        for (line_idx, line) in lines.iter().enumerate() {
            if let Some(cap) = function_pattern.captures(line) {
                let func_name = cap
                    .get(1)
                    .expect("capture group exists")
                    .as_str()
                    .to_string();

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
        code.contains("///")
            || code.contains("/**")
            || code.contains("//")
            || code.contains("\"\"\"")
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
        let regex = Regex::new(pattern.pattern()).expect("valid regex pattern");
        regex.is_match(name)
    }

    /// Extract identifiers from code (variables, functions, classes)
    pub fn extract_identifiers(code: &str) -> Vec<(String, usize, usize)> {
        let mut identifiers = Vec::new();

        // Pattern to match identifiers: let/const/var/function/class followed by identifier
        let patterns = vec![
            (
                r"(?:let|const|var)\s+([a-zA-Z_$][a-zA-Z0-9_$]*)",
                "variable",
            ),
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
            NamingPattern::Camel => {
                let mut result = String::new();
                let mut capitalize_next = false;
                for ch in name.chars() {
                    if ch == '_' || ch == '-' {
                        capitalize_next = true;
                    } else if capitalize_next {
                        if let Some(upper_ch) = ch.to_uppercase().next() {
                            result.push(upper_ch);
                        }
                        capitalize_next = false;
                    } else if result.is_empty() {
                        if let Some(lower_ch) = ch.to_lowercase().next() {
                            result.push(lower_ch);
                        }
                    } else {
                        result.push(ch);
                    }
                }
                result
            },
            NamingPattern::Pascal => {
                let mut result = String::new();
                let mut capitalize_next = true;
                for ch in name.chars() {
                    if ch == '_' || ch == '-' {
                        capitalize_next = true;
                    } else if capitalize_next {
                        if let Some(upper_ch) = ch.to_uppercase().next() {
                            result.push(upper_ch);
                        }
                        capitalize_next = false;
                    } else {
                        result.push(ch);
                    }
                }
                result
            },
            NamingPattern::Snake => {
                let mut result = String::new();
                for (i, ch) in name.chars().enumerate() {
                    if i > 0 && ch.is_uppercase() {
                        result.push('_');
                        if let Some(lower_ch) = ch.to_lowercase().next() {
                            result.push(lower_ch);
                        }
                    } else if ch == '-' {
                        result.push('_');
                    } else if let Some(lower_ch) = ch.to_lowercase().next() {
                        result.push(lower_ch);
                    }
                }
                result
            },
            NamingPattern::ScreamingSnake => {
                let mut result = String::new();
                let mut prev_was_upper = false;
                for (i, ch) in name.chars().enumerate() {
                    if ch == '_' || ch == '-' {
                        result.push('_');
                        prev_was_upper = false;
                    } else if i > 0
                        && ch.is_uppercase()
                        && !prev_was_upper
                        && !result.ends_with('_')
                    {
                        result.push('_');
                        if let Some(upper_ch) = ch.to_uppercase().next() {
                            result.push(upper_ch);
                        }
                        prev_was_upper = true;
                    } else {
                        if let Some(upper_ch) = ch.to_uppercase().next() {
                            result.push(upper_ch);
                        }
                        prev_was_upper = ch.is_uppercase();
                    }
                }
                result
            },
            NamingPattern::Kebab => {
                let mut result = String::new();
                for (i, ch) in name.chars().enumerate() {
                    if i > 0 && ch.is_uppercase() {
                        result.push('-');
                        if let Some(lower_ch) = ch.to_lowercase().next() {
                            result.push(lower_ch);
                        }
                    } else if ch == '_' {
                        result.push('-');
                    } else if let Some(lower_ch) = ch.to_lowercase().next() {
                        result.push(lower_ch);
                    }
                }
                result
            },
        }
    }
}

impl StandardsValidator for BasicStandardsValidator {
    fn validate_code(
        &self,
        _code: &str,
        _language: &str,
    ) -> StandardsEnforcementResult<ValidationResult> {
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
