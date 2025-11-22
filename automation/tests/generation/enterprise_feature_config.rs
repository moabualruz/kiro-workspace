#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_feature_config_creation() {
        let config = FeatureConfig::new("TestOrg");
        assert_eq!(config.organization_name, "TestOrg");
        assert!(config.enabled_features.is_empty());
    }

    #[test]
    fn test_feature_config_enable_feature() {
        let mut config = FeatureConfig::new("TestOrg");
        config.enable_feature("security");
        assert!(config.is_feature_enabled("security"));
    }

    #[test]
    fn test_feature_config_set_parameter() {
        let mut config = FeatureConfig::new("TestOrg");
        config.set_parameter("key", "value");
        assert_eq!(config.get_parameter("key"), Some(&"value".to_string()));
    }

    #[test]
    fn test_security_feature_module() {
        let module = SecurityFeatureModule;
        assert_eq!(module.name(), "Security");
        assert_eq!(module.category(), FeatureCategory::Security);
        assert!(module.dependencies().is_empty());
    }

    #[test]
    fn test_security_feature_module_validate_config() {
        let module = SecurityFeatureModule;
        let config = FeatureConfig::new("TestOrg");
        assert!(module.validate_config(&config).is_ok());
    }

    #[test]
    fn test_security_feature_module_validate_config_empty_org() {
        let module = SecurityFeatureModule;
        let config = FeatureConfig::new("");
        assert!(module.validate_config(&config).is_err());
    }

    #[test]
    fn test_compliance_feature_module() {
        let module = ComplianceFeatureModule;
        assert_eq!(module.name(), "Compliance");
        assert_eq!(module.category(), FeatureCategory::Compliance);
        assert_eq!(module.dependencies(), vec!["security".to_string()]);
    }

    #[test]
    fn test_monitoring_feature_module() {
        let module = MonitoringFeatureModule;
        assert_eq!(module.name(), "Monitoring");
        assert_eq!(module.category(), FeatureCategory::Monitoring);
        assert!(module.dependencies().is_empty());
    }

    #[test]
    fn test_multi_tenancy_feature_module() {
        let module = MultiTenancyFeatureModule;
        assert_eq!(module.name(), "Multi-Tenancy");
        assert_eq!(module.category(), FeatureCategory::MultiTenancy);
        assert_eq!(
            module.dependencies(),
            vec!["security".to_string(), "compliance".to_string()]
        );
    }

    #[test]
    fn test_project_structure_creation() {
        let project = ProjectStructure::new("/path/to/project");
        assert_eq!(project.root_path, "/path/to/project");
        assert!(project.directories.is_empty());
        assert!(project.files.is_empty());
    }

    #[test]
    fn test_project_structure_add_directory() {
        let mut project = ProjectStructure::new("/path/to/project");
        project.add_directory("src", "Source code");
        assert_eq!(project.directories.len(), 1);
        assert_eq!(project.directories[0].path, "src");
    }

    #[test]
    fn test_project_structure_add_file() {
        let mut project = ProjectStructure::new("/path/to/project");
        project.add_file("README.md", "# Project");
        assert_eq!(project.files.len(), 1);
        assert_eq!(project.files[0].path, "README.md");
    }

    #[test]
    fn test_project_structure_add_config_file() {
        let mut project = ProjectStructure::new("/path/to/project");
        project.add_config_file("config.yaml", "key: value", "Configuration");
        assert_eq!(project.config_files.len(), 1);
        assert_eq!(project.config_files[0].path, "config.yaml");
    }

    #[test]
    fn test_security_feature_inject() {
        let module = SecurityFeatureModule;
        let mut project = ProjectStructure::new("/path/to/project");
        let config = FeatureConfig::new("TestOrg");
        
        assert!(module.inject(&mut project, &config).is_ok());
        assert!(!project.directories.is_empty());
        assert!(!project.config_files.is_empty());
    }

    #[test]
    fn test_compliance_feature_inject() {
        let module = ComplianceFeatureModule;
        let mut project = ProjectStructure::new("/path/to/project");
        let config = FeatureConfig::new("TestOrg");
        
        assert!(module.inject(&mut project, &config).is_ok());
        assert!(!project.directories.is_empty());
        assert!(!project.config_files.is_empty());
    }

    #[test]
    fn test_monitoring_feature_inject() {
        let module = MonitoringFeatureModule;
        let mut project = ProjectStructure::new("/path/to/project");
        let config = FeatureConfig::new("TestOrg");
        
        assert!(module.inject(&mut project, &config).is_ok());
        assert!(!project.directories.is_empty());
        assert!(!project.config_files.is_empty());
    }

    #[test]
    fn test_multi_tenancy_feature_inject() {
        let module = MultiTenancyFeatureModule;
        let mut project = ProjectStructure::new("/path/to/project");
        let config = FeatureConfig::new("TestOrg");
        
        assert!(module.inject(&mut project, &config).is_ok());
        assert!(!project.directories.is_empty());
        assert!(!project.config_files.is_empty());
    }
}

#[cfg(test)]
mod property_tests {
    use super::*;

    /// Property 2: Feature Consistency
    /// *For any* enterprise feature module, the same features SHALL be injected
    /// consistently across all generated projects using that module, regardless
    /// of generation order or timing.
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_feature_consistency_security_module_idempotent() {
        let module = SecurityFeatureModule;
        let config = FeatureConfig::new("TestOrg");

        // First injection
        let mut project1 = ProjectStructure::new("/path/to/project1");
        assert!(module.inject(&mut project1, &config).is_ok());
        let config_count_1 = project1.config_files.len();
        let dir_count_1 = project1.directories.len();

        // Second injection (should be identical)
        let mut project2 = ProjectStructure::new("/path/to/project2");
        assert!(module.inject(&mut project2, &config).is_ok());
        let config_count_2 = project2.config_files.len();
        let dir_count_2 = project2.directories.len();

        // Verify consistency
        assert_eq!(config_count_1, config_count_2);
        assert_eq!(dir_count_1, dir_count_2);
    }

    /// Property 2: Feature Consistency - Compliance module
    /// *For any* compliance feature module, the same features SHALL be injected
    /// consistently across all generated projects.
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_feature_consistency_compliance_module_idempotent() {
        let module = ComplianceFeatureModule;
        let config = FeatureConfig::new("TestOrg");

        // First injection
        let mut project1 = ProjectStructure::new("/path/to/project1");
        assert!(module.inject(&mut project1, &config).is_ok());
        let config_count_1 = project1.config_files.len();

        // Second injection (should be identical)
        let mut project2 = ProjectStructure::new("/path/to/project2");
        assert!(module.inject(&mut project2, &config).is_ok());
        let config_count_2 = project2.config_files.len();

        // Verify consistency
        assert_eq!(config_count_1, config_count_2);
    }

    /// Property 2: Feature Consistency - Monitoring module
    /// *For any* monitoring feature module, the same features SHALL be injected
    /// consistently across all generated projects.
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_feature_consistency_monitoring_module_idempotent() {
        let module = MonitoringFeatureModule;
        let config = FeatureConfig::new("TestOrg");

        // First injection
        let mut project1 = ProjectStructure::new("/path/to/project1");
        assert!(module.inject(&mut project1, &config).is_ok());
        let config_count_1 = project1.config_files.len();

        // Second injection (should be identical)
        let mut project2 = ProjectStructure::new("/path/to/project2");
        assert!(module.inject(&mut project2, &config).is_ok());
        let config_count_2 = project2.config_files.len();

        // Verify consistency
        assert_eq!(config_count_1, config_count_2);
    }

    /// Property 2: Feature Consistency - Multi-tenancy module
    /// *For any* multi-tenancy feature module, the same features SHALL be injected
    /// consistently across all generated projects.
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_feature_consistency_multi_tenancy_module_idempotent() {
        let module = MultiTenancyFeatureModule;
        let config = FeatureConfig::new("TestOrg");

        // First injection
        let mut project1 = ProjectStructure::new("/path/to/project1");
        assert!(module.inject(&mut project1, &config).is_ok());
        let config_count_1 = project1.config_files.len();

        // Second injection (should be identical)
        let mut project2 = ProjectStructure::new("/path/to/project2");
        assert!(module.inject(&mut project2, &config).is_ok());
        let config_count_2 = project2.config_files.len();

        // Verify consistency
        assert_eq!(config_count_1, config_count_2);
    }

    /// Property 2: Feature Consistency - Feature names are consistent
    /// *For any* enterprise feature module, the name SHALL remain consistent
    /// across all invocations.
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_feature_consistency_names_constant() {
        let modules: Vec<Box<dyn EnterpriseFeatureModule>> = vec![
            Box::new(SecurityFeatureModule),
            Box::new(ComplianceFeatureModule),
            Box::new(MonitoringFeatureModule),
            Box::new(MultiTenancyFeatureModule),
        ];

        for module in modules {
            let name1 = module.name();
            let name2 = module.name();
            let name3 = module.name();

            // Verify name is consistent across multiple calls
            assert_eq!(name1, name2);
            assert_eq!(name2, name3);
        }
    }

    /// Property 2: Feature Consistency - Feature categories are consistent
    /// *For any* enterprise feature module, the category SHALL remain consistent
    /// across all invocations.
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_feature_consistency_categories_constant() {
        let security_module = SecurityFeatureModule;
        let compliance_module = ComplianceFeatureModule;
        let monitoring_module = MonitoringFeatureModule;
        let multi_tenancy_module = MultiTenancyFeatureModule;

        // Verify categories are consistent
        assert_eq!(security_module.category(), FeatureCategory::Security);
        assert_eq!(security_module.category(), FeatureCategory::Security);

        assert_eq!(compliance_module.category(), FeatureCategory::Compliance);
        assert_eq!(compliance_module.category(), FeatureCategory::Compliance);

        assert_eq!(monitoring_module.category(), FeatureCategory::Monitoring);
        assert_eq!(monitoring_module.category(), FeatureCategory::Monitoring);

        assert_eq!(multi_tenancy_module.category(), FeatureCategory::MultiTenancy);
        assert_eq!(multi_tenancy_module.category(), FeatureCategory::MultiTenancy);
    }

    /// Property 2: Feature Consistency - Dependencies are consistent
    /// *For any* enterprise feature module, the dependencies SHALL remain consistent
    /// across all invocations.
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_feature_consistency_dependencies_constant() {
        let security_module = SecurityFeatureModule;
        let compliance_module = ComplianceFeatureModule;
        let monitoring_module = MonitoringFeatureModule;
        let multi_tenancy_module = MultiTenancyFeatureModule;

        // Verify dependencies are consistent
        let security_deps_1 = security_module.dependencies();
        let security_deps_2 = security_module.dependencies();
        assert_eq!(security_deps_1, security_deps_2);

        let compliance_deps_1 = compliance_module.dependencies();
        let compliance_deps_2 = compliance_module.dependencies();
        assert_eq!(compliance_deps_1, compliance_deps_2);
        assert_eq!(compliance_deps_1, vec!["security".to_string()]);

        let monitoring_deps_1 = monitoring_module.dependencies();
        let monitoring_deps_2 = monitoring_module.dependencies();
        assert_eq!(monitoring_deps_1, monitoring_deps_2);

        let multi_tenancy_deps_1 = multi_tenancy_module.dependencies();
        let multi_tenancy_deps_2 = multi_tenancy_module.dependencies();
        assert_eq!(multi_tenancy_deps_1, multi_tenancy_deps_2);
        assert_eq!(
            multi_tenancy_deps_1,
            vec!["security".to_string(), "compliance".to_string()]
        );
    }

    /// Property 2: Feature Consistency - Configuration generation is deterministic
    /// *For any* enterprise feature module and configuration, the generated
    /// configuration SHALL be identical across multiple invocations.
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_feature_consistency_config_generation_deterministic() {
        let module = SecurityFeatureModule;
        let config = FeatureConfig::new("TestOrg");

        // Generate configuration multiple times
        let config1 = module.generate_config(&config).unwrap();
        let config2 = module.generate_config(&config).unwrap();
        let config3 = module.generate_config(&config).unwrap();

        // Verify all configurations are identical
        assert_eq!(config1, config2);
        assert_eq!(config2, config3);
    }

    /// Property 2: Feature Consistency - Feature parameters are consistent
    /// *For any* enterprise feature module, the parameters SHALL remain consistent
    /// across all invocations.
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_feature_consistency_parameters_constant() {
        let security_module = SecurityFeatureModule;
        let compliance_module = ComplianceFeatureModule;
        let monitoring_module = MonitoringFeatureModule;
        let multi_tenancy_module = MultiTenancyFeatureModule;

        // Verify parameters are consistent
        let security_params_1 = security_module.get_parameters();
        let security_params_2 = security_module.get_parameters();
        assert_eq!(security_params_1, security_params_2);

        let compliance_params_1 = compliance_module.get_parameters();
        let compliance_params_2 = compliance_module.get_parameters();
        assert_eq!(compliance_params_1, compliance_params_2);

        let monitoring_params_1 = monitoring_module.get_parameters();
        let monitoring_params_2 = monitoring_module.get_parameters();
        assert_eq!(monitoring_params_1, monitoring_params_2);

        let multi_tenancy_params_1 = multi_tenancy_module.get_parameters();
        let multi_tenancy_params_2 = multi_tenancy_module.get_parameters();
        assert_eq!(multi_tenancy_params_1, multi_tenancy_params_2);
    }

    /// Property 2: Feature Consistency - Feature config validation is consistent
    /// *For any* feature configuration, validation SHALL produce the same result
    /// across multiple invocations.
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_feature_consistency_validation_idempotent() {
        let module = SecurityFeatureModule;
        let config = FeatureConfig::new("TestOrg");

        // Validate multiple times
        let result1 = module.validate_config(&config);
        let result2 = module.validate_config(&config);
        let result3 = module.validate_config(&config);

        // All results should be the same
        assert_eq!(result1.is_ok(), result2.is_ok());
        assert_eq!(result2.is_ok(), result3.is_ok());
    }

    /// Property 2: Feature Consistency - Feature config validation fails consistently
    /// *For any* invalid feature configuration, validation SHALL consistently fail
    /// across multiple invocations.
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_feature_consistency_validation_fails_consistently() {
        let module = SecurityFeatureModule;
        let config = FeatureConfig::new(""); // Empty organization name

        // Validate multiple times
        let result1 = module.validate_config(&config);
        let result2 = module.validate_config(&config);
        let result3 = module.validate_config(&config);

        // All results should fail
        assert!(result1.is_err());
        assert!(result2.is_err());
        assert!(result3.is_err());
    }
}

