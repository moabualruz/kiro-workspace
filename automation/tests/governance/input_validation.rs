#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_email_valid() {
        let validator = InputValidator::new();
        let result = validator.validate_email("user@example.com");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "user@example.com");
    }

    #[test]
    fn test_validate_email_invalid() {
        let validator = InputValidator::new();
        let result = validator.validate_email("invalid-email");
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_email_empty() {
        let validator = InputValidator::new();
        let result = validator.validate_email("");
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_url_valid() {
        let validator = InputValidator::new();
        let result = validator.validate_url("https://example.com");
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_url_invalid() {
        let validator = InputValidator::new();
        let result = validator.validate_url("not a url");
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_project_name_valid() {
        let validator = InputValidator::new();
        let result = validator.validate_project_name("my-project_123");
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_project_name_invalid_chars() {
        let validator = InputValidator::new();
        let result = validator.validate_project_name("my project!");
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_filepath_valid() {
        let validator = InputValidator::new();
        let result = validator.validate_filepath("/projects/my-project/src/main.rs");
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_filepath_traversal() {
        let validator = InputValidator::new();
        let result = validator.validate_filepath("/projects/../etc/passwd");
        assert!(result.is_err());
    }

    #[test]
    fn test_sanitize_html() {
        let validator = InputValidator::new();
        let html = "<p>Hello</p><script>alert('xss')</script>";
        let sanitized = validator.sanitize_html(html);
        assert!(!sanitized.contains("<script>"));
    }

    #[test]
    fn test_sanitize_sql() {
        let validator = InputValidator::new();
        let sql = "'; DROP TABLE users; --";
        let sanitized = validator.sanitize_sql(sql);
        assert_eq!(sanitized, "''; DROP TABLE users; --");
    }

    #[test]
    fn test_validate_number_range_valid() {
        let validator = InputValidator::new();
        let result = validator.validate_number_range(50, "port", 1, 65535);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 50);
    }

    #[test]
    fn test_validate_number_range_invalid() {
        let validator = InputValidator::new();
        let result = validator.validate_number_range(70000, "port", 1, 65535);
        assert!(result.is_err());
    }
}

