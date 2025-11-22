#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_valid_pattern() {
        assert!(PatternValidator::validate_pattern("^[A-Z][a-zA-Z0-9]*$").is_ok());
        assert!(PatternValidator::validate_pattern("^[a-z][a-zA-Z0-9]*$").is_ok());
        assert!(PatternValidator::validate_pattern("^[A-Z_]+$").is_ok());
    }

    #[test]
    fn test_validate_invalid_pattern_unclosed_group() {
        let result = PatternValidator::validate_pattern("^[A-Z");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("unclosed"));
    }

    #[test]
    fn test_validate_invalid_pattern_bad_escape() {
        let result = PatternValidator::validate_pattern("^[A-Z]\\q$");
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_pattern_detailed() {
        let result = PatternValidator::validate_pattern_detailed("^[A-Z][a-zA-Z0-9]*$");
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_pattern_detailed_error() {
        let result = PatternValidator::validate_pattern_detailed("[invalid(");
        assert!(result.is_err());
        let error = result.unwrap_err();
        assert!(!error.guidance.is_empty());
    }

    #[test]
    fn test_test_pattern_matches() {
        let result = PatternValidator::test_pattern("^[A-Z][a-zA-Z0-9]*$", &["MyClass", "myClass", "MY_CLASS"]);
        assert!(result.is_ok());
        let matches = result.unwrap();
        assert_eq!(matches, vec![true, false, false]);
    }

    #[test]
    fn test_test_pattern_invalid() {
        let result = PatternValidator::test_pattern("[invalid(", &["test"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_get_common_patterns() {
        let patterns = PatternValidator::get_common_patterns();
        assert!(!patterns.is_empty());
        assert!(patterns.iter().any(|(name, _, _)| name == &"PascalCase"));
        assert!(patterns.iter().any(|(name, _, _)| name == &"camelCase"));
        assert!(patterns.iter().any(|(name, _, _)| name == &"snake_case"));
    }

    #[test]
    fn test_guidance_for_unclosed_group() {
        let guidance = PatternValidator::get_guidance_for_error("unclosed group");
        assert!(guidance.contains("parentheses"));
    }

    #[test]
    fn test_guidance_for_unclosed_bracket() {
        let guidance = PatternValidator::get_guidance_for_error("unclosed character class");
        assert!(guidance.contains("brackets"));
    }

    #[test]
    fn test_guidance_for_invalid_escape() {
        let guidance = PatternValidator::get_guidance_for_error("invalid escape");
        assert!(guidance.contains("\\d"));
    }

    #[test]
    fn test_guidance_for_invalid_repetition() {
        let guidance = PatternValidator::get_guidance_for_error("invalid repetition");
        assert!(guidance.contains("*"));
    }

    #[test]
    fn test_empty_pattern() {
        let result = PatternValidator::validate_pattern("");
        assert!(result.is_err());
    }

    #[test]
    fn test_empty_pattern_detailed() {
        let result = PatternValidator::validate_pattern_detailed("");
        assert!(result.is_err());
        let error = result.unwrap_err();
        assert_eq!(error.error, "Pattern cannot be empty");
    }

    #[test]
    fn test_complex_valid_patterns() {
        let patterns = vec![
            "^[A-Z][a-zA-Z0-9]*$",
            "^[a-z][a-zA-Z0-9]*$",
            "^[A-Z_][A-Z0-9_]*$",
            "^[a-z_][a-z0-9_]*$",
            "^[a-z][a-z0-9-]*$",
            "^\\d{3}-\\d{4}$",
            "^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\\.[a-zA-Z]{2,}$",
        ];

        for pattern in patterns {
            assert!(
                PatternValidator::validate_pattern(pattern).is_ok(),
                "Pattern should be valid: {}",
                pattern
            );
        }
    }
}

