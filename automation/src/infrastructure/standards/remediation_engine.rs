use crate::infrastructure::standards::enforcement_types::StandardViolation;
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
    fn suggest_language_specific_fix(
        &self,
        violation: &StandardViolation,
        language: &str,
    ) -> Option<String>;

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
        } else if violation.location.file.ends_with(".js")
            || violation.location.file.ends_with(".jsx")
        {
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
    fn generate_language_suggestion(
        &self,
        violation: &StandardViolation,
        language: &str,
    ) -> Option<String> {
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
            templates
                .iter()
                .find(|t| t.to_lowercase().contains("case"))
                .cloned()
        } else if message.contains("documentation")
            || message.contains("comment")
            || message.contains("doc")
        {
            templates
                .iter()
                .find(|t| t.to_lowercase().contains("doc") || t.to_lowercase().contains("comment"))
                .cloned()
        } else if message.contains("indentation")
            || message.contains("indent")
            || message.contains("space")
        {
            templates
                .iter()
                .find(|t| t.to_lowercase().contains("indent") || t.to_lowercase().contains("space"))
                .cloned()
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
            || violation.standard_id.to_lowercase().contains("format")
        {
            self.generate_formatting_suggestion(violation)
        } else {
            None
        }
    }

    fn suggest_documentation_fix(&self, violation: &StandardViolation) -> Option<String> {
        if violation
            .standard_id
            .to_lowercase()
            .contains("documentation")
            || violation.standard_id.to_lowercase().contains("doc")
        {
            self.generate_documentation_suggestion(violation)
        } else {
            None
        }
    }

    fn suggest_language_specific_fix(
        &self,
        violation: &StandardViolation,
        language: &str,
    ) -> Option<String> {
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
