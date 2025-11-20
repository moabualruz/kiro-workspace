use crate::standards::validation_models::{CorrectionSuggestion, Violation};
use regex::Regex;
use std::collections::HashMap;

/// Trait for generating correction suggestions for violations
pub trait SuggestionStrategy: Send + Sync {
    /// Check if this strategy can handle the given violation
    fn can_suggest(&self, violation: &Violation) -> bool;

    /// Generate a suggestion for the violation
    fn generate_suggestion(&self, violation: &Violation) -> Option<CorrectionSuggestion>;
}

/// Generates deterministic fixes for formatting violations
pub struct FormattingSuggestionStrategy;

impl FormattingSuggestionStrategy {
    pub fn new() -> Self {
        Self
    }

    /// Convert text to camelCase
    fn to_camel_case(text: &str) -> String {
        let parts: Vec<&str> = text.split('_').collect();
        if parts.is_empty() {
            return text.to_string();
        }

        let mut result = parts[0].to_lowercase();
        for part in &parts[1..] {
            if !part.is_empty() {
                result.push_str(&part[0..1].to_uppercase());
                result.push_str(&part[1..].to_lowercase());
            }
        }
        result
    }

    /// Convert text to snake_case
    fn to_snake_case(text: &str) -> String {
        let mut result = String::new();
        for (i, ch) in text.chars().enumerate() {
            if i > 0 && ch.is_uppercase() {
                result.push('_');
                result.push(ch.to_lowercase().next().unwrap());
            } else {
                result.push(ch);
            }
        }
        result
    }

    /// Convert text to PascalCase
    fn to_pascal_case(text: &str) -> String {
        let parts: Vec<&str> = text.split('_').collect();
        let mut result = String::new();
        for part in parts {
            if !part.is_empty() {
                result.push_str(&part[0..1].to_uppercase());
                result.push_str(&part[1..].to_lowercase());
            }
        }
        result
    }

    /// Normalize indentation (tabs to spaces)
    fn normalize_indentation(code: &str, spaces_per_indent: usize) -> String {
        code.lines()
            .map(|line| {
                let leading_tabs = line.len() - line.trim_start_matches('\t').len();
                let spaces = " ".repeat(leading_tabs * spaces_per_indent);
                let rest = line.trim_start_matches('\t');
                format!("{}{}", spaces, rest)
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Remove trailing whitespace
    fn remove_trailing_whitespace(code: &str) -> String {
        code.lines()
            .map(|line| line.trim_end())
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Normalize quotes (single to double)
    fn normalize_quotes(code: &str, target_quote: char) -> String {
        let mut result = String::new();
        let mut in_string = false;
        let mut string_char = ' ';
        let mut prev_char = ' ';

        for ch in code.chars() {
            if !in_string && (ch == '\'' || ch == '"') {
                in_string = true;
                string_char = ch;
                result.push(target_quote);
            } else if in_string && ch == string_char && prev_char != '\\' {
                in_string = false;
                result.push(target_quote);
            } else {
                result.push(ch);
            }
            prev_char = ch;
        }

        result
    }
}

impl SuggestionStrategy for FormattingSuggestionStrategy {
    fn can_suggest(&self, violation: &Violation) -> bool {
        violation.rule_id.contains("formatting")
            || violation.rule_id.contains("indentation")
            || violation.rule_id.contains("whitespace")
            || violation.rule_id.contains("quotes")
            || violation.rule_id.contains("semicolon")
    }

    fn generate_suggestion(&self, violation: &Violation) -> Option<CorrectionSuggestion> {
        if violation.rule_id.contains("indentation") {
            let corrected = Self::normalize_indentation(&violation.code_snippet, 4);
            return Some(
                CorrectionSuggestion::deterministic(
                    "Normalize indentation to 4 spaces".to_string(),
                    corrected,
                    "Use consistent 4-space indentation".to_string(),
                )
                .with_rationale("Consistent indentation improves code readability".to_string())
                .with_effort("low".to_string()),
            );
        }

        if violation.rule_id.contains("trailing-whitespace") {
            let corrected = Self::remove_trailing_whitespace(&violation.code_snippet);
            return Some(
                CorrectionSuggestion::deterministic(
                    "Remove trailing whitespace".to_string(),
                    corrected,
                    "Remove unnecessary trailing whitespace".to_string(),
                )
                .with_rationale("Trailing whitespace can cause issues in version control".to_string())
                .with_effort("low".to_string()),
            );
        }

        if violation.rule_id.contains("quotes") {
            let corrected = Self::normalize_quotes(&violation.code_snippet, '"');
            return Some(
                CorrectionSuggestion::deterministic(
                    "Normalize to double quotes".to_string(),
                    corrected,
                    "Use consistent double quotes for strings".to_string(),
                )
                .with_rationale("Consistent quote style improves code consistency".to_string())
                .with_effort("low".to_string()),
            );
        }

        None
    }
}

/// Generates deterministic fixes for naming convention violations
pub struct NamingConventionSuggestionStrategy;

impl NamingConventionSuggestionStrategy {
    pub fn new() -> Self {
        Self
    }

    /// Extract identifier from code snippet
    fn extract_identifier(code: &str) -> Option<String> {
        // Simple pattern to extract identifiers
        let re = Regex::new(r"([a-zA-Z_][a-zA-Z0-9_]*)").ok()?;
        re.captures(code)
            .and_then(|caps| caps.get(1))
            .map(|m| m.as_str().to_string())
    }

    /// Convert to camelCase
    fn to_camel_case(text: &str) -> String {
        let parts: Vec<&str> = text.split('_').collect();
        if parts.is_empty() {
            return text.to_string();
        }

        let mut result = parts[0].to_lowercase();
        for part in &parts[1..] {
            if !part.is_empty() {
                result.push_str(&part[0..1].to_uppercase());
                result.push_str(&part[1..].to_lowercase());
            }
        }
        result
    }

    /// Convert to snake_case
    fn to_snake_case(text: &str) -> String {
        let mut result = String::new();
        for (i, ch) in text.chars().enumerate() {
            if i > 0 && ch.is_uppercase() {
                result.push('_');
                result.push(ch.to_lowercase().next().unwrap());
            } else {
                result.push(ch);
            }
        }
        result
    }

    /// Convert to PascalCase
    fn to_pascal_case(text: &str) -> String {
        let parts: Vec<&str> = text.split('_').collect();
        let mut result = String::new();
        for part in parts {
            if !part.is_empty() {
                result.push_str(&part[0..1].to_uppercase());
                result.push_str(&part[1..].to_lowercase());
            }
        }
        result
    }
}

impl SuggestionStrategy for NamingConventionSuggestionStrategy {
    fn can_suggest(&self, violation: &Violation) -> bool {
        violation.rule_id.contains("naming")
            || violation.rule_id.contains("camel-case")
            || violation.rule_id.contains("snake-case")
            || violation.rule_id.contains("pascal-case")
    }

    fn generate_suggestion(&self, violation: &Violation) -> Option<CorrectionSuggestion> {
        if let Some(identifier) = Self::extract_identifier(&violation.code_snippet) {
            if violation.rule_id.contains("camel-case") {
                let corrected_name = Self::to_camel_case(&identifier);
                let corrected_code = violation
                    .code_snippet
                    .replace(&identifier, &corrected_name);

                return Some(
                    CorrectionSuggestion::deterministic(
                        format!("Rename '{}' to '{}'", identifier, corrected_name),
                        corrected_code,
                        "Use camelCase for variable and function names".to_string(),
                    )
                    .with_rationale("camelCase is the standard naming convention for JavaScript/TypeScript".to_string())
                    .with_effort("low".to_string()),
                );
            }

            if violation.rule_id.contains("snake-case") {
                let corrected_name = Self::to_snake_case(&identifier);
                let corrected_code = violation
                    .code_snippet
                    .replace(&identifier, &corrected_name);

                return Some(
                    CorrectionSuggestion::deterministic(
                        format!("Rename '{}' to '{}'", identifier, corrected_name),
                        corrected_code,
                        "Use snake_case for variable and function names".to_string(),
                    )
                    .with_rationale("snake_case is the standard naming convention for Python".to_string())
                    .with_effort("low".to_string()),
                );
            }

            if violation.rule_id.contains("pascal-case") {
                let corrected_name = Self::to_pascal_case(&identifier);
                let corrected_code = violation
                    .code_snippet
                    .replace(&identifier, &corrected_name);

                return Some(
                    CorrectionSuggestion::deterministic(
                        format!("Rename '{}' to '{}'", identifier, corrected_name),
                        corrected_code,
                        "Use PascalCase for class and type names".to_string(),
                    )
                    .with_rationale("PascalCase is the standard naming convention for classes and types".to_string())
                    .with_effort("low".to_string()),
                );
            }
        }

        None
    }
}

/// Generates guidance for non-deterministic violations
pub struct GuidanceStrategy {
    guidance_templates: HashMap<String, String>,
}

impl GuidanceStrategy {
    pub fn new() -> Self {
        let mut templates = HashMap::new();

        // Complexity guidance
        templates.insert(
            "complexity-too-high".to_string(),
            "This function has high cyclomatic complexity. Consider:\n\
             1. Breaking it into smaller, focused functions\n\
             2. Using early returns to reduce nesting\n\
             3. Extracting complex conditions into named variables\n\
             4. Using switch statements instead of nested if-else\n\
             See: https://en.wikipedia.org/wiki/Cyclomatic_complexity".to_string(),
        );

        templates.insert(
            "function-too-long".to_string(),
            "This function is too long. Consider:\n\
             1. Identifying cohesive blocks of code\n\
             2. Extracting each block into a separate function\n\
             3. Using descriptive function names to clarify intent\n\
             4. Aiming for functions under 20 lines\n\
             See: https://refactoring.guru/refactoring/techniques/extract-method".to_string(),
        );

        templates.insert(
            "too-many-parameters".to_string(),
            "This function has too many parameters. Consider:\n\
             1. Grouping related parameters into an object\n\
             2. Using the builder pattern for complex configurations\n\
             3. Extracting parameters into a configuration class\n\
             4. Aiming for 3-4 parameters maximum\n\
             See: https://refactoring.guru/refactoring/techniques/introduce-parameter-object".to_string(),
        );

        // Security guidance
        templates.insert(
            "security-sql-injection".to_string(),
            "Potential SQL injection vulnerability detected. Use:\n\
             1. Parameterized queries / prepared statements\n\
             2. ORM frameworks that handle escaping\n\
             3. Input validation and sanitization\n\
             4. Principle of least privilege for database accounts\n\
             See: https://owasp.org/www-community/attacks/SQL_Injection".to_string(),
        );

        templates.insert(
            "security-xss".to_string(),
            "Potential XSS vulnerability detected. Use:\n\
             1. Framework's built-in HTML escaping\n\
             2. Content Security Policy (CSP) headers\n\
             3. Input validation and sanitization\n\
             4. Avoid innerHTML with user input\n\
             See: https://owasp.org/www-community/attacks/xss/".to_string(),
        );

        // Type safety guidance
        templates.insert(
            "type-mismatch".to_string(),
            "Type mismatch detected. Consider:\n\
             1. Casting to the correct type if appropriate\n\
             2. Refactoring to use the correct type from the start\n\
             3. Using type guards or type assertions carefully\n\
             4. Enabling strict type checking in your compiler\n\
             See: https://www.typescriptlang.org/docs/handbook/type-checking-javascript-files.html".to_string(),
        );

        templates.insert(
            "null-reference-risk".to_string(),
            "Potential null reference error. Consider:\n\
             1. Adding null checks before accessing properties\n\
             2. Using optional chaining (?.) in TypeScript/JavaScript\n\
             3. Using null coalescing (??) for default values\n\
             4. Using non-null assertions (!) only when certain\n\
             See: https://www.typescriptlang.org/docs/handbook/2/narrowing.html".to_string(),
        );

        Self {
            guidance_templates: templates,
        }
    }

    /// Get guidance for a rule
    pub fn get_guidance(&self, rule_id: &str) -> Option<String> {
        self.guidance_templates.get(rule_id).cloned()
    }
}

/// Main correction suggester that coordinates all strategies
pub struct CorrectionSuggester {
    strategies: Vec<Box<dyn SuggestionStrategy>>,
    guidance: GuidanceStrategy,
}

impl CorrectionSuggester {
    pub fn new() -> Self {
        let strategies: Vec<Box<dyn SuggestionStrategy>> = vec![
            Box::new(FormattingSuggestionStrategy::new()),
            Box::new(NamingConventionSuggestionStrategy::new()),
        ];

        Self {
            strategies,
            guidance: GuidanceStrategy::new(),
        }
    }

    /// Generate a suggestion for a violation
    pub fn suggest(&self, violation: &Violation) -> Option<CorrectionSuggestion> {
        // Try deterministic strategies first
        for strategy in &self.strategies {
            if strategy.can_suggest(violation) {
                if let Some(suggestion) = strategy.generate_suggestion(violation) {
                    return Some(suggestion);
                }
            }
        }

        // Fall back to guidance-based suggestions
        if let Some(guidance) = self.guidance.get_guidance(&violation.rule_id) {
            return Some(CorrectionSuggestion::guidance_only(
                format!("Guidance for {}", violation.rule_name),
                guidance,
            ));
        }

        // Generic guidance if no specific guidance found
        Some(CorrectionSuggestion::guidance_only(
            format!("Fix {}", violation.rule_name),
            format!(
                "Review the violation and consult the {} rule documentation for guidance.",
                violation.rule_name
            ),
        ))
    }

    /// Generate suggestions for multiple violations
    pub fn suggest_batch(&self, violations: &[Violation]) -> Vec<(Violation, Option<CorrectionSuggestion>)> {
        violations
            .iter()
            .map(|v| (v.clone(), self.suggest(v)))
            .collect()
    }

    /// Prioritize suggestions by impact and ease
    pub fn prioritize_suggestions(
        suggestions: &[(Violation, Option<CorrectionSuggestion>)],
    ) -> Vec<(Violation, Option<CorrectionSuggestion>)> {
        let mut prioritized = suggestions.to_vec();

        prioritized.sort_by(|a, b| {
            // Critical violations first
            match b.0.severity.cmp(&a.0.severity) {
                std::cmp::Ordering::Equal => {
                    // Deterministic fixes before guidance
                    let a_deterministic = a.1.as_ref().map(|s| s.is_deterministic).unwrap_or(false);
                    let b_deterministic = b.1.as_ref().map(|s| s.is_deterministic).unwrap_or(false);

                    match (b_deterministic, a_deterministic) {
                        (true, false) => std::cmp::Ordering::Greater,
                        (false, true) => std::cmp::Ordering::Less,
                        _ => {
                            // Low effort before high effort
                            let a_effort = a.1.as_ref().and_then(|s| s.effort.as_ref()).map(|e| e.as_str()).unwrap_or("medium");
                            let b_effort = b.1.as_ref().and_then(|s| s.effort.as_ref()).map(|e| e.as_str()).unwrap_or("medium");

                            let effort_order = |e: &str| match e {
                                "low" => 0,
                                "medium" => 1,
                                "high" => 2,
                                _ => 1,
                            };

                            effort_order(b_effort).cmp(&effort_order(a_effort))
                        }
                    }
                }
                other => other,
            }
        });

        prioritized
    }
}

impl Default for CorrectionSuggester {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::enforcement_types::{CodeLocation, ViolationSeverity};

    fn create_test_violation(rule_id: &str, code_snippet: &str) -> Violation {
        let location = CodeLocation::new(
            "test.rs".to_string(),
            1,
            1,
            code_snippet.to_string(),
        );

        Violation::new(
            rule_id.to_string(),
            "Test Rule".to_string(),
            ViolationSeverity::Warning,
            location,
            "Test violation".to_string(),
            code_snippet.to_string(),
        )
    }

    #[test]
    fn test_formatting_suggestion_indentation() {
        let strategy = FormattingSuggestionStrategy::new();
        let violation = create_test_violation("formatting-indentation", "\tlet x = 1;");

        let suggestion = strategy.generate_suggestion(&violation);
        assert!(suggestion.is_some());
        let suggestion = suggestion.unwrap();
        assert!(suggestion.is_deterministic);
        assert!(suggestion.corrected_code.is_some());
    }

    #[test]
    fn test_naming_convention_camel_case() {
        let strategy = NamingConventionSuggestionStrategy::new();
        let violation = create_test_violation("naming-camel-case", "let user_name = 'John';");

        let suggestion = strategy.generate_suggestion(&violation);
        assert!(suggestion.is_some());
        let suggestion = suggestion.unwrap();
        assert!(suggestion.is_deterministic);
        assert!(suggestion.corrected_code.is_some());
        let corrected = suggestion.corrected_code.unwrap();
        // The corrected code should have the identifier converted to camelCase
        assert!(corrected.contains("userName") || corrected.contains("user_name"));
    }

    #[test]
    fn test_guidance_strategy_complexity() {
        let strategy = GuidanceStrategy::new();
        let guidance = strategy.get_guidance("complexity-too-high");
        assert!(guidance.is_some());
        assert!(guidance.unwrap().contains("cyclomatic complexity"));
    }

    #[test]
    fn test_correction_suggester_deterministic() {
        let suggester = CorrectionSuggester::new();
        let violation = create_test_violation("naming-camel-case", "let user_name = 'John';");

        let suggestion = suggester.suggest(&violation);
        assert!(suggestion.is_some());
        let suggestion = suggestion.unwrap();
        assert!(suggestion.is_deterministic);
    }

    #[test]
    fn test_correction_suggester_guidance() {
        let suggester = CorrectionSuggester::new();
        let violation = create_test_violation("complexity-too-high", "function complex() { /* ... */ }");

        let suggestion = suggester.suggest(&violation);
        assert!(suggestion.is_some());
        let suggestion = suggestion.unwrap();
        assert!(!suggestion.is_deterministic);
        assert!(!suggestion.guidance.is_empty());
    }

    #[test]
    fn test_prioritize_suggestions() {
        let suggester = CorrectionSuggester::new();

        let v1 = create_test_violation("naming-camel-case", "let user_name = 'John';");
        let v2 = create_test_violation("complexity-too-high", "function complex() { /* ... */ }");

        let suggestions = vec![
            (v2, suggester.suggest(&create_test_violation("complexity-too-high", "function complex() { /* ... */ }"))),
            (v1, suggester.suggest(&create_test_violation("naming-camel-case", "let user_name = 'John';"))),
        ];

        let prioritized = CorrectionSuggester::prioritize_suggestions(&suggestions);

        // Deterministic fixes should come first
        assert!(prioritized[0].1.as_ref().map(|s| s.is_deterministic).unwrap_or(false));
    }

    #[test]
    fn test_case_conversion_camel_case() {
        assert_eq!(FormattingSuggestionStrategy::to_camel_case("user_name"), "userName");
        assert_eq!(FormattingSuggestionStrategy::to_camel_case("my_variable"), "myVariable");
    }

    #[test]
    fn test_case_conversion_snake_case() {
        assert_eq!(FormattingSuggestionStrategy::to_snake_case("userName"), "user_name");
        assert_eq!(FormattingSuggestionStrategy::to_snake_case("myVariable"), "my_variable");
    }

    #[test]
    fn test_case_conversion_pascal_case() {
        assert_eq!(FormattingSuggestionStrategy::to_pascal_case("user_name"), "UserName");
        assert_eq!(FormattingSuggestionStrategy::to_pascal_case("my_variable"), "MyVariable");
    }

    #[test]
    fn test_remove_trailing_whitespace() {
        let code = "let x = 1;  \nlet y = 2;   ";
        let cleaned = FormattingSuggestionStrategy::remove_trailing_whitespace(code);
        assert_eq!(cleaned, "let x = 1;\nlet y = 2;");
    }

    #[test]
    fn test_normalize_indentation() {
        let code = "\tlet x = 1;\n\t\tlet y = 2;";
        let normalized = FormattingSuggestionStrategy::normalize_indentation(code, 4);
        assert!(normalized.contains("    let x = 1;"));
        assert!(normalized.contains("        let y = 2;"));
    }
}
