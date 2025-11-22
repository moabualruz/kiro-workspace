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

