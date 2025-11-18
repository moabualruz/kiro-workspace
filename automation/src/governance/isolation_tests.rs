//! Comprehensive tests for the project isolation enforcer

#[cfg(test)]
mod tests {
    use crate::governance::isolation::*;

    #[test]
    fn test_project_scope_creation() {
        let scope = ProjectScope::new("project-a".to_string(), "projects/project-a".to_string());

        assert_eq!(scope.project_name, "project-a");
        assert_eq!(scope.project_path, "projects/project-a");
        assert_eq!(scope.parent_product, None);
    }

    #[test]
    fn test_project_scope_with_parent() {
        let scope = ProjectScope::with_parent(
            "mobile-app".to_string(),
            "projects/product-1/mobile-app".to_string(),
            "product-1".to_string(),
        );

        assert_eq!(scope.project_name, "mobile-app");
        assert_eq!(scope.parent_product, Some("product-1".to_string()));
    }

    #[test]
    fn test_same_product_detection() {
        let scope1 = ProjectScope::with_parent(
            "mobile-app".to_string(),
            "projects/product-1/mobile-app".to_string(),
            "product-1".to_string(),
        );
        let scope2 = ProjectScope::with_parent(
            "web-app".to_string(),
            "projects/product-1/web-app".to_string(),
            "product-1".to_string(),
        );
        let scope3 = ProjectScope::with_parent(
            "other-app".to_string(),
            "projects/product-2/other-app".to_string(),
            "product-2".to_string(),
        );

        assert!(scope1.same_product(&scope2));
        assert!(!scope1.same_product(&scope3));
    }

    #[test]
    fn test_register_project() {
        let enforcer = ProjectIsolationEnforcer::new();
        let scope = ProjectScope::new("project-a".to_string(), "projects/project-a".to_string());

        assert!(enforcer.register_project(scope).is_ok());
    }

    #[test]
    fn test_get_registered_project() {
        let enforcer = ProjectIsolationEnforcer::new();
        let scope = ProjectScope::new("project-a".to_string(), "projects/project-a".to_string());

        enforcer.register_project(scope.clone()).unwrap();
        let retrieved = enforcer.get_project("project-a").unwrap();

        assert_eq!(retrieved, Some(scope));
    }

    #[test]
    fn test_namespace_collision_detection() {
        let enforcer = ProjectIsolationEnforcer::new();
        let scope1 = ProjectScope::new("project-a".to_string(), "projects/project-a".to_string());
        let scope2 = ProjectScope::new(
            "project-a".to_string(),
            "projects/other/project-a".to_string(),
        );

        assert!(enforcer.register_project(scope1).is_ok());
        let result = enforcer.register_project(scope2);

        assert!(result.is_err());
        assert!(result.unwrap_err().contains("collision"));
    }

    #[test]
    fn test_unregister_project() {
        let enforcer = ProjectIsolationEnforcer::new();
        let scope = ProjectScope::new("project-a".to_string(), "projects/project-a".to_string());

        enforcer.register_project(scope).unwrap();
        assert!(enforcer.unregister_project("project-a").is_ok());
        assert_eq!(enforcer.get_project("project-a").unwrap(), None);
    }

    #[test]
    fn test_cross_project_reference_denied_by_default() {
        let enforcer = ProjectIsolationEnforcer::new();
        let scope1 = ProjectScope::new("project-a".to_string(), "projects/project-a".to_string());
        let scope2 = ProjectScope::new("project-b".to_string(), "projects/project-b".to_string());

        enforcer.register_project(scope1).unwrap();
        enforcer.register_project(scope2).unwrap();

        let allowed = enforcer
            .is_cross_project_allowed("project-a", "project-b")
            .unwrap();
        assert!(!allowed);
    }

    #[test]
    fn test_same_project_reference_always_allowed() {
        let enforcer = ProjectIsolationEnforcer::new();
        let scope = ProjectScope::new("project-a".to_string(), "projects/project-a".to_string());

        enforcer.register_project(scope).unwrap();

        let allowed = enforcer
            .is_cross_project_allowed("project-a", "project-a")
            .unwrap();
        assert!(allowed);
    }

    #[test]
    fn test_declare_sharing() {
        let enforcer = ProjectIsolationEnforcer::new();
        let scope1 = ProjectScope::new("project-a".to_string(), "projects/project-a".to_string());
        let scope2 = ProjectScope::new("project-b".to_string(), "projects/project-b".to_string());

        enforcer.register_project(scope1).unwrap();
        enforcer.register_project(scope2).unwrap();

        let declaration = enforcer
            .declare_sharing(
                "sharing-1".to_string(),
                SharingType::Service,
                vec!["project-a".to_string(), "project-b".to_string()],
                "/shared/service".to_string(),
                "Shared service".to_string(),
            )
            .unwrap();

        assert_eq!(declaration.id, "sharing-1");
        assert_eq!(declaration.resource_type, SharingType::Service);
        assert_eq!(declaration.approval_status, ApprovalStatus::Pending);
    }

    #[test]
    fn test_declare_sharing_with_nonexistent_project() {
        let enforcer = ProjectIsolationEnforcer::new();
        let scope = ProjectScope::new("project-a".to_string(), "projects/project-a".to_string());

        enforcer.register_project(scope).unwrap();

        let result = enforcer.declare_sharing(
            "sharing-1".to_string(),
            SharingType::Service,
            vec!["project-a".to_string(), "nonexistent".to_string()],
            "/shared/service".to_string(),
            "Shared service".to_string(),
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_approve_sharing() {
        let enforcer = ProjectIsolationEnforcer::new();
        let scope1 = ProjectScope::new("project-a".to_string(), "projects/project-a".to_string());
        let scope2 = ProjectScope::new("project-b".to_string(), "projects/project-b".to_string());

        enforcer.register_project(scope1).unwrap();
        enforcer.register_project(scope2).unwrap();

        enforcer
            .declare_sharing(
                "sharing-1".to_string(),
                SharingType::Service,
                vec!["project-a".to_string(), "project-b".to_string()],
                "/shared/service".to_string(),
                "Shared service".to_string(),
            )
            .unwrap();

        assert!(enforcer.approve_sharing("sharing-1").is_ok());

        let allowed = enforcer
            .is_cross_project_allowed("project-a", "project-b")
            .unwrap();
        assert!(allowed);
    }

    #[test]
    fn test_reject_sharing() {
        let enforcer = ProjectIsolationEnforcer::new();
        let scope1 = ProjectScope::new("project-a".to_string(), "projects/project-a".to_string());
        let scope2 = ProjectScope::new("project-b".to_string(), "projects/project-b".to_string());

        enforcer.register_project(scope1).unwrap();
        enforcer.register_project(scope2).unwrap();

        enforcer
            .declare_sharing(
                "sharing-1".to_string(),
                SharingType::Service,
                vec!["project-a".to_string(), "project-b".to_string()],
                "/shared/service".to_string(),
                "Shared service".to_string(),
            )
            .unwrap();

        assert!(enforcer.reject_sharing("sharing-1").is_ok());

        let allowed = enforcer
            .is_cross_project_allowed("project-a", "project-b")
            .unwrap();
        assert!(!allowed);
    }

    #[test]
    fn test_record_reference() {
        let enforcer = ProjectIsolationEnforcer::new();
        let scope1 = ProjectScope::new("project-a".to_string(), "projects/project-a".to_string());
        let scope2 = ProjectScope::new("project-b".to_string(), "projects/project-b".to_string());

        enforcer.register_project(scope1).unwrap();
        enforcer.register_project(scope2).unwrap();

        assert!(enforcer
            .record_reference(
                "project-a".to_string(),
                "project-b".to_string(),
                ReferenceType::Import,
                "src/main.rs:10".to_string(),
            )
            .is_ok());

        let references = enforcer.get_cross_project_references().unwrap();
        assert_eq!(references.len(), 1);
        assert!(!references[0].is_allowed);
    }

    #[test]
    fn test_record_allowed_reference() {
        let enforcer = ProjectIsolationEnforcer::new();
        let scope1 = ProjectScope::new("project-a".to_string(), "projects/project-a".to_string());
        let scope2 = ProjectScope::new("project-b".to_string(), "projects/project-b".to_string());

        enforcer.register_project(scope1).unwrap();
        enforcer.register_project(scope2).unwrap();

        enforcer
            .declare_sharing(
                "sharing-1".to_string(),
                SharingType::Service,
                vec!["project-a".to_string(), "project-b".to_string()],
                "/shared/service".to_string(),
                "Shared service".to_string(),
            )
            .unwrap();

        enforcer.approve_sharing("sharing-1").unwrap();

        enforcer
            .record_reference(
                "project-a".to_string(),
                "project-b".to_string(),
                ReferenceType::Import,
                "src/main.rs:10".to_string(),
            )
            .unwrap();

        let references = enforcer.get_cross_project_references().unwrap();
        assert_eq!(references.len(), 1);
        assert!(references[0].is_allowed);
    }

    #[test]
    fn test_record_violation() {
        let enforcer = ProjectIsolationEnforcer::new();

        assert!(enforcer
            .record_violation(
                "project-a".to_string(),
                "project-b".to_string(),
                ViolationType::UnintendedReference,
                ViolationSeverity::High,
                "src/main.rs:10".to_string(),
                "Unintended cross-project reference".to_string(),
            )
            .is_ok());

        let violations = enforcer.get_violations().unwrap();
        assert_eq!(violations.len(), 1);
        assert_eq!(
            violations[0].violation_type,
            ViolationType::UnintendedReference
        );
    }

    #[test]
    fn test_validate_isolation_with_violations() {
        let enforcer = ProjectIsolationEnforcer::new();
        let scope1 = ProjectScope::new("project-a".to_string(), "projects/project-a".to_string());
        let scope2 = ProjectScope::new("project-b".to_string(), "projects/project-b".to_string());

        enforcer.register_project(scope1).unwrap();
        enforcer.register_project(scope2).unwrap();

        enforcer
            .record_reference(
                "project-a".to_string(),
                "project-b".to_string(),
                ReferenceType::Import,
                "src/main.rs:10".to_string(),
            )
            .unwrap();

        let result = enforcer.validate_isolation().unwrap();
        assert!(!result.is_valid);
        assert!(!result.violations.is_empty());
    }

    #[test]
    fn test_validate_isolation_without_violations() {
        let enforcer = ProjectIsolationEnforcer::new();
        let scope1 = ProjectScope::new("project-a".to_string(), "projects/project-a".to_string());
        let scope2 = ProjectScope::new("project-b".to_string(), "projects/project-b".to_string());

        enforcer.register_project(scope1).unwrap();
        enforcer.register_project(scope2).unwrap();

        let result = enforcer.validate_isolation().unwrap();
        assert!(result.is_valid);
        assert!(result.violations.is_empty());
    }

    #[test]
    fn test_get_all_projects() {
        let enforcer = ProjectIsolationEnforcer::new();
        let scope1 = ProjectScope::new("project-a".to_string(), "projects/project-a".to_string());
        let scope2 = ProjectScope::new("project-b".to_string(), "projects/project-b".to_string());

        enforcer.register_project(scope1).unwrap();
        enforcer.register_project(scope2).unwrap();

        let projects = enforcer.get_all_projects().unwrap();
        assert_eq!(projects.len(), 2);
    }

    #[test]
    fn test_same_product_check() {
        let enforcer = ProjectIsolationEnforcer::new();
        let scope1 = ProjectScope::with_parent(
            "mobile-app".to_string(),
            "projects/product-1/mobile-app".to_string(),
            "product-1".to_string(),
        );
        let scope2 = ProjectScope::with_parent(
            "web-app".to_string(),
            "projects/product-1/web-app".to_string(),
            "product-1".to_string(),
        );

        enforcer.register_project(scope1).unwrap();
        enforcer.register_project(scope2).unwrap();

        let same = enforcer.same_product("mobile-app", "web-app").unwrap();
        assert!(same);
    }

    #[test]
    fn test_get_sharing_declarations() {
        let enforcer = ProjectIsolationEnforcer::new();
        let scope1 = ProjectScope::new("project-a".to_string(), "projects/project-a".to_string());
        let scope2 = ProjectScope::new("project-b".to_string(), "projects/project-b".to_string());

        enforcer.register_project(scope1).unwrap();
        enforcer.register_project(scope2).unwrap();

        enforcer
            .declare_sharing(
                "sharing-1".to_string(),
                SharingType::Service,
                vec!["project-a".to_string(), "project-b".to_string()],
                "/shared/service".to_string(),
                "Shared service".to_string(),
            )
            .unwrap();

        let declarations = enforcer.get_sharing_declarations().unwrap();
        assert_eq!(declarations.len(), 1);
        assert_eq!(declarations[0].id, "sharing-1");
    }

    #[test]
    fn test_multiple_sharing_types() {
        let enforcer = ProjectIsolationEnforcer::new();
        let scope1 = ProjectScope::new("project-a".to_string(), "projects/project-a".to_string());
        let scope2 = ProjectScope::new("project-b".to_string(), "projects/project-b".to_string());

        enforcer.register_project(scope1).unwrap();
        enforcer.register_project(scope2).unwrap();

        let types = vec![
            SharingType::Service,
            SharingType::Schema,
            SharingType::Utility,
            SharingType::Api,
            SharingType::Configuration,
            SharingType::Sdk,
            SharingType::Other,
        ];

        for (i, sharing_type) in types.iter().enumerate() {
            let result = enforcer.declare_sharing(
                format!("sharing-{}", i),
                *sharing_type,
                vec!["project-a".to_string(), "project-b".to_string()],
                format!("/shared/resource-{}", i),
                format!("Shared resource {}", i),
            );
            assert!(result.is_ok());
        }

        let declarations = enforcer.get_sharing_declarations().unwrap();
        assert_eq!(declarations.len(), 7);
    }

    #[test]
    fn test_reference_types() {
        let enforcer = ProjectIsolationEnforcer::new();
        let scope1 = ProjectScope::new("project-a".to_string(), "projects/project-a".to_string());
        let scope2 = ProjectScope::new("project-b".to_string(), "projects/project-b".to_string());

        enforcer.register_project(scope1).unwrap();
        enforcer.register_project(scope2).unwrap();

        let types = vec![
            ReferenceType::Import,
            ReferenceType::Dependency,
            ReferenceType::ApiCall,
            ReferenceType::DataAccess,
            ReferenceType::EventSubscription,
            ReferenceType::Other,
        ];

        for (i, ref_type) in types.iter().enumerate() {
            let result = enforcer.record_reference(
                "project-a".to_string(),
                "project-b".to_string(),
                *ref_type,
                format!("src/file.rs:{}", i),
            );
            assert!(result.is_ok());
        }

        let references = enforcer.get_cross_project_references().unwrap();
        assert_eq!(references.len(), 6);
    }
}
