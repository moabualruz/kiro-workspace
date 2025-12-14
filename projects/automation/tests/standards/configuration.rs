#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_severity_display() {
        assert_eq!(Severity::Info.to_string(), "info");
        assert_eq!(Severity::Warning.to_string(), "warning");
        assert_eq!(Severity::Error.to_string(), "error");
        assert_eq!(Severity::Critical.to_string(), "critical");
    }

    #[test]
    fn test_category_display() {
        assert_eq!(StandardCategory::Naming.to_string(), "naming");
        assert_eq!(StandardCategory::Formatting.to_string(), "formatting");
        assert_eq!(StandardCategory::Architecture.to_string(), "architecture");
        assert_eq!(StandardCategory::Security.to_string(), "security");
        assert_eq!(StandardCategory::Performance.to_string(), "performance");
        assert_eq!(StandardCategory::Testing.to_string(), "testing");
        assert_eq!(StandardCategory::Documentation.to_string(), "documentation");
        assert_eq!(StandardCategory::Other.to_string(), "other");
    }

    #[test]
    fn test_standard_definition_serialization() {
        let standard = StandardDefinition {
            id: "test-standard".to_string(),
            name: "Test Standard".to_string(),
            description: "A test standard".to_string(),
            category: StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "Test Author".to_string(),
            license: "MIT".to_string(),
            rules: vec![],
            tags: vec!["test".to_string()],
            documentation_url: None,
        };

        let json = serde_json::to_string(&standard).expect("Failed to serialize");
        let deserialized: StandardDefinition =
            serde_json::from_str(&json).expect("Failed to deserialize");

        assert_eq!(standard.id, deserialized.id);
        assert_eq!(standard.name, deserialized.name);
    }
}

