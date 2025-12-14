#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::configuration::{StandardCategory, StandardRuleDefinition};

    fn create_test_standard(id: &str, name: &str) -> StandardDefinition {
        StandardDefinition {
            id: id.to_string(),
            name: name.to_string(),
            description: format!("Test standard: {}", name),
            category: StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "test".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "rule1".to_string(),
                name: "Test Rule".to_string(),
                description: "A test rule".to_string(),
                pattern: "^[a-z]+$".to_string(),
                severity: crate::standards::configuration::Severity::Warning,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec!["typescript".to_string()],
            documentation_url: None,
        }
    }

    #[test]
    fn test_create_empty_registry() {
        let registry = InMemoryStandardsRegistry::new();
        assert!(registry.is_empty().unwrap());
        assert_eq!(registry.count().unwrap(), 0);
    }

    #[test]
    fn test_load_standards() {
        let mut registry = InMemoryStandardsRegistry::new();
        let standards = vec![
            create_test_standard("naming", "Naming Conventions"),
            create_test_standard("formatting", "Formatting Rules"),
        ];

        registry.load_standards(standards).unwrap();
        assert_eq!(registry.count().unwrap(), 2);
    }

    #[test]
    fn test_get_standard() {
        let mut registry = InMemoryStandardsRegistry::new();
        let standard = create_test_standard("naming", "Naming Conventions");
        registry.load_standards(vec![standard.clone()]).unwrap();

        let retrieved = registry.get_standard("naming").unwrap();
        assert_eq!(retrieved.id, "naming");
        assert_eq!(retrieved.name, "Naming Conventions");
    }

    #[test]
    fn test_get_standard_not_found() {
        let registry = InMemoryStandardsRegistry::new();
        let result = registry.get_standard("nonexistent");
        assert!(result.is_err());
    }

    #[test]
    fn test_get_all_standards() {
        let mut registry = InMemoryStandardsRegistry::new();
        let standards = vec![
            create_test_standard("naming", "Naming Conventions"),
            create_test_standard("formatting", "Formatting Rules"),
        ];

        registry.load_standards(standards).unwrap();
        let all = registry.get_all_standards().unwrap();
        assert_eq!(all.len(), 2);
    }

    #[test]
    fn test_enable_disable_standard() {
        let mut registry = InMemoryStandardsRegistry::new();
        let standard = create_test_standard("naming", "Naming Conventions");
        registry.load_standards(vec![standard]).unwrap();

        // New standards are enabled by default
        assert!(registry.is_enabled("naming").unwrap());

        // Disable the standard
        registry.disable_standard("naming").unwrap();
        assert!(!registry.is_enabled("naming").unwrap());

        // Re-enable the standard
        registry.enable_standard("naming").unwrap();
        assert!(registry.is_enabled("naming").unwrap());
    }

    #[test]
    fn test_enable_nonexistent_standard() {
        let mut registry = InMemoryStandardsRegistry::new();
        let result = registry.enable_standard("nonexistent");
        assert!(result.is_err());
    }

    #[test]
    fn test_disable_nonexistent_standard() {
        let mut registry = InMemoryStandardsRegistry::new();
        let result = registry.disable_standard("nonexistent");
        assert!(result.is_err());
    }

    #[test]
    fn test_get_enabled_standards() {
        let mut registry = InMemoryStandardsRegistry::new();
        let standards = vec![
            create_test_standard("naming", "Naming Conventions"),
            create_test_standard("formatting", "Formatting Rules"),
        ];

        registry.load_standards(standards).unwrap();

        // Both should be enabled by default
        let enabled = registry.get_enabled_standards().unwrap();
        assert_eq!(enabled.len(), 2);

        // Disable one
        registry.disable_standard("naming").unwrap();
        let enabled = registry.get_enabled_standards().unwrap();
        assert_eq!(enabled.len(), 1);
        assert_eq!(enabled[0].id, "formatting");
    }

    #[test]
    fn test_get_standards_for_language() {
        let mut registry = InMemoryStandardsRegistry::new();
        let mut ts_standard = create_test_standard("naming", "Naming Conventions");
        ts_standard.tags = vec!["typescript".to_string()];

        let mut rust_standard = create_test_standard("formatting", "Formatting Rules");
        rust_standard.tags = vec!["rust".to_string()];

        registry.load_standards(vec![ts_standard, rust_standard]).unwrap();

        let ts_standards = registry.get_standards_for_language("typescript").unwrap();
        assert_eq!(ts_standards.len(), 1);
        assert_eq!(ts_standards[0].id, "naming");

        let rust_standards = registry.get_standards_for_language("rust").unwrap();
        assert_eq!(rust_standards.len(), 1);
        assert_eq!(rust_standards[0].id, "formatting");
    }

    #[test]
    fn test_clear_registry() {
        let mut registry = InMemoryStandardsRegistry::new();
        let standards = vec![
            create_test_standard("naming", "Naming Conventions"),
            create_test_standard("formatting", "Formatting Rules"),
        ];

        registry.load_standards(standards).unwrap();
        assert_eq!(registry.count().unwrap(), 2);

        registry.clear().unwrap();
        assert_eq!(registry.count().unwrap(), 0);
    }

    #[test]
    fn test_clone_registry() {
        let mut registry = InMemoryStandardsRegistry::new();
        let standard = create_test_standard("naming", "Naming Conventions");
        registry.load_standards(vec![standard]).unwrap();

        let cloned = registry.clone();
        assert_eq!(cloned.count().unwrap(), 1);
        assert!(cloned.is_enabled("naming").unwrap());
    }

    #[test]
    fn test_with_standards_constructor() {
        let standards = vec![
            create_test_standard("naming", "Naming Conventions"),
            create_test_standard("formatting", "Formatting Rules"),
        ];

        let registry = InMemoryStandardsRegistry::with_standards(standards).unwrap();
        assert_eq!(registry.count().unwrap(), 2);
    }
}

