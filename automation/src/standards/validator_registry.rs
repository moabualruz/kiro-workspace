use crate::standards::validation_config_manager::StandardRule;
use crate::standards::validation_models::{CorrectionSuggestion, Violation};
use crate::standards::enforcement_types::{CodeLocation, ViolationSeverity};
use anyhow::{anyhow, Result};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// Trait for code validators that check code against specific standards
pub trait CodeValidator: Send + Sync {
    /// Validate code against a specific rule
    fn validate(
        &self,
        code: &str,
        rule: &StandardRule,
        file_path: &str,
    ) -> Result<Vec<Violation>>;

    /// Check if this validator supports the given language
    fn supports_language(&self, language: &str) -> bool;

    /// Get the name of this validator
    fn name(&self) -> &str;

    /// Get the language this validator is for
    fn language(&self) -> &str;
}

/// Registry for managing language-specific validators
pub struct ValidatorRegistry {
    validators: Arc<RwLock<HashMap<String, Vec<Arc<dyn CodeValidator>>>>>,
}

impl ValidatorRegistry {
    /// Create a new validator registry
    pub fn new() -> Self {
        Self {
            validators: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Register a validator for a language
    pub fn register(&self, language: &str, validator: Arc<dyn CodeValidator>) -> Result<()> {
        let mut validators = self.validators.write().unwrap();
        validators
            .entry(language.to_string())
            .or_insert_with(Vec::new)
            .push(validator);
        Ok(())
    }

    /// Get validators for a language
    pub fn get_validators(&self, language: &str) -> Result<Vec<Arc<dyn CodeValidator>>> {
        let validators = self.validators.read().unwrap();
        validators
            .get(language)
            .cloned()
            .ok_or_else(|| anyhow!("No validators registered for language: {}", language))
    }

    /// Check if validators are registered for a language
    pub fn has_validators(&self, language: &str) -> bool {
        let validators = self.validators.read().unwrap();
        validators.contains_key(language)
    }

    /// Get all registered languages
    pub fn get_languages(&self) -> Vec<String> {
        let validators = self.validators.read().unwrap();
        validators.keys().cloned().collect()
    }

    /// Clear all validators
    pub fn clear(&self) {
        let mut validators = self.validators.write().unwrap();
        validators.clear();
    }
}

impl Default for ValidatorRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// Base utilities for validators
pub struct ValidatorUtils;

impl ValidatorUtils {
    /// Extract line and column information from code
    pub fn extract_location(
        code: &str,
        match_start: usize,
        match_end: usize,
        file_path: &str,
    ) -> CodeLocation {
        let mut line = 1;
        let mut column = 1;
        let mut context = String::new();

        for (i, ch) in code.chars().enumerate() {
            if i == match_start {
                // Extract context around the match
                let context_start = if i > 40 { i - 40 } else { 0 };
                let context_end = if i + (match_end - match_start) + 40 < code.len() {
                    i + (match_end - match_start) + 40
                } else {
                    code.len()
                };
                context = code[context_start..context_end].to_string();
                break;
            }

            if ch == '\n' {
                line += 1;
                column = 1;
            } else {
                column += 1;
            }
        }

        CodeLocation::new(file_path.to_string(), line, column, context)
    }

    /// Extract code snippet for a specific line
    pub fn extract_snippet(code: &str, line: usize) -> String {
        let lines: Vec<&str> = code.lines().collect();
        if line > 0 && line <= lines.len() {
            lines[line - 1].to_string()
        } else {
            String::new()
        }
    }

    /// Extract all lines of code
    pub fn extract_lines(code: &str) -> Vec<String> {
        code.lines().map(|l| l.to_string()).collect()
    }

    /// Find all matches of a pattern in code
    pub fn find_pattern_matches(code: &str, pattern: &regex::Regex) -> Vec<(usize, usize, String)> {
        let mut matches = Vec::new();
        for mat in pattern.find_iter(code) {
            matches.push((mat.start(), mat.end(), mat.as_str().to_string()));
        }
        matches
    }

    /// Create a violation from a match
    pub fn create_violation(
        rule_id: String,
        rule_name: String,
        severity: ViolationSeverity,
        location: CodeLocation,
        message: String,
        code_snippet: String,
    ) -> Violation {
        Violation::new(rule_id, rule_name, severity, location, message, code_snippet)
    }

    /// Create a deterministic correction suggestion
    pub fn create_deterministic_suggestion(
        description: String,
        corrected_code: String,
        guidance: String,
    ) -> CorrectionSuggestion {
        CorrectionSuggestion::deterministic(description, corrected_code, guidance)
    }

    /// Create a guidance-only correction suggestion
    pub fn create_guidance_suggestion(description: String, guidance: String) -> CorrectionSuggestion {
        CorrectionSuggestion::guidance_only(description, guidance)
    }

    /// Convert severity string to ViolationSeverity
    pub fn parse_severity(severity_str: &str) -> Result<ViolationSeverity> {
        match severity_str.to_lowercase().as_str() {
            "info" => Ok(ViolationSeverity::Info),
            "warning" => Ok(ViolationSeverity::Warning),
            "error" => Ok(ViolationSeverity::Error),
            "critical" => Ok(ViolationSeverity::Critical),
            _ => Err(anyhow!("Invalid severity level: {}", severity_str)),
        }
    }
}

/// Pattern matching utilities for validators
pub struct PatternMatcher;

impl PatternMatcher {
    /// Compile a regex pattern with error handling
    pub fn compile_pattern(pattern: &str) -> Result<regex::Regex> {
        regex::Regex::new(pattern)
            .map_err(|e| anyhow!("Failed to compile regex pattern: {}", e))
    }

    /// Check if a string matches a pattern
    pub fn matches(pattern: &regex::Regex, text: &str) -> bool {
        pattern.is_match(text)
    }

    /// Find all matches in text
    pub fn find_all(pattern: &regex::Regex, text: &str) -> Vec<(usize, usize)> {
        pattern
            .find_iter(text)
            .map(|m| (m.start(), m.end()))
            .collect()
    }

    /// Replace matches in text
    pub fn replace_all(pattern: &regex::Regex, text: &str, replacement: &str) -> String {
        pattern.replace_all(text, replacement).to_string()
    }

    /// Extract captured groups from a match
    pub fn extract_groups(pattern: &regex::Regex, text: &str) -> Vec<Vec<String>> {
        let mut results = Vec::new();
        for cap in pattern.captures_iter(text) {
            let mut groups = Vec::new();
            for i in 0..cap.len() {
                if let Some(m) = cap.get(i) {
                    groups.push(m.as_str().to_string());
                }
            }
            results.push(groups);
        }
        results
    }
}

/// AST parsing utilities for validators
pub struct AstParser;

impl AstParser {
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
            if let Ok(regex) = regex::Regex::new(pattern_str) {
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

    /// Extract function declarations from code
    pub fn extract_functions(code: &str) -> Vec<(String, usize)> {
        let mut functions = Vec::new();
        let pattern = regex::Regex::new(r"(?:async\s+)?function\s+([a-zA-Z_$][a-zA-Z0-9_$]*)")
            .unwrap();

        for cap in pattern.captures_iter(code) {
            if let Some(name_match) = cap.get(1) {
                let name = name_match.as_str().to_string();
                let line = code[..name_match.start()].matches('\n').count() + 1;
                functions.push((name, line));
            }
        }

        functions
    }

    /// Extract class declarations from code
    pub fn extract_classes(code: &str) -> Vec<(String, usize)> {
        let mut classes = Vec::new();
        let pattern = regex::Regex::new(r"class\s+([a-zA-Z_$][a-zA-Z0-9_$]*)").unwrap();

        for cap in pattern.captures_iter(code) {
            if let Some(name_match) = cap.get(1) {
                let name = name_match.as_str().to_string();
                let line = code[..name_match.start()].matches('\n').count() + 1;
                classes.push((name, line));
            }
        }

        classes
    }

    /// Count cyclomatic complexity of a function
    pub fn count_complexity(code: &str) -> usize {
        let mut complexity = 1;

        // Count decision points
        let decision_keywords = vec!["if", "else if", "else", "case", "catch", "for", "while"];

        for keyword in decision_keywords {
            complexity += code.matches(keyword).count();
        }

        // Count logical operators
        complexity += code.matches("&&").count();
        complexity += code.matches("||").count();
        complexity += code.matches("?").count(); // Ternary operator

        complexity
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validator_registry_creation() {
        let registry = ValidatorRegistry::new();
        assert_eq!(registry.get_languages().len(), 0);
    }

    #[test]
    fn test_validator_registry_has_validators() {
        let registry = ValidatorRegistry::new();
        assert!(!registry.has_validators("typescript"));
    }

    #[test]
    fn test_pattern_matcher_compile() {
        let pattern = PatternMatcher::compile_pattern(r"^[a-z]+$");
        assert!(pattern.is_ok());
    }

    #[test]
    fn test_pattern_matcher_compile_invalid() {
        let pattern = PatternMatcher::compile_pattern(r"[invalid(");
        assert!(pattern.is_err());
    }

    #[test]
    fn test_pattern_matcher_matches() {
        let pattern = PatternMatcher::compile_pattern(r"^[a-z]+$").unwrap();
        assert!(PatternMatcher::matches(&pattern, "hello"));
        assert!(!PatternMatcher::matches(&pattern, "Hello"));
    }

    #[test]
    fn test_pattern_matcher_find_all() {
        let pattern = PatternMatcher::compile_pattern(r"\d+").unwrap();
        let matches = PatternMatcher::find_all(&pattern, "abc123def456");
        assert_eq!(matches.len(), 2);
    }

    #[test]
    fn test_pattern_matcher_replace_all() {
        let pattern = PatternMatcher::compile_pattern(r"\d+").unwrap();
        let result = PatternMatcher::replace_all(&pattern, "abc123def456", "X");
        assert_eq!(result, "abcXdefX");
    }

    #[test]
    fn test_validator_utils_parse_severity() {
        assert_eq!(
            ValidatorUtils::parse_severity("info").unwrap(),
            ViolationSeverity::Info
        );
        assert_eq!(
            ValidatorUtils::parse_severity("warning").unwrap(),
            ViolationSeverity::Warning
        );
        assert_eq!(
            ValidatorUtils::parse_severity("error").unwrap(),
            ViolationSeverity::Error
        );
        assert_eq!(
            ValidatorUtils::parse_severity("critical").unwrap(),
            ViolationSeverity::Critical
        );
    }

    #[test]
    fn test_validator_utils_parse_severity_invalid() {
        assert!(ValidatorUtils::parse_severity("invalid").is_err());
    }

    #[test]
    fn test_ast_parser_extract_identifiers() {
        let code = "let myVar = 5;\nconst MyClass = class {};\nfunction doSomething() {}";
        let identifiers = AstParser::extract_identifiers(code);

        assert!(identifiers.iter().any(|(name, _, _)| name == "myVar"));
        assert!(identifiers.iter().any(|(name, _, _)| name == "MyClass"));
        assert!(identifiers.iter().any(|(name, _, _)| name == "doSomething"));
    }

    #[test]
    fn test_ast_parser_extract_functions() {
        let code = "function foo() {}\nasync function bar() {}";
        let functions = AstParser::extract_functions(code);

        assert_eq!(functions.len(), 2);
        assert!(functions.iter().any(|(name, _)| name == "foo"));
        assert!(functions.iter().any(|(name, _)| name == "bar"));
    }

    #[test]
    fn test_ast_parser_extract_classes() {
        let code = "class Foo {}\nclass Bar {}";
        let classes = AstParser::extract_classes(code);

        assert_eq!(classes.len(), 2);
        assert!(classes.iter().any(|(name, _)| name == "Foo"));
        assert!(classes.iter().any(|(name, _)| name == "Bar"));
    }

    #[test]
    fn test_ast_parser_count_complexity() {
        let code = "if (x) { if (y) { } }";
        let complexity = AstParser::count_complexity(code);
        assert!(complexity > 1);
    }

    #[test]
    fn test_validator_utils_extract_snippet() {
        let code = "line 1\nline 2\nline 3";
        let snippet = ValidatorUtils::extract_snippet(code, 2);
        assert_eq!(snippet, "line 2");
    }

    #[test]
    fn test_validator_utils_extract_lines() {
        let code = "line 1\nline 2\nline 3";
        let lines = ValidatorUtils::extract_lines(code);
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0], "line 1");
        assert_eq!(lines[1], "line 2");
        assert_eq!(lines[2], "line 3");
    }
}
