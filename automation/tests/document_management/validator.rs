#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_format() {
        let validator = DocumentValidator::new();

        assert!(validator.validate_format("application/pdf").is_ok());
        assert!(validator.validate_format("text/markdown").is_ok());
        assert!(validator.validate_format("application/json").is_ok());

        assert!(validator.validate_format("application/exe").is_err());
        assert!(validator.validate_format("").is_err());
    }

    #[test]
    fn test_validate_size() {
        let validator = DocumentValidator::new();

        assert!(validator.validate_size(1024).is_ok());
        assert!(validator.validate_size(0).is_err());
        assert!(validator.validate_size(101 * 1024 * 1024).is_err());
    }

    #[test]
    fn test_validate_content() {
        let validator = DocumentValidator::new();

        assert!(validator.validate_content(b"test content").is_ok());
        assert!(validator.validate_content(b"").is_err());
    }

    #[test]
    fn test_validate_name() {
        let validator = DocumentValidator::new();

        assert!(validator.validate_name("requirements.md").is_ok());
        assert!(validator.validate_name("").is_err());
        assert!(validator.validate_name("file/with/slashes").is_err());
        assert!(validator.validate_name(&"a".repeat(256)).is_err());
    }

    #[test]
    fn test_infer_mime_type() {
        let validator = DocumentValidator::new();

        assert_eq!(
            validator.infer_mime_type("requirements.pdf"),
            Some("application/pdf".to_string())
        );
        assert_eq!(
            validator.infer_mime_type("design.md"),
            Some("text/markdown".to_string())
        );
        assert_eq!(
            validator.infer_mime_type("config.json"),
            Some("application/json".to_string())
        );
        assert_eq!(validator.infer_mime_type("unknown.xyz"), None);
    }

    #[test]
    fn test_custom_validator() {
        let validator = DocumentValidator::new()
            .with_max_size(1024)
            .add_mime_type("application/custom");

        assert!(validator.validate_size(512).is_ok());
        assert!(validator.validate_size(2048).is_err());
        assert!(validator.validate_format("application/custom").is_ok());
    }
}

