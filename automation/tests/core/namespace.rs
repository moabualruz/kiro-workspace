#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_namespace_generator_personal() {
        let gen = NamespaceGenerator::new(WorkspaceType::Personal, None);
        let ns = gen.generate_project_namespace("my-project").unwrap();
        assert_eq!(ns, "personal.my-project");
    }

    #[test]
    fn test_namespace_generator_commercial() {
        let gen = NamespaceGenerator::new(WorkspaceType::Commercial, Some("acme".to_string()));
        let ns = gen.generate_project_namespace("api").unwrap();
        assert_eq!(ns, "com.acme.api");
    }

    #[test]
    fn test_namespace_generator_opensource() {
        let gen = NamespaceGenerator::new(WorkspaceType::OpenSource, Some("apache".to_string()));
        let ns = gen.generate_project_namespace("kafka").unwrap();
        assert_eq!(ns, "org.apache.kafka");
    }

    #[test]
    fn test_namespace_validator_format() {
        assert!(NamespaceValidator::validate_format("personal.my-project").is_ok());
        assert!(NamespaceValidator::validate_format("com.acme.api").is_ok());
        assert!(NamespaceValidator::validate_format("org.apache.kafka").is_ok());
    }

    #[test]
    fn test_namespace_validator_invalid_format() {
        assert!(NamespaceValidator::validate_format("Personal.MyProject").is_err());
        assert!(NamespaceValidator::validate_format("com..acme").is_err());
        assert!(NamespaceValidator::validate_format("-invalid").is_err());
    }

    #[test]
    fn test_namespace_validator_reserved() {
        assert!(NamespaceValidator::is_reserved("system.admin"));
        assert!(NamespaceValidator::is_reserved("admin.users"));
        assert!(!NamespaceValidator::is_reserved("personal.my-project"));
    }

    #[test]
    fn test_enhanced_registry_register() {
        let mut registry = EnhancedNamespaceRegistry::new();
        assert!(registry
            .register_with_metadata("personal.my-project", "my-project", "user1")
            .is_ok());
        assert!(registry.get_metadata("personal.my-project").is_some());
    }

    #[test]
    fn test_enhanced_registry_collision() {
        let mut registry = EnhancedNamespaceRegistry::new();
        registry
            .register_with_metadata("personal.my-project", "my-project", "user1")
            .unwrap();
        assert!(registry
            .register_with_metadata("personal.my-project", "other-project", "user1")
            .is_err());
    }

    #[test]
    fn test_enhanced_registry_hierarchy() {
        let mut registry = EnhancedNamespaceRegistry::new();
        registry
            .register_with_metadata("personal.my-project", "my-project", "user1")
            .unwrap();
        registry
            .register_with_metadata("personal.my-project.users", "my-project", "user1")
            .unwrap();

        let children = registry.get_children("personal.my-project");
        assert_eq!(children.len(), 1);
        assert_eq!(children[0], "personal.my-project.users");
    }

    #[test]
    fn test_propagation_engine() {
        let mut engine = NamespacePropagationEngine::new();
        engine
            .record_change(
                "personal.old-name",
                "personal.new-name",
                ChangeType::Renamed,
            )
            .unwrap();

        assert_eq!(engine.get_changes().len(), 1);
        assert_eq!(engine.get_changes()[0].status, PropagationStatus::Pending);

        engine.mark_completed(0).unwrap();
        assert_eq!(engine.get_changes()[0].status, PropagationStatus::Completed);
    }
}

