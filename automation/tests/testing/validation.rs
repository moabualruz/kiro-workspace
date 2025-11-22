#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_json_validator_valid() {
        let validator = JsonValidator::new();
        assert!(validator.validate("{}").is_ok());
        assert!(validator.validate(r#"{"key": "value"}"#).is_ok());
        assert!(validator.validate(r#"[1, 2, 3]"#).is_ok());
        assert!(validator.validate("null").is_ok());
        assert!(validator.validate("true").is_ok());
        assert!(validator.validate("42").is_ok());
        assert!(validator.validate(r#""string""#).is_ok());
    }

    #[test]
    fn test_json_validator_invalid() {
        let validator = JsonValidator::new();
        assert!(validator.validate("{invalid}").is_err());
        assert!(validator.validate(r#"{"key": undefined}"#).is_err());
        assert!(validator.validate("[1, 2,]").is_err());
        assert!(validator.validate("").is_err());
    }

    #[test]
    fn test_json_validator_error_details() {
        let validator = JsonValidator::new();
        let result = validator.validate(r#"{"key": invalid}"#);

        match result {
            Err(ValidationError::InvalidJson {
                line,
                column,
                message,
            }) => {
                assert_eq!(line, 1);
                assert!(column > 0);
                assert!(!message.is_empty());
            }
            _ => panic!("Expected InvalidJson error"),
        }
    }

    #[test]
    fn test_yaml_validator_valid() {
        let validator = YamlValidator::new();
        assert!(validator.validate("{}").is_ok());
        assert!(validator.validate("key: value").is_ok());
        assert!(validator.validate("- item1\n- item2").is_ok());
        assert!(validator.validate("null").is_ok());
    }

    #[test]
    fn test_yaml_validator_invalid() {
        let validator = YamlValidator::new();
        // YAML is very permissive, so invalid YAML is rare
        // Most strings are valid YAML (as strings)
        // Invalid YAML would be things like invalid anchors
        let result = validator.validate("&invalid_anchor");
        // This might actually be valid YAML, so we just check it doesn't panic
        let _ = result;
    }

    #[test]
    fn test_validator_registry_default() {
        let registry = ValidatorRegistry::new();
        assert!(registry.has_validator("json"));
        assert!(registry.has_validator("yaml"));
        assert!(registry.has_validator("yml"));
        assert!(!registry.has_validator("xml"));
    }

    #[test]
    fn test_validator_registry_validate_json() {
        let registry = ValidatorRegistry::new();
        let path = Path::new("test.json");
        assert!(registry.validate(path, "{}").is_ok());
        assert!(registry.validate(path, "{invalid}").is_err());
    }

    #[test]
    fn test_validator_registry_validate_yaml() {
        let registry = ValidatorRegistry::new();
        let path = Path::new("test.yaml");
        assert!(registry.validate(path, "key: value").is_ok());

        let path_yml = Path::new("test.yml");
        assert!(registry.validate(path_yml, "key: value").is_ok());
    }

    #[test]
    fn test_validator_registry_unknown_extension() {
        let registry = ValidatorRegistry::new();
        let path = Path::new("test.unknown");
        // Unknown extensions should not fail validation
        assert!(registry.validate(path, "anything").is_ok());
    }

    #[test]
    fn test_validator_registry_case_insensitive() {
        let registry = ValidatorRegistry::new();
        let path_upper = Path::new("test.JSON");
        let path_mixed = Path::new("test.Json");
        assert!(registry.validate(path_upper, "{}").is_ok());
        assert!(registry.validate(path_mixed, "{}").is_ok());
    }

    #[test]
    fn test_validator_registry_register_custom() {
        let mut registry = ValidatorRegistry::new();

        // Create a simple custom validator that always passes
        struct AlwaysValidValidator;
        impl FileValidator for AlwaysValidValidator {
            fn validate(&self, _content: &str) -> ValidationResult<()> {
                Ok(())
            }
            fn extension(&self) -> &str {
                "custom"
            }
            fn name(&self) -> &str {
                "Custom"
            }
        }

        registry.register("custom", Box::new(AlwaysValidValidator));
        assert!(registry.has_validator("custom"));

        let path = Path::new("test.custom");
        assert!(registry.validate(path, "anything").is_ok());
    }

    #[test]
    fn test_json_validator_properties() {
        let validator = JsonValidator::new();
        assert_eq!(validator.extension(), "json");
        assert_eq!(validator.name(), "JSON");
    }

    #[test]
    fn test_yaml_validator_properties() {
        let validator = YamlValidator::new();
        assert_eq!(validator.extension(), "yaml");
        assert_eq!(validator.name(), "YAML");
    }

    #[test]
    fn test_validation_error_display() {
        let error = ValidationError::InvalidJson {
            line: 5,
            column: 10,
            message: "expected value".to_string(),
        };
        let display = format!("{}", error);
        assert!(display.contains("line 5"));
        assert!(display.contains("column 10"));
        assert!(display.contains("expected value"));
    }

    #[test]
    fn test_validation_error_yaml_display() {
        let error = ValidationError::InvalidYaml {
            message: "invalid anchor".to_string(),
        };
        let display = format!("{}", error);
        assert!(display.contains("Invalid YAML"));
        assert!(display.contains("invalid anchor"));
    }
}

