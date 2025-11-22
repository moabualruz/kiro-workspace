#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_placeholders() {
        let content = "Hello {{name}}, your email is {{email}}";
        let placeholders = extract_placeholders(content);
        assert_eq!(placeholders.len(), 2);
        assert!(placeholders.contains(&"name".to_string()));
        assert!(placeholders.contains(&"email".to_string()));
    }

    #[test]
    fn test_extract_placeholders_with_spaces() {
        let content = "Hello {{ name }}, your email is {{ email }}";
        let placeholders = extract_placeholders(content);
        assert_eq!(placeholders.len(), 2);
        assert!(placeholders.contains(&"name".to_string()));
        assert!(placeholders.contains(&"email".to_string()));
    }

    #[test]
    fn test_extract_placeholders_no_duplicates() {
        let content = "{{name}} and {{name}} again";
        let placeholders = extract_placeholders(content);
        assert_eq!(placeholders.len(), 1);
        assert_eq!(placeholders[0], "name");
    }

    #[test]
    fn test_valid_semver() {
        assert!(is_valid_semver("1.0.0"));
        assert!(is_valid_semver("2.3.4"));
        assert!(!is_valid_semver("1.0"));
        assert!(!is_valid_semver("1.0.0.0"));
        assert!(!is_valid_semver("a.b.c"));
    }

    #[test]
    fn test_version_comparison() {
        assert_eq!(compare_versions("2.0.0", "1.0.0"), 1);
        assert_eq!(compare_versions("1.0.0", "2.0.0"), -1);
        assert_eq!(compare_versions("1.0.0", "1.0.0"), 0);
        assert_eq!(compare_versions("1.2.0", "1.1.0"), 1);
        assert_eq!(compare_versions("1.0.2", "1.0.1"), 1);
    }

    #[test]
    fn test_template_creation() {
        let template = Template::new("test", "1.0.0", "Hello {{name}}", "greeting");
        assert_eq!(template.name, "test");
        assert_eq!(template.version, "1.0.0");
        assert_eq!(template.template_type, "greeting");
    }

    #[test]
    fn test_template_validation() {
        let mut template = Template::new("test", "1.0.0", "Hello {{name}}", "greeting");
        template.required_placeholders.push("name".to_string());
        assert!(template.validate().is_ok());
    }

    #[test]
    fn test_template_validation_missing_placeholder() {
        let mut template = Template::new("test", "1.0.0", "Hello {{name}}", "greeting");
        template.required_placeholders.push("missing".to_string());
        assert!(template.validate().is_err());
    }

    #[test]
    fn test_template_context() {
        let context = TemplateContext::new()
            .with_variable("name", "John")
            .with_variable("email", "john@example.com");

        assert_eq!(context.get("name"), Some("John"));
        assert_eq!(context.get("email"), Some("john@example.com"));
        assert_eq!(context.get("missing"), None);
    }

    #[test]
    fn test_compatibility_check() {
        let compat = TemplateCompatibility {
            framework: Some("nestjs".to_string()),
            language: Some("typescript".to_string()),
            min_version: Some("9.0.0".to_string()),
            max_version: None,
            constraints: Vec::new(),
        };

        assert!(compat.is_compatible("nestjs", "9.0.0"));
        assert!(compat.is_compatible("nestjs", "10.0.0"));
        assert!(!compat.is_compatible("nestjs", "8.0.0"));
        assert!(!compat.is_compatible("express", "9.0.0"));
    }

    #[test]
    fn test_validate_conditional_if() {
        let template = Template::new(
            "test",
            "1.0.0",
            "{{#if feature}}Content{{/if}}",
            "test",
        );
        assert!(template.validate().is_ok());
    }

    #[test]
    fn test_validate_conditional_unless() {
        let template = Template::new(
            "test",
            "1.0.0",
            "{{#unless feature}}Content{{/unless}}",
            "test",
        );
        assert!(template.validate().is_ok());
    }

    #[test]
    fn test_validate_conditional_unclosed() {
        let template = Template::new(
            "test",
            "1.0.0",
            "{{#if feature}}Content",
            "test",
        );
        assert!(template.validate().is_err());
    }

    #[test]
    fn test_validate_conditional_unmatched_close() {
        let template = Template::new(
            "test",
            "1.0.0",
            "{{#if feature}}Content{{/unless}}",
            "test",
        );
        assert!(template.validate().is_err());
    }

    #[test]
    fn test_validate_conditional_nested() {
        let template = Template::new(
            "test",
            "1.0.0",
            "{{#if outer}}{{#if inner}}Content{{/if}}{{/if}}",
            "test",
        );
        assert!(template.validate().is_ok());
    }

    #[test]
    fn test_validate_conditional_multiple() {
        let template = Template::new(
            "test",
            "1.0.0",
            "{{#if a}}A{{/if}}{{#if b}}B{{/if}}",
            "test",
        );
        assert!(template.validate().is_ok());
    }
}

