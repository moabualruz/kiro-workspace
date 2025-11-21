use crate::standards::enforcement_types::StandardViolation;
use std::collections::HashMap;

/// Trait for generating remediation suggestions for violations
pub trait RemediationEngine: Send + Sync {
    /// Generate remediation suggestions for a violation
    fn generate_suggestion(&self, violation: &StandardViolation) -> Option<String>;

    /// Generate suggestions for naming violations
    fn suggest_naming_fix(&self, violation: &StandardViolation) -> Option<String>;

    /// Generate suggestions for formatting violations
    fn suggest_formatting_fix(&self, violation: &StandardViolation) -> Option<String>;

    /// Generate suggestions for documentation violations
    fn suggest_documentation_fix(&self, violation: &StandardViolation) -> Option<String>;

    /// Generate language-specific suggestions
    fn suggest_language_specific_fix(&self, violation: &StandardViolation, language: &str) -> Option<String>;

    /// Generate suggestions for all violations
    fn generate_all_suggestions(&self, violations: &[StandardViolation]) -> Vec<String>;
}

/// Default implementation of RemediationEngine
pub struct DefaultRemediationEngine {
    /// Language-specific suggestion templates
    language_templates: HashMap<String, Vec<String>>,
}

impl DefaultRemediationEngine {
    /// Create a new DefaultRemediationEngine
    pub fn new() -> Self {
        let mut language_templates = HashMap::new();

        // TypeScript/JavaScript suggestions
        language_templates.insert(
            "typescript".to_string(),
            vec![
                "Use camelCase for variable and function names".to_string(),
                "Use PascalCase for class and interface names".to_string(),
                "Use UPPER_SNAKE_CASE for constants".to_string(),
                "Add JSDoc comments for public APIs".to_string(),
                "Use 2-space indentation".to_string(),
                "Limit lines to 120 characters".to_string(),
            ],
        );

        // Rust suggestions
        language_templates.insert(
            "rust".to_string(),
            vec![
                "Use snake_case for variable and function names".to_string(),
                "Use PascalCase for struct and enum names".to_string(),
                "Use UPPER_SNAKE_CASE for constants".to_string(),
                "Add doc comments for public items".to_string(),
                "Use 4-space indentation".to_string(),
                "Limit lines to 100 characters".to_string(),
            ],
        );

        // Python suggestions
        language_templates.insert(
            "python".to_string(),
            vec![
                "Use snake_case for variable and function names".to_string(),
                "Use PascalCase for class names".to_string(),
                "Use UPPER_SNAKE_CASE for constants".to_string(),
                "Add docstrings for functions and classes".to_string(),
                "Use 4-space indentation".to_string(),
                "Limit lines to 79 characters (PEP 8)".to_string(),
            ],
        );

        // Go suggestions
        language_templates.insert(
            "go".to_string(),
            vec![
                "Use camelCase for variable and function names".to_string(),
                "Use PascalCase for exported names".to_string(),
                "Add comments for exported items".to_string(),
                "Use tabs for indentation".to_string(),
                "Limit lines to 80 characters".to_string(),
            ],
        );

        // Java suggestions
        language_templates.insert(
            "java".to_string(),
            vec![
                "Use camelCase for variable and method names".to_string(),
                "Use PascalCase for class names".to_string(),
                "Use UPPER_SNAKE_CASE for constants".to_string(),
                "Add JavaDoc comments for public APIs".to_string(),
                "Use 4-space indentation".to_string(),
                "Limit lines to 100 characters".to_string(),
            ],
        );

        Self { language_templates }
    }

    /// Extract language from violation context
    fn extract_language(&self, violation: &StandardViolation) -> String {
        // Try to infer language from file extension
        if violation.location.file.ends_with(".ts") || violation.location.file.ends_with(".tsx") {
            "typescript".to_string()
        } else if violation.location.file.ends_with(".js") || violation.location.file.ends_with(".jsx") {
            "typescript".to_string()
        } else if violation.location.file.ends_with(".rs") {
            "rust".to_string()
        } else if violation.location.file.ends_with(".py") {
            "python".to_string()
        } else if violation.location.file.ends_with(".go") {
            "go".to_string()
        } else if violation.location.file.ends_with(".java") {
            "java".to_string()
        } else {
            "unknown".to_string()
        }
    }

    /// Generate naming convention suggestion
    fn generate_naming_suggestion(&self, violation: &StandardViolation) -> Option<String> {
        let message = violation.message.to_lowercase();

        if message.contains("camelcase") {
            Some("Rename to use camelCase format (e.g., myVariable, myFunction)".to_string())
        } else if message.contains("pascalcase") {
            Some("Rename to use PascalCase format (e.g., MyClass, MyInterface)".to_string())
        } else if message.contains("snake_case") {
            Some("Rename to use snake_case format (e.g., my_variable, my_function)".to_string())
        } else if message.contains("upper_snake_case") || message.contains("uppercase") {
            Some("Rename to use UPPER_SNAKE_CASE format (e.g., MY_CONSTANT)".to_string())
        } else if message.contains("naming") || message.contains("name") {
            Some("Review naming conventions and rename accordingly".to_string())
        } else {
            None
        }
    }

    /// Generate formatting suggestion
    fn generate_formatting_suggestion(&self, violation: &StandardViolation) -> Option<String> {
        let message = violation.message.to_lowercase();

        if message.contains("line length") || message.contains("exceeds") {
            Some("Break the line into multiple statements or reduce content".to_string())
        } else if message.contains("indentation") || message.contains("indent") {
            Some("Adjust indentation to match the configured standard".to_string())
        } else if message.contains("trailing whitespace") {
            Some("Remove trailing whitespace from the end of the line".to_string())
        } else if message.contains("blank line") || message.contains("consecutive") {
            Some("Reduce the number of consecutive blank lines".to_string())
        } else if message.contains("tab") {
            Some("Replace tabs with spaces for consistent indentation".to_string())
        } else if message.contains("space") {
            Some("Adjust spacing to match the configured standard".to_string())
        } else if message.contains("formatting") || message.contains("format") {
            Some("Review formatting rules and adjust code accordingly".to_string())
        } else {
            None
        }
    }

    /// Generate documentation suggestion
    fn generate_documentation_suggestion(&self, violation: &StandardViolation) -> Option<String> {
        let message = violation.message.to_lowercase();

        if message.contains("missing") && message.contains("documentation") {
            if message.contains("function") || message.contains("method") {
                Some("Add a documentation comment above the function/method".to_string())
            } else if message.contains("class") {
                Some("Add a documentation comment above the class definition".to_string())
            } else if message.contains("module") || message.contains("file") {
                Some("Add a module-level documentation comment at the top of the file".to_string())
            } else {
                Some("Add appropriate documentation for this element".to_string())
            }
        } else if message.contains("documentation") || message.contains("comment") {
            Some("Review and improve documentation comments".to_string())
        } else {
            None
        }
    }

    /// Generate language-specific suggestion
    fn generate_language_suggestion(&self, violation: &StandardViolation, language: &str) -> Option<String> {
        let templates = self.language_templates.get(language)?;
        
        // Try to match violation message with templates
        let message = violation.message.to_lowercase();
        
        for template in templates {
            let template_lower = template.to_lowercase();
            if message.contains(&template_lower) || template_lower.contains(&message) {
                return Some(template.clone());
            }
        }

        // Return first matching template based on violation type
        if message.contains("naming") || message.contains("name") {
            templates.iter().find(|t| t.to_lowercase().contains("case")).cloned()
        } else if message.contains("documentation") || message.contains("comment") || message.contains("doc") {
            templates.iter().find(|t| t.to_lowercase().contains("doc") || t.to_lowercase().contains("comment")).cloned()
        } else if message.contains("indentation") || message.contains("indent") || message.contains("space") {
            templates.iter().find(|t| t.to_lowercase().contains("indent") || t.to_lowercase().contains("space")).cloned()
        } else {
            // Return first template as fallback
            templates.first().cloned()
        }
    }
}

impl Default for DefaultRemediationEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl RemediationEngine for DefaultRemediationEngine {
    fn generate_suggestion(&self, violation: &StandardViolation) -> Option<String> {
        // Try standard-specific suggestions first
        if let Some(suggestion) = self.suggest_naming_fix(violation) {
            return Some(suggestion);
        }

        if let Some(suggestion) = self.suggest_formatting_fix(violation) {
            return Some(suggestion);
        }

        if let Some(suggestion) = self.suggest_documentation_fix(violation) {
            return Some(suggestion);
        }

        // Try language-specific suggestions
        let language = self.extract_language(violation);
        self.suggest_language_specific_fix(violation, &language)
    }

    fn suggest_naming_fix(&self, violation: &StandardViolation) -> Option<String> {
        if violation.standard_id.to_lowercase().contains("naming") {
            self.generate_naming_suggestion(violation)
        } else {
            None
        }
    }

    fn suggest_formatting_fix(&self, violation: &StandardViolation) -> Option<String> {
        if violation.standard_id.to_lowercase().contains("formatting") 
            || violation.standard_id.to_lowercase().contains("format") {
            self.generate_formatting_suggestion(violation)
        } else {
            None
        }
    }

    fn suggest_documentation_fix(&self, violation: &StandardViolation) -> Option<String> {
        if violation.standard_id.to_lowercase().contains("documentation") 
            || violation.standard_id.to_lowercase().contains("doc") {
            self.generate_documentation_suggestion(violation)
        } else {
            None
        }
    }

    fn suggest_language_specific_fix(&self, violation: &StandardViolation, language: &str) -> Option<String> {
        self.generate_language_suggestion(violation, language)
    }

    fn generate_all_suggestions(&self, violations: &[StandardViolation]) -> Vec<String> {
        let mut suggestions = Vec::new();
        let mut seen = std::collections::HashSet::new();

        for violation in violations {
            if let Some(suggestion) = self.generate_suggestion(violation) {
                if !seen.contains(&suggestion) {
                    suggestions.push(suggestion.clone());
                    seen.insert(suggestion);
                }
            }
        }

        suggestions
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::enforcement_types::{CodeLocation, ViolationSeverity};

    fn create_test_violation(
        standard_id: &str,
        message: &str,
        file: &str,
    ) -> StandardViolation {
        let location = CodeLocation::new(
            file.to_string(),
            1,
            1,
            "test code".to_string(),
        );
        StandardViolation::new(
            standard_id.to_string(),
            "Test Standard".to_string(),
            "test-rule".to_string(),
            ViolationSeverity::Warning,
            location,
            message.to_string(),
            "test snippet".to_string(),
        )
    }

    #[test]
    fn test_engine_creation() {
        let engine = DefaultRemediationEngine::new();
        assert!(!engine.language_templates.is_empty());
    }

    #[test]
    fn test_suggest_naming_camelcase() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation(
            "naming-conventions",
            "Variable names must use camelCase",
            "test.ts",
        );

        let suggestion = engine.suggest_naming_fix(&violation);
        assert!(suggestion.is_some());
        assert!(suggestion.unwrap().contains("camelCase"));
    }

    #[test]
    fn test_suggest_naming_pascalcase() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation(
            "naming-conventions",
            "Class names must use PascalCase",
            "test.ts",
        );

        let suggestion = engine.suggest_naming_fix(&violation);
        assert!(suggestion.is_some());
        assert!(suggestion.unwrap().contains("PascalCase"));
    }

    #[test]
    fn test_suggest_naming_snake_case() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation(
            "naming-conventions",
            "Function names must use snake_case",
            "test.py",
        );

        let suggestion = engine.suggest_naming_fix(&violation);
        assert!(suggestion.is_some());
        assert!(suggestion.unwrap().contains("snake_case"));
    }

    #[test]
    fn test_suggest_formatting_line_length() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation(
            "formatting",
            "Line exceeds maximum length of 120 characters",
            "test.ts",
        );

        let suggestion = engine.suggest_formatting_fix(&violation);
        assert!(suggestion.is_some());
        assert!(suggestion.unwrap().contains("line"));
    }

    #[test]
    fn test_suggest_formatting_indentation() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation(
            "formatting",
            "Indentation must be 2 spaces",
            "test.ts",
        );

        let suggestion = engine.suggest_formatting_fix(&violation);
        assert!(suggestion.is_some());
        assert!(suggestion.unwrap().contains("indentation"));
    }

    #[test]
    fn test_suggest_formatting_trailing_whitespace() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation(
            "formatting",
            "Trailing whitespace detected",
            "test.ts",
        );

        let suggestion = engine.suggest_formatting_fix(&violation);
        assert!(suggestion.is_some());
        assert!(suggestion.unwrap().contains("trailing"));
    }

    #[test]
    fn test_suggest_documentation_missing_function() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation(
            "documentation",
            "Missing documentation for function",
            "test.ts",
        );

        let suggestion = engine.suggest_documentation_fix(&violation);
        assert!(suggestion.is_some());
        assert!(suggestion.unwrap().contains("function"));
    }

    #[test]
    fn test_suggest_documentation_missing_class() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation(
            "documentation",
            "Missing documentation for class",
            "test.ts",
        );

        let suggestion = engine.suggest_documentation_fix(&violation);
        assert!(suggestion.is_some());
        assert!(suggestion.unwrap().contains("class"));
    }

    #[test]
    fn test_extract_language_typescript() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation("test", "test", "test.ts");
        let language = engine.extract_language(&violation);
        assert_eq!(language, "typescript");
    }

    #[test]
    fn test_extract_language_rust() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation("test", "test", "test.rs");
        let language = engine.extract_language(&violation);
        assert_eq!(language, "rust");
    }

    #[test]
    fn test_extract_language_python() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation("test", "test", "test.py");
        let language = engine.extract_language(&violation);
        assert_eq!(language, "python");
    }

    #[test]
    fn test_extract_language_go() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation("test", "test", "test.go");
        let language = engine.extract_language(&violation);
        assert_eq!(language, "go");
    }

    #[test]
    fn test_extract_language_java() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation("test", "test", "test.java");
        let language = engine.extract_language(&violation);
        assert_eq!(language, "java");
    }

    #[test]
    fn test_generate_suggestion_naming() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation(
            "naming-conventions",
            "Variable names must use camelCase",
            "test.ts",
        );

        let suggestion = engine.generate_suggestion(&violation);
        assert!(suggestion.is_some());
        assert!(suggestion.unwrap().contains("camelCase"));
    }

    #[test]
    fn test_generate_suggestion_formatting() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation(
            "formatting",
            "Line exceeds maximum length",
            "test.ts",
        );

        let suggestion = engine.generate_suggestion(&violation);
        assert!(suggestion.is_some());
    }

    #[test]
    fn test_generate_suggestion_documentation() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation(
            "documentation",
            "Missing documentation for function",
            "test.ts",
        );

        let suggestion = engine.generate_suggestion(&violation);
        assert!(suggestion.is_some());
    }

    #[test]
    fn test_generate_all_suggestions() {
        let engine = DefaultRemediationEngine::new();
        let violations = vec![
            create_test_violation(
                "naming-conventions",
                "Variable names must use camelCase",
                "test.ts",
            ),
            create_test_violation(
                "formatting",
                "Line exceeds maximum length",
                "test.ts",
            ),
            create_test_violation(
                "documentation",
                "Missing documentation for function",
                "test.ts",
            ),
        ];

        let suggestions = engine.generate_all_suggestions(&violations);
        assert_eq!(suggestions.len(), 3);
    }

    #[test]
    fn test_generate_all_suggestions_deduplication() {
        let engine = DefaultRemediationEngine::new();
        let violations = vec![
            create_test_violation(
                "naming-conventions",
                "Variable names must use camelCase",
                "test.ts",
            ),
            create_test_violation(
                "naming-conventions",
                "Variable names must use camelCase",
                "test.ts",
            ),
        ];

        let suggestions = engine.generate_all_suggestions(&violations);
        assert_eq!(suggestions.len(), 1);
    }

    #[test]
    fn test_language_specific_suggestion_typescript() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation(
            "naming-conventions",
            "Variable names must use camelCase",
            "test.ts",
        );

        let suggestion = engine.suggest_language_specific_fix(&violation, "typescript");
        assert!(suggestion.is_some());
    }

    #[test]
    fn test_language_specific_suggestion_rust() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation(
            "naming-conventions",
            "Function names must use snake_case",
            "test.rs",
        );

        let suggestion = engine.suggest_language_specific_fix(&violation, "rust");
        assert!(suggestion.is_some());
    }

    #[test]
    fn test_language_specific_suggestion_python() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation(
            "naming-conventions",
            "Function names must use snake_case",
            "test.py",
        );

        let suggestion = engine.suggest_language_specific_fix(&violation, "python");
        assert!(suggestion.is_some());
    }

    #[test]
    fn test_suggest_naming_fix_not_naming_standard() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation(
            "formatting",
            "Variable names must use camelCase",
            "test.ts",
        );

        let suggestion = engine.suggest_naming_fix(&violation);
        assert!(suggestion.is_none());
    }

    #[test]
    fn test_suggest_formatting_fix_not_formatting_standard() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation(
            "naming-conventions",
            "Line exceeds maximum length",
            "test.ts",
        );

        let suggestion = engine.suggest_formatting_fix(&violation);
        assert!(suggestion.is_none());
    }

    #[test]
    fn test_suggest_documentation_fix_not_documentation_standard() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation(
            "formatting",
            "Missing documentation for function",
            "test.ts",
        );

        let suggestion = engine.suggest_documentation_fix(&violation);
        assert!(suggestion.is_none());
    }
}
