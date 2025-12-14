use crate::infrastructure::standards::enforcement_types::{CodeLocation, ViolationSeverity};
use crate::infrastructure::standards::validation_config_manager::StandardRule;
use crate::infrastructure::standards::validation_models::{CorrectionSuggestion, Violation};
use anyhow::{anyhow, Result};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// Type alias for validator registry storage
type ValidatorMap = Arc<RwLock<HashMap<String, Vec<Arc<dyn CodeValidator>>>>>;

/// Trait for code validators that check code against specific standards
pub trait CodeValidator: Send + Sync {
    /// Validate code against a specific rule
    fn validate(&self, code: &str, rule: &StandardRule, file_path: &str) -> Result<Vec<Violation>>;

    /// Check if this validator supports the given language
    fn supports_language(&self, language: &str) -> bool;

    /// Get the name of this validator
    fn name(&self) -> &str;

    /// Get the language this validator is for
    fn language(&self) -> &str;
}

/// Registry for managing language-specific validators
pub struct ValidatorRegistry {
    validators: ValidatorMap,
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
        let mut validators = self
            .validators
            .write()
            .map_err(|e| anyhow!("Failed to acquire write lock: {}", e))?;
        validators
            .entry(language.to_string())
            .or_default()
            .push(validator);
        Ok(())
    }

    /// Get validators for a language
    pub fn get_validators(&self, language: &str) -> Result<Vec<Arc<dyn CodeValidator>>> {
        let validators = self
            .validators
            .read()
            .map_err(|e| anyhow!("Failed to acquire read lock: {}", e))?;
        validators
            .get(language)
            .cloned()
            .ok_or_else(|| anyhow!("No validators registered for language: {}", language))
    }

    /// Check if validators are registered for a language
    pub fn has_validators(&self, language: &str) -> bool {
        self.validators
            .read()
            .map(|validators| validators.contains_key(language))
            .unwrap_or(false)
    }

    /// Get all registered languages
    pub fn get_languages(&self) -> Vec<String> {
        self.validators
            .read()
            .map(|validators| validators.keys().cloned().collect())
            .unwrap_or_default()
    }

    /// Clear all validators
    pub fn clear(&self) {
        if let Ok(mut validators) = self.validators.write() {
            validators.clear();
        }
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

        for (byte_idx, ch) in code.char_indices() {
            if byte_idx == match_start {
                // Extract context around the match
                let context_start = byte_idx.saturating_sub(40);
                let context_end = if byte_idx + (match_end - match_start) + 40 < code.len() {
                    byte_idx + (match_end - match_start) + 40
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
        Violation::new(
            rule_id,
            rule_name,
            severity,
            location,
            message,
            code_snippet,
        )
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
    pub fn create_guidance_suggestion(
        description: String,
        guidance: String,
    ) -> CorrectionSuggestion {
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
        regex::Regex::new(pattern).map_err(|e| anyhow!("Failed to compile regex pattern: {}", e))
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
            for (i, _) in cap.iter().enumerate() {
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
            .expect("valid regex pattern");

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
        let pattern =
            regex::Regex::new(r"class\s+([a-zA-Z_$][a-zA-Z0-9_$]*)").expect("valid regex pattern");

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
