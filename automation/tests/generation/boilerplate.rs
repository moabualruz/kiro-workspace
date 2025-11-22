#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_boilerplate_file_creation() {
        let file = BoilerplateFile::new("src/main.rs", "fn main() {}");
        assert_eq!(file.path, "src/main.rs");
        assert_eq!(file.content, "fn main() {}");
        assert!(!file.is_template);
    }

    #[test]
    fn test_boilerplate_file_as_template() {
        let file = BoilerplateFile::new("src/main.rs", "fn main() {}")
            .as_template()
            .with_required_placeholder("project_name");

        assert!(file.is_template);
        assert!(file
            .required_placeholders
            .contains(&"project_name".to_string()));
    }

    #[test]
    fn test_boilerplate_creation() {
        let boilerplate = Boilerplate::new("test", "1.0.0", "rust-app")
            .with_file(BoilerplateFile::new("Cargo.toml", "[package]"))
            .with_tag("rust");

        assert_eq!(boilerplate.name, "test");
        assert_eq!(boilerplate.version, "1.0.0");
        assert_eq!(boilerplate.files.len(), 1);
        assert!(boilerplate.tags.contains(&"rust".to_string()));
    }

    #[test]
    fn test_boilerplate_validation() {
        let boilerplate = Boilerplate::new("test", "1.0.0", "rust-app")
            .with_file(BoilerplateFile::new("Cargo.toml", "[package]"));

        assert!(boilerplate.validate().is_ok());
    }

    #[test]
    fn test_boilerplate_validation_invalid_version() {
        let boilerplate = Boilerplate::new("test", "1.0", "rust-app");
        assert!(boilerplate.validate().is_err());
    }

    #[test]
    fn test_extract_placeholders() {
        let content = "Hello {{name}}, your email is {{email}}";
        let placeholders = extract_placeholders(content);
        assert_eq!(placeholders.len(), 2);
        assert!(placeholders.contains(&"name".to_string()));
        assert!(placeholders.contains(&"email".to_string()));
    }

    #[test]
    fn test_boilerplate_compatibility() {
        let compat = BoilerplateCompatibility {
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
    fn test_version_comparison() {
        assert_eq!(compare_versions("2.0.0", "1.0.0"), 1);
        assert_eq!(compare_versions("1.0.0", "2.0.0"), -1);
        assert_eq!(compare_versions("1.0.0", "1.0.0"), 0);
    }
}

