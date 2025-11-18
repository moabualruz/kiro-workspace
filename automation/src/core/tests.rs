//! Integration tests for core workspace identity model

#[cfg(test)]
mod workspace_identity_tests {
    use crate::core::identity::{IdentityValidator, IpBoundaryEnforcer, ProjectIdentity};
    use crate::core::workspace::{
        AccessControlManager, IpClassification, NamespaceRegistry, ProjectPurpose,
        WorkspaceIdentity, WorkspaceRole, WorkspaceType,
    };

    #[test]
    fn test_personal_workspace_creation() {
        let identity = WorkspaceIdentity::personal("my-workspace");
        assert_eq!(identity.workspace_type, WorkspaceType::Personal);
        assert_eq!(identity.name, "my-workspace");
        assert_eq!(identity.namespace_root(), "personal");
    }

    #[test]
    fn test_commercial_workspace_creation() {
        let identity = WorkspaceIdentity::commercial("my-workspace", "acme");
        assert_eq!(identity.workspace_type, WorkspaceType::Commercial);
        assert_eq!(identity.name, "my-workspace");
        assert_eq!(identity.organization, Some("acme".to_string()));
        assert_eq!(identity.namespace_root(), "com.acme");
    }

    #[test]
    fn test_open_source_workspace_creation() {
        let identity = WorkspaceIdentity::open_source("my-workspace", "apache");
        assert_eq!(identity.workspace_type, WorkspaceType::OpenSource);
        assert_eq!(identity.name, "my-workspace");
        assert_eq!(identity.community, Some("apache".to_string()));
        assert_eq!(identity.namespace_root(), "org.apache");
    }

    #[test]
    fn test_workspace_identity_validation() {
        let valid = WorkspaceIdentity::personal("my-workspace");
        assert!(valid.validate().is_ok());

        let invalid_empty = WorkspaceIdentity {
            workspace_type: WorkspaceType::Personal,
            name: String::new(),
            organization: None,
            community: None,
            behavior: None,
        };
        assert!(invalid_empty.validate().is_err());
    }

    #[test]
    fn test_workspace_behavior_configuration() {
        let personal = WorkspaceType::Personal.create_behavior(None);
        assert!(personal.learning_includes_proprietary);
        assert!(personal.learning_includes_private);
        assert!(!personal.enforces_ip_boundaries);

        let commercial = WorkspaceType::Commercial.create_behavior(Some("acme".to_string()));
        assert!(!commercial.learning_includes_proprietary);
        assert!(!commercial.learning_includes_private);
        assert!(commercial.enforces_ip_boundaries);

        let open_source = WorkspaceType::OpenSource.create_behavior(Some("apache".to_string()));
        assert!(open_source.learning_includes_proprietary);
        assert!(!open_source.learning_includes_private);
        assert!(open_source.enforces_ip_boundaries);
    }

    #[test]
    fn test_project_purpose_validation() {
        // Personal workspace allows personal and internal purposes
        assert!(IdentityValidator::validate_project_purpose(
            WorkspaceType::Personal,
            ProjectPurpose::Personal
        )
        .is_ok());

        assert!(IdentityValidator::validate_project_purpose(
            WorkspaceType::Personal,
            ProjectPurpose::Commercial
        )
        .is_err());

        // Commercial workspace allows commercial, internal, and open-source
        assert!(IdentityValidator::validate_project_purpose(
            WorkspaceType::Commercial,
            ProjectPurpose::Commercial
        )
        .is_ok());

        assert!(IdentityValidator::validate_project_purpose(
            WorkspaceType::Commercial,
            ProjectPurpose::OpenSource
        )
        .is_ok());
    }

    #[test]
    fn test_ip_classification_validation() {
        // Personal workspace allows personal and public
        assert!(IdentityValidator::validate_ip_classification(
            WorkspaceType::Personal,
            IpClassification::Personal
        )
        .is_ok());

        assert!(IdentityValidator::validate_ip_classification(
            WorkspaceType::Personal,
            IpClassification::Proprietary
        )
        .is_err());

        // Commercial workspace allows proprietary, open-source, and public
        assert!(IdentityValidator::validate_ip_classification(
            WorkspaceType::Commercial,
            IpClassification::Proprietary
        )
        .is_ok());

        assert!(IdentityValidator::validate_ip_classification(
            WorkspaceType::Commercial,
            IpClassification::OpenSource
        )
        .is_ok());
    }

    #[test]
    fn test_namespace_validation() {
        assert!(IdentityValidator::validate_namespace("personal.my-project").is_ok());
        assert!(IdentityValidator::validate_namespace("com.acme.my-project").is_ok());
        assert!(IdentityValidator::validate_namespace("org.apache.kafka").is_ok());

        // Invalid namespaces
        assert!(IdentityValidator::validate_namespace("").is_err());
        assert!(IdentityValidator::validate_namespace(".invalid").is_err());
        assert!(IdentityValidator::validate_namespace("invalid.").is_err());
        assert!(IdentityValidator::validate_namespace("UPPERCASE").is_err());
    }

    #[test]
    fn test_namespace_generation() {
        let personal = WorkspaceIdentity::personal("my-workspace");
        let ns = IdentityValidator::generate_namespace(&personal, "my_project").unwrap();
        assert_eq!(ns, "personal.my-project");

        let commercial = WorkspaceIdentity::commercial("my-workspace", "acme");
        let ns = IdentityValidator::generate_namespace(&commercial, "my_project").unwrap();
        assert_eq!(ns, "com.acme.my-project");

        let open_source = WorkspaceIdentity::open_source("my-workspace", "apache");
        let ns = IdentityValidator::generate_namespace(&open_source, "kafka").unwrap();
        assert_eq!(ns, "org.apache.kafka");
    }

    #[test]
    fn test_ip_boundary_enforcement() {
        let commercial = WorkspaceType::Commercial.create_behavior(Some("acme".to_string()));

        // Proprietary should not be included in learning
        assert!(!IpBoundaryEnforcer::should_include_in_learning(
            &commercial,
            ProjectPurpose::Commercial,
            IpClassification::Proprietary,
        ));

        // Open-source should be included
        assert!(IpBoundaryEnforcer::should_include_in_learning(
            &commercial,
            ProjectPurpose::OpenSource,
            IpClassification::OpenSource,
        ));

        // Public should always be included
        assert!(IpBoundaryEnforcer::should_include_in_learning(
            &commercial,
            ProjectPurpose::Internal,
            IpClassification::Public,
        ));
    }

    #[test]
    fn test_cross_project_inference_prevention() {
        let commercial = WorkspaceType::Commercial.create_behavior(Some("acme".to_string()));

        // Never allow inference from proprietary
        assert!(!IpBoundaryEnforcer::allow_cross_project_inference(
            &commercial,
            IpClassification::Proprietary,
            IpClassification::OpenSource,
        ));

        // Never allow inference from personal
        assert!(!IpBoundaryEnforcer::allow_cross_project_inference(
            &commercial,
            IpClassification::Personal,
            IpClassification::OpenSource,
        ));

        // Allow open-source to open-source
        assert!(IpBoundaryEnforcer::allow_cross_project_inference(
            &commercial,
            IpClassification::OpenSource,
            IpClassification::OpenSource,
        ));

        // Allow public to anything
        assert!(IpBoundaryEnforcer::allow_cross_project_inference(
            &commercial,
            IpClassification::Public,
            IpClassification::Proprietary,
        ));
    }

    #[test]
    fn test_access_control_manager() {
        let acl = AccessControlManager::new();

        // Administrator has all permissions
        assert!(acl.has_permission(WorkspaceRole::Administrator, "create_workspace"));
        assert!(acl.has_permission(WorkspaceRole::Administrator, "modify_workspace_rules"));
        assert!(acl.has_permission(WorkspaceRole::Administrator, "approve_changes"));

        // Developer has limited permissions
        assert!(acl.has_permission(WorkspaceRole::Developer, "create_project"));
        assert!(acl.has_permission(WorkspaceRole::Developer, "execute_generation"));
        assert!(!acl.has_permission(WorkspaceRole::Developer, "modify_workspace_rules"));
        assert!(!acl.has_permission(WorkspaceRole::Developer, "approve_changes"));

        // Reviewer can approve but not create
        assert!(acl.has_permission(WorkspaceRole::Reviewer, "approve_changes"));
        assert!(!acl.has_permission(WorkspaceRole::Reviewer, "create_project"));
    }

    #[test]
    fn test_namespace_registry() {
        let mut registry = NamespaceRegistry::new();

        // Register a namespace
        assert!(registry
            .register("personal.my-project", "my-project")
            .is_ok());
        assert!(!registry.is_available("personal.my-project"));
        assert_eq!(
            registry.get_project("personal.my-project"),
            Some("my-project".to_string())
        );

        // Collision detection
        assert!(registry
            .register("personal.my-project", "other-project")
            .is_err());

        // Reserve a namespace
        assert!(registry.reserve("personal.reserved").is_ok());
        assert!(!registry.is_available("personal.reserved"));

        // Suggest alternatives
        let suggestions = registry.suggest_alternatives("personal.my-project", 3);
        assert!(!suggestions.is_empty());
        assert!(suggestions.iter().all(|s| registry.is_available(s)));
    }

    #[test]
    fn test_project_identity() {
        let identity = ProjectIdentity::new(
            "my-project",
            ProjectPurpose::Commercial,
            IpClassification::Proprietary,
        )
        .with_private(true)
        .with_namespace("com.acme.my-project");

        assert_eq!(identity.name, "my-project");
        assert_eq!(identity.purpose, ProjectPurpose::Commercial);
        assert_eq!(identity.ip_classification, IpClassification::Proprietary);
        assert!(identity.is_private);
        assert_eq!(identity.namespace, "com.acme.my-project");
        assert!(identity.validate().is_ok());
    }

    #[test]
    fn test_workspace_behavior_initialization() {
        let mut identity = WorkspaceIdentity {
            workspace_type: WorkspaceType::Commercial,
            name: "test".to_string(),
            organization: Some("acme".to_string()),
            community: None,
            behavior: None,
        };

        assert!(identity.behavior().is_err());
        assert!(identity.ensure_behavior().is_ok());
        assert!(identity.behavior().is_ok());

        let behavior = identity.behavior().unwrap();
        assert!(!behavior.learning_includes_proprietary);
        assert!(behavior.enforces_ip_boundaries);
    }
}

#[cfg(test)]
mod namespace_management_tests {
    use crate::core::namespace::{
        ChangeType, EnhancedNamespaceRegistry, NamespaceGenerator, NamespacePropagationEngine,
        NamespaceValidator, PropagationStatus,
    };
    use crate::core::workspace::WorkspaceType;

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
    fn test_namespace_generator_hierarchical() {
        let gen = NamespaceGenerator::new(WorkspaceType::Commercial, Some("acme".to_string()));
        let project_ns = gen.generate_project_namespace("api").unwrap();
        let module_ns = gen.generate_module_namespace(&project_ns, "users").unwrap();
        let component_ns = gen
            .generate_component_namespace(&module_ns, "service")
            .unwrap();

        assert_eq!(project_ns, "com.acme.api");
        assert_eq!(module_ns, "com.acme.api.users");
        assert_eq!(component_ns, "com.acme.api.users.service");
    }

    #[test]
    fn test_namespace_generator_full_path() {
        let gen = NamespaceGenerator::new(WorkspaceType::Commercial, Some("acme".to_string()));
        let ns = gen
            .generate_full_namespace("api", Some("users"), Some("service"))
            .unwrap();
        assert_eq!(ns, "com.acme.api.users.service");
    }

    #[test]
    fn test_namespace_validator_format() {
        assert!(NamespaceValidator::validate_format("personal.my-project").is_ok());
        assert!(NamespaceValidator::validate_format("com.acme.api").is_ok());
        assert!(NamespaceValidator::validate_format("org.apache.kafka").is_ok());
        assert!(NamespaceValidator::validate_format("com.acme.api.users.service").is_ok());
    }

    #[test]
    fn test_namespace_validator_invalid_format() {
        // Uppercase not allowed
        assert!(NamespaceValidator::validate_format("Personal.MyProject").is_err());
        // Empty parts not allowed
        assert!(NamespaceValidator::validate_format("com..acme").is_err());
        // Cannot start with hyphen
        assert!(NamespaceValidator::validate_format("-invalid").is_err());
        // Cannot end with hyphen
        assert!(NamespaceValidator::validate_format("invalid-").is_err());
        // Empty namespace
        assert!(NamespaceValidator::validate_format("").is_err());
    }

    #[test]
    fn test_namespace_validator_name() {
        assert!(NamespaceValidator::validate_name("my-project").is_ok());
        assert!(NamespaceValidator::validate_name("my_project").is_ok());
        assert!(NamespaceValidator::validate_name("project123").is_ok());

        // Invalid names
        assert!(NamespaceValidator::validate_name("").is_err());
        assert!(NamespaceValidator::validate_name("-invalid").is_err());
        assert!(NamespaceValidator::validate_name("invalid-").is_err());
        assert!(NamespaceValidator::validate_name("UPPERCASE").is_err());
    }

    #[test]
    fn test_namespace_validator_reserved() {
        assert!(NamespaceValidator::is_reserved("system.admin"));
        assert!(NamespaceValidator::is_reserved("admin.users"));
        assert!(NamespaceValidator::is_reserved("root.config"));
        assert!(NamespaceValidator::is_reserved("internal.data"));
        assert!(!NamespaceValidator::is_reserved("personal.my-project"));
        assert!(!NamespaceValidator::is_reserved("com.acme.api"));
    }

    #[test]
    fn test_namespace_validator_complete() {
        assert!(NamespaceValidator::validate("personal.my-project").is_ok());
        assert!(NamespaceValidator::validate("com.acme.api").is_ok());

        // Reserved namespace
        assert!(NamespaceValidator::validate("system.admin").is_err());
        // Invalid format
        assert!(NamespaceValidator::validate("INVALID").is_err());
    }

    #[test]
    fn test_enhanced_registry_register() {
        let mut registry = EnhancedNamespaceRegistry::new();
        assert!(registry
            .register_with_metadata("personal.my-project", "my-project", "user1")
            .is_ok());

        let metadata = registry.get_metadata("personal.my-project");
        assert!(metadata.is_some());
        assert_eq!(metadata.unwrap().project_name, "my-project");
        assert_eq!(metadata.unwrap().created_by, "user1");
    }

    #[test]
    fn test_enhanced_registry_collision() {
        let mut registry = EnhancedNamespaceRegistry::new();
        registry
            .register_with_metadata("personal.my-project", "my-project", "user1")
            .unwrap();

        // Exact collision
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

        let metadata = registry.get_metadata("personal.my-project.users").unwrap();
        assert_eq!(
            metadata.parent_namespace,
            Some("personal.my-project".to_string())
        );
    }

    #[test]
    fn test_enhanced_registry_project_namespaces() {
        let mut registry = EnhancedNamespaceRegistry::new();
        registry
            .register_with_metadata("personal.project1", "project1", "user1")
            .unwrap();
        registry
            .register_with_metadata("personal.project1.users", "project1", "user1")
            .unwrap();
        registry
            .register_with_metadata("personal.project2", "project2", "user1")
            .unwrap();

        let project1_ns = registry.get_project_namespaces("project1");
        assert_eq!(project1_ns.len(), 2);

        let project2_ns = registry.get_project_namespaces("project2");
        assert_eq!(project2_ns.len(), 1);
    }

    #[test]
    fn test_enhanced_registry_unregister() {
        let mut registry = EnhancedNamespaceRegistry::new();
        registry
            .register_with_metadata("personal.my-project", "my-project", "user1")
            .unwrap();

        assert!(registry.unregister("personal.my-project").is_ok());
        assert!(registry.get_metadata("personal.my-project").is_none());
        assert!(registry.unregister("personal.my-project").is_err());
    }

    #[test]
    fn test_enhanced_registry_suggest_alternatives() {
        let mut registry = EnhancedNamespaceRegistry::new();
        registry
            .register_with_metadata("personal.my-project", "my-project", "user1")
            .unwrap();

        let suggestions = registry.suggest_alternatives("personal.my-project", 3);
        assert!(!suggestions.is_empty());
        assert!(suggestions.iter().all(|s| registry.is_available(s)));
        assert!(suggestions.contains(&"personal.my-project-1".to_string()));
    }

    #[test]
    fn test_enhanced_registry_all_namespaces() {
        let mut registry = EnhancedNamespaceRegistry::new();
        registry
            .register_with_metadata("personal.project1", "project1", "user1")
            .unwrap();
        registry
            .register_with_metadata("personal.project2", "project2", "user1")
            .unwrap();

        let all = registry.all_namespaces();
        assert_eq!(all.len(), 2);
        assert!(all.contains(&"personal.project1".to_string()));
        assert!(all.contains(&"personal.project2".to_string()));
    }

    #[test]
    fn test_enhanced_registry_all_projects() {
        let mut registry = EnhancedNamespaceRegistry::new();
        registry
            .register_with_metadata("personal.project1", "project1", "user1")
            .unwrap();
        registry
            .register_with_metadata("personal.project2", "project2", "user1")
            .unwrap();

        let all = registry.all_projects();
        assert_eq!(all.len(), 2);
        assert!(all.contains(&"project1".to_string()));
        assert!(all.contains(&"project2".to_string()));
    }

    #[test]
    fn test_propagation_engine_record_change() {
        let mut engine = NamespacePropagationEngine::new();
        engine
            .record_change(
                "personal.old-name",
                "personal.new-name",
                ChangeType::Renamed,
            )
            .unwrap();

        assert_eq!(engine.get_changes().len(), 1);
        assert_eq!(engine.get_changes()[0].old_namespace, "personal.old-name");
        assert_eq!(engine.get_changes()[0].new_namespace, "personal.new-name");
        assert_eq!(engine.get_changes()[0].change_type, ChangeType::Renamed);
        assert_eq!(engine.get_changes()[0].status, PropagationStatus::Pending);
    }

    #[test]
    fn test_propagation_engine_mark_completed() {
        let mut engine = NamespacePropagationEngine::new();
        engine
            .record_change(
                "personal.old-name",
                "personal.new-name",
                ChangeType::Renamed,
            )
            .unwrap();

        assert!(engine.mark_completed(0).is_ok());
        assert_eq!(engine.get_changes()[0].status, PropagationStatus::Completed);
    }

    #[test]
    fn test_propagation_engine_mark_failed() {
        let mut engine = NamespacePropagationEngine::new();
        engine
            .record_change(
                "personal.old-name",
                "personal.new-name",
                ChangeType::Renamed,
            )
            .unwrap();

        assert!(engine.mark_failed(0).is_ok());
        assert_eq!(engine.get_changes()[0].status, PropagationStatus::Failed);
    }

    #[test]
    fn test_propagation_engine_get_changes_for_namespace() {
        let mut engine = NamespacePropagationEngine::new();
        engine
            .record_change(
                "personal.old-name",
                "personal.new-name",
                ChangeType::Renamed,
            )
            .unwrap();
        engine
            .record_change(
                "personal.other-name",
                "personal.another-name",
                ChangeType::Renamed,
            )
            .unwrap();

        let changes = engine.get_changes_for_namespace("personal.old-name");
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].old_namespace, "personal.old-name");
    }

    #[test]
    fn test_propagation_engine_clear_completed() {
        let mut engine = NamespacePropagationEngine::new();
        engine
            .record_change(
                "personal.old-name",
                "personal.new-name",
                ChangeType::Renamed,
            )
            .unwrap();
        engine
            .record_change(
                "personal.other-name",
                "personal.another-name",
                ChangeType::Renamed,
            )
            .unwrap();

        engine.mark_completed(0).unwrap();
        engine.clear_completed();

        assert_eq!(engine.get_changes().len(), 1);
        assert_eq!(engine.get_changes()[0].old_namespace, "personal.other-name");
    }
}
