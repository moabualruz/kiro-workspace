#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_validate_valid_code() {
        let validator = DefaultOutputValidator::new();
        let original = "fn main() { println!(\"Hello\"); }";
        let refined = "fn main() { println!(\"Hello\"); }";
        let requirements = vec![];

        let result = validator.validate(original, refined, &requirements).await.unwrap();
        assert!(result.is_valid);
        assert!(result.breaking_changes.is_empty());
    }

    #[tokio::test]
    async fn test_validate_syntax_error() {
        let validator = DefaultOutputValidator::new();
        let original = "fn main() {}";
        let refined = "fn main() { println!(\"Hello\"; }"; // Missing closing paren
        let requirements = vec![];

        let result = validator.validate(original, refined, &requirements).await.unwrap();
        assert!(!result.is_valid);
        assert!(!result.issues.is_empty());
    }

    #[tokio::test]
    async fn test_validate_requirement_violation() {
        let validator = DefaultOutputValidator::new();
        let original = "fn main() {}";
        let refined = "fn main() { unsafe { } }";
        let requirements = vec!["no_unsafe".to_string()];

        let result = validator.validate(original, refined, &requirements).await.unwrap();
        assert!(!result.is_valid);
        assert!(result.issues.iter().any(|i| i.description.contains("unsafe")));
    }

    #[tokio::test]
    async fn test_validate_breaking_changes() {
        let validator = DefaultOutputValidator::new();
        let original = "fn main() {} fn helper() {}";
        let refined = "fn main() {}";
        let requirements = vec![];

        let result = validator.validate(original, refined, &requirements).await.unwrap();
        assert!(!result.breaking_changes.is_empty());
    }

    #[test]
    fn test_validate_syntax_valid() {
        let validator = DefaultOutputValidator::new();
        let code = "fn main() { println!(\"Hello\"); }";
        assert!(validator.validate_syntax(code).is_ok());
    }

    #[test]
    fn test_validate_syntax_invalid() {
        let validator = DefaultOutputValidator::new();
        let code = "fn main() { println!(\"Hello\"; }"; // Missing closing paren
        assert!(validator.validate_syntax(code).is_err());
    }

    #[test]
    fn test_check_breaking_changes() {
        let validator = DefaultOutputValidator::new();
        let original = "fn main() {} fn helper() {}";
        let refined = "fn main() {}";
        let changes = validator.check_breaking_changes(original, refined).unwrap();
        assert!(!changes.is_empty());
    }

    #[test]
    fn test_detect_language_rust() {
        assert_eq!(DefaultOutputValidator::detect_language("fn main() { let x = 5; }"), "Rust");
    }

    #[test]
    fn test_detect_language_typescript() {
        assert_eq!(DefaultOutputValidator::detect_language("function main() { const x = 5; }"), "TypeScript");
    }

    #[test]
    fn test_detect_language_python() {
        assert_eq!(DefaultOutputValidator::detect_language("def main():\n    x = 5"), "Python");
    }

    #[test]
    fn test_detect_language_go() {
        assert_eq!(DefaultOutputValidator::detect_language("package main\nfunc main() {}"), "Go");
    }

    #[test]
    fn test_calculate_max_nesting() {
        let code = "{ { { } } }";
        assert_eq!(DefaultOutputValidator::calculate_max_nesting(code), 3);
    }

    #[test]
    fn test_check_requirements_no_unsafe() {
        let validator = DefaultOutputValidator::new();
        let refined = "fn main() { unsafe { } }";
        let requirements = vec!["no_unsafe".to_string()];
        let issues = validator.check_requirements(refined, &requirements);
        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i.description.contains("unsafe")));
    }

    #[test]
    fn test_check_requirements_no_unwrap() {
        let validator = DefaultOutputValidator::new();
        let refined = "fn main() { let x = Some(5).unwrap(); }";
        let requirements = vec!["no_unwrap".to_string()];
        let issues = validator.check_requirements(refined, &requirements);
        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i.description.contains("unwrap")));
    }

    #[test]
    fn test_validate_structure_empty_code() {
        let validator = DefaultOutputValidator::new();
        let issues = validator.validate_structure("");
        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i.description.contains("empty")));
    }

    #[test]
    fn test_validate_structure_long_lines() {
        let validator = DefaultOutputValidator::new();
        let code = "fn main() { let very_long_variable_name_that_exceeds_the_line_length_limit_significantly_to_trigger_warning_for_readability = 42; }";
        let issues = validator.validate_structure(code);
        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i.description.contains("very long")));
    }
}

