#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_compatibility_valid() {
        let features = vec![
            EnterpriseFeature {
                name: "security".to_string(),
                description: "Security features".to_string(),
                enabled_by_default: true,
                dependencies: vec![],
                config: HashMap::new(),
            },
            EnterpriseFeature {
                name: "logging".to_string(),
                description: "Logging features".to_string(),
                enabled_by_default: true,
                dependencies: vec!["security".to_string()],
                config: HashMap::new(),
            },
        ];

        let result = FeatureConfigurator::validate_compatibility(&features).unwrap();
        assert!(result.is_valid);
        assert!(result.errors.is_empty());
    }

    #[test]
    fn test_validate_compatibility_missing_dependency() {
        let features = vec![EnterpriseFeature {
            name: "logging".to_string(),
            description: "Logging features".to_string(),
            enabled_by_default: true,
            dependencies: vec!["nonexistent".to_string()],
            config: HashMap::new(),
        }];

        let result = FeatureConfigurator::validate_compatibility(&features).unwrap();
        assert!(!result.is_valid);
        assert!(!result.errors.is_empty());
    }

    #[test]
    fn test_inject_security_features() {
        let mut project = create_test_project();
        let mut config = HashMap::new();
        config.insert("auth_type".to_string(), "oauth2".to_string());

        assert!(FeatureConfigurator::inject_security_features(&mut project, &config).is_ok());
        assert!(project
            .configuration_files
            .iter()
            .any(|f| f.path == "config/security.yaml"));
    }

    fn create_test_project() -> GeneratedProject {
        GeneratedProject {
            root_path: "/test/project".to_string(),
            structure: crate::boilerplate_management::ProjectStructure {
                root: "project".to_string(),
                directories: vec!["src".to_string(), "config".to_string()],
            },
            configuration_files: vec![],
            source_files: vec![],
            documentation_files: vec![],
            cicd_files: vec![],
            applied_standards: vec![],
            compliance_status: crate::boilerplate_management::ComplianceStatus::Pending,
        }
    }
}

