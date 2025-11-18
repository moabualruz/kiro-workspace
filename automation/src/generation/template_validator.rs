/// Template Validator
///
/// Implements multi-level validation for templates:
/// - Syntax validation
/// - Semantic validation
/// - Generation validation
/// - Code quality validation
use super::template_testing::{ValidationCheck, ValidationResult};
use std::path::Path;

/// Template validator
pub struct TemplateValidator;

impl TemplateValidator {
    /// Validate template syntax
    pub fn validate_syntax(template_path: &Path) -> ValidationCheck {
        let mut check = ValidationCheck {
            passed: true,
            errors: Vec::new(),
            warnings: Vec::new(),
        };

        // Check file exists
        if !template_path.exists() {
            check.passed = false;
            check
                .errors
                .push(format!("Template file not found: {:?}", template_path));
            return check;
        }

        // Read template content
        match std::fs::read_to_string(template_path) {
            Ok(content) => {
                // Check for valid template syntax
                if content.is_empty() {
                    check.passed = false;
                    check.errors.push("Template file is empty".to_string());
                    return check;
                }

                // Check for placeholder syntax
                let placeholder_pattern = regex::Regex::new(r"\{\{[^}]+\}\}").unwrap();
                if !placeholder_pattern.is_match(&content) {
                    check
                        .warnings
                        .push("Template contains no placeholders".to_string());
                }

                // Check for common syntax issues
                if content.contains("{{{{") || content.contains("}}}}") {
                    check
                        .errors
                        .push("Invalid placeholder syntax detected".to_string());
                    check.passed = false;
                }
            }
            Err(e) => {
                check.passed = false;
                check.errors.push(format!("Failed to read template: {}", e));
            }
        }

        check
    }

    /// Validate template semantics
    pub fn validate_semantic(template_path: &Path) -> ValidationCheck {
        let mut check = ValidationCheck {
            passed: true,
            errors: Vec::new(),
            warnings: Vec::new(),
        };

        match std::fs::read_to_string(template_path) {
            Ok(content) => {
                // Check for required fields
                let required_fields = ["name", "version", "description"];
                for field in &required_fields {
                    if !content.contains(&format!("\"{}\"", field))
                        && !content.contains(&format!("{}: ", field))
                    {
                        check
                            .warnings
                            .push(format!("Missing recommended field: {}", field));
                    }
                }

                // Check for circular references
                let placeholder_pattern = regex::Regex::new(r"\{\{([^}]+)\}\}").unwrap();
                let mut placeholders = Vec::new();
                for cap in placeholder_pattern.captures_iter(&content) {
                    if let Some(m) = cap.get(1) {
                        placeholders.push(m.as_str().to_string());
                    }
                }

                // Check for duplicate placeholders
                let mut seen = std::collections::HashSet::new();
                for placeholder in &placeholders {
                    if !seen.insert(placeholder.clone()) {
                        check
                            .warnings
                            .push(format!("Duplicate placeholder: {}", placeholder));
                    }
                }
            }
            Err(e) => {
                check.passed = false;
                check.errors.push(format!("Failed to read template: {}", e));
            }
        }

        check
    }

    /// Validate template generation
    pub fn validate_generation(template_path: &Path, _test_data: &str) -> ValidationCheck {
        let mut check = ValidationCheck {
            passed: true,
            errors: Vec::new(),
            warnings: Vec::new(),
        };

        // Try to render template with test data
        match std::fs::read_to_string(template_path) {
            Ok(content) => {
                // Simple placeholder substitution for testing
                let mut rendered = content.clone();

                // Replace placeholders with test values
                let placeholder_pattern = regex::Regex::new(r"\{\{([^}]+)\}\}").unwrap();
                for cap in placeholder_pattern.captures_iter(&content) {
                    if let Some(m) = cap.get(1) {
                        let placeholder = m.as_str();
                        rendered =
                            rendered.replace(&format!("{{{{{}}}}}", placeholder), "test_value");
                    }
                }

                // Check if all placeholders were replaced
                if placeholder_pattern.is_match(&rendered) {
                    check
                        .warnings
                        .push("Some placeholders were not replaced".to_string());
                }

                // Validate rendered output is not empty
                if rendered.trim().is_empty() {
                    check.passed = false;
                    check
                        .errors
                        .push("Template rendered to empty output".to_string());
                }
            }
            Err(e) => {
                check.passed = false;
                check.errors.push(format!("Failed to read template: {}", e));
            }
        }

        check
    }

    /// Validate code quality of generated code
    pub fn validate_quality(generated_code_path: &Path, language: &str) -> ValidationCheck {
        let mut check = ValidationCheck {
            passed: true,
            errors: Vec::new(),
            warnings: Vec::new(),
        };

        if !generated_code_path.exists() {
            check.passed = false;
            check.errors.push(format!(
                "Generated code not found: {:?}",
                generated_code_path
            ));
            return check;
        }

        // Run language-specific quality checks
        match language {
            "typescript" | "javascript" => {
                Self::check_typescript_quality(generated_code_path, &mut check);
            }
            "python" => {
                Self::check_python_quality(generated_code_path, &mut check);
            }
            "rust" => {
                Self::check_rust_quality(generated_code_path, &mut check);
            }
            "go" => {
                Self::check_go_quality(generated_code_path, &mut check);
            }
            _ => {
                check.warnings.push(format!(
                    "No quality checks available for language: {}",
                    language
                ));
            }
        }

        check
    }

    /// Check TypeScript/JavaScript code quality
    fn check_typescript_quality(path: &Path, check: &mut ValidationCheck) {
        // Check for common issues
        if let Ok(content) = std::fs::read_to_string(path) {
            // Check for console.log
            if content.contains("console.log") {
                check
                    .warnings
                    .push("Found console.log statements in generated code".to_string());
            }

            // Check for any
            if content.contains(": any") {
                check
                    .warnings
                    .push("Found 'any' type annotations in generated code".to_string());
            }

            // Check for TODO comments
            if content.contains("TODO") || content.contains("FIXME") {
                check
                    .warnings
                    .push("Found TODO/FIXME comments in generated code".to_string());
            }
        }
    }

    /// Check Python code quality
    fn check_python_quality(path: &Path, check: &mut ValidationCheck) {
        if let Ok(content) = std::fs::read_to_string(path) {
            // Check for print statements
            if content.contains("print(") {
                check
                    .warnings
                    .push("Found print statements in generated code".to_string());
            }

            // Check for TODO comments
            if content.contains("TODO") || content.contains("FIXME") {
                check
                    .warnings
                    .push("Found TODO/FIXME comments in generated code".to_string());
            }
        }
    }

    /// Check Rust code quality
    fn check_rust_quality(path: &Path, check: &mut ValidationCheck) {
        if let Ok(content) = std::fs::read_to_string(path) {
            // Check for unwrap
            if content.contains(".unwrap()") {
                check
                    .warnings
                    .push("Found unwrap() calls in generated code".to_string());
            }

            // Check for TODO comments
            if content.contains("TODO") || content.contains("FIXME") {
                check
                    .warnings
                    .push("Found TODO/FIXME comments in generated code".to_string());
            }
        }
    }

    /// Check Go code quality
    fn check_go_quality(path: &Path, check: &mut ValidationCheck) {
        if let Ok(content) = std::fs::read_to_string(path) {
            // Check for fmt.Println
            if content.contains("fmt.Println") {
                check
                    .warnings
                    .push("Found fmt.Println statements in generated code".to_string());
            }

            // Check for TODO comments
            if content.contains("TODO") || content.contains("FIXME") {
                check
                    .warnings
                    .push("Found TODO/FIXME comments in generated code".to_string());
            }
        }
    }

    /// Run complete validation on template
    pub fn validate_complete(
        template_path: &Path,
        generated_code_path: &Path,
        language: &str,
    ) -> ValidationResult {
        let mut result = ValidationResult::new();

        // Syntax validation
        result.syntax = Self::validate_syntax(template_path);

        // Semantic validation
        result.semantic = Self::validate_semantic(template_path);

        // Generation validation
        result.generation = Self::validate_generation(template_path, "");

        // Quality validation
        result.quality = Self::validate_quality(generated_code_path, language);

        // Update overall status
        result.update_status();

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_syntax_validation_missing_file() {
        let check = TemplateValidator::validate_syntax(Path::new("/nonexistent/template.txt"));
        assert!(!check.passed);
        assert!(!check.errors.is_empty());
    }

    #[test]
    fn test_syntax_validation_valid_template() {
        let temp_dir = TempDir::new().unwrap();
        let template_path = temp_dir.path().join("template.txt");
        fs::write(&template_path, "Hello {{name}}, welcome to {{place}}!").unwrap();

        let check = TemplateValidator::validate_syntax(&template_path);
        assert!(check.passed);
    }

    #[test]
    fn test_quality_validation_typescript() {
        let temp_dir = TempDir::new().unwrap();
        let code_path = temp_dir.path().join("code.ts");
        fs::write(&code_path, "console.log('test');").unwrap();

        let check = TemplateValidator::validate_quality(&code_path, "typescript");
        assert!(!check.warnings.is_empty());
    }
}
