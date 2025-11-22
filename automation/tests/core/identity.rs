#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_workspace_identity_personal() {
        let identity = WorkspaceIdentity::personal("my-workspace");
        assert!(IdentityValidator::validate_workspace_identity(&identity).is_ok());
    }

    #[test]
    fn test_validate_workspace_identity_commercial() {
        let identity = WorkspaceIdentity::commercial("my-workspace", "acme");
        assert!(IdentityValidator::validate_workspace_identity(&identity).is_ok());
    }

    #[test]
    fn test_validate_workspace_identity_open_source() {
        let identity = WorkspaceIdentity::open_source("my-workspace", "apache");
        assert!(IdentityValidator::validate_workspace_identity(&identity).is_ok());
    }

    #[test]
    fn test_validate_project_purpose() {
        let personal_type = WorkspaceType::Personal;
        assert!(IdentityValidator::validate_project_purpose(
            personal_type,
            ProjectPurpose::Personal
        )
        .is_ok());
        assert!(IdentityValidator::validate_project_purpose(
            personal_type,
            ProjectPurpose::Commercial
        )
        .is_err());
    }

    #[test]
    fn test_validate_namespace() {
        assert!(IdentityValidator::validate_namespace("personal.my-project").is_ok());
        assert!(IdentityValidator::validate_namespace("com.acme.my-project").is_ok());
        assert!(IdentityValidator::validate_namespace("org.apache.kafka").is_ok());
        assert!(IdentityValidator::validate_namespace("").is_err());
        assert!(IdentityValidator::validate_namespace(".invalid").is_err());
        assert!(IdentityValidator::validate_namespace("invalid.").is_err());
    }

    #[test]
    fn test_generate_namespace() {
        let identity = WorkspaceIdentity::personal("my-workspace");
        let namespace = IdentityValidator::generate_namespace(&identity, "my_project").unwrap();
        assert_eq!(namespace, "personal.my-project");
    }

    #[test]
    fn test_ip_boundary_enforcement() {
        let behavior = WorkspaceType::Commercial.create_behavior(Some("acme".to_string()));

        // Proprietary should not be included in learning
        assert!(!IpBoundaryEnforcer::should_include_in_learning(
            &behavior,
            ProjectPurpose::Commercial,
            IpClassification::Proprietary,
        ));

        // Open-source should be included
        assert!(IpBoundaryEnforcer::should_include_in_learning(
            &behavior,
            ProjectPurpose::OpenSource,
            IpClassification::OpenSource,
        ));
    }

    #[test]
    fn test_cross_project_inference() {
        let behavior = WorkspaceType::Commercial.create_behavior(Some("acme".to_string()));

        // Never allow inference from proprietary
        assert!(!IpBoundaryEnforcer::allow_cross_project_inference(
            &behavior,
            IpClassification::Proprietary,
            IpClassification::OpenSource,
        ));

        // Allow open-source to open-source
        assert!(IpBoundaryEnforcer::allow_cross_project_inference(
            &behavior,
            IpClassification::OpenSource,
            IpClassification::OpenSource,
        ));
    }
}

