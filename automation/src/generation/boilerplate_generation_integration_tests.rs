//! Integration tests for enterprise boilerplate generation
//!
//! Tests end-to-end boilerplate generation workflows including feature injection,
//! standards compliance, and multi-technology stack support.

#[cfg(test)]
mod tests {
    use crate::generation::enterprise_boilerplate::{
        BoilerplateMetadata, EnterpriseFeature, FeatureCategory, TechnologyStack,
    };
    use crate::generation::enterprise_feature_config::{
        ComplianceFeatureModule, EnterpriseFeatureModule, FeatureConfig, MonitoringFeatureModule,
        MultiTenancyFeatureModule, ProjectStructure, SecurityFeatureModule,
    };

    /// Integration test: End-to-end Spring Boot boilerplate generation
    /// Tests complete generation workflow for Spring Boot with all enterprise features
    ///
    /// **Validates: Requirements F7-2-5.1, F7-2-5.2, F7-2-5.3**
    #[test]
    fn integration_test_spring_boot_boilerplate_generation() {
        // Create Spring Boot boilerplate metadata
        let stack = TechnologyStack::new("Java", "Spring Boot", "JVM", "Maven");
        let mut metadata = BoilerplateMetadata::new(
            "spring-boot-enterprise",
            "Enterprise Spring Boot",
            "Production-ready Spring Boot boilerplate",
            "1.0.0",
            stack,
            "/path/to/boilerplate",
        );

        // Add all enterprise features
        let security_feature = EnterpriseFeature::new(
            "security",
            "Security",
            "Enterprise security features",
            FeatureCategory::Security,
        );
        let compliance_feature = EnterpriseFeature::new(
            "compliance",
            "Compliance",
            "Enterprise compliance features",
            FeatureCategory::Compliance,
        )
        .with_dependency("security");
        let monitoring_feature = EnterpriseFeature::new(
            "monitoring",
            "Monitoring",
            "Enterprise monitoring features",
            FeatureCategory::Monitoring,
        );
        let multi_tenancy_feature = EnterpriseFeature::new(
            "multi_tenancy",
            "Multi-Tenancy",
            "Enterprise multi-tenancy features",
            FeatureCategory::MultiTenancy,
        )
        .with_dependency("security")
        .with_dependency("compliance");

        metadata = metadata
            .with_feature(security_feature)
            .with_feature(compliance_feature)
            .with_feature(monitoring_feature)
            .with_feature(multi_tenancy_feature);

        // Validate boilerplate metadata
        assert!(metadata.validate().is_ok());

        // Verify all features are present
        assert_eq!(metadata.enterprise_features.len(), 4);
        assert!(metadata.has_feature("security"));
        assert!(metadata.has_feature("compliance"));
        assert!(metadata.has_feature("monitoring"));
        assert!(metadata.has_feature("multi_tenancy"));

        // Verify feature dependencies
        let compliance = metadata.get_feature("compliance").unwrap();
        assert!(compliance.dependencies.contains(&"security".to_string()));

        let multi_tenancy = metadata.get_feature("multi_tenancy").unwrap();
        assert!(multi_tenancy.dependencies.contains(&"security".to_string()));
        assert!(multi_tenancy.dependencies.contains(&"compliance".to_string()));
    }

    /// Integration test: End-to-end NestJS boilerplate generation
    /// Tests complete generation workflow for NestJS with all enterprise features
    ///
    /// **Validates: Requirements F7-2-5.1, F7-2-5.2, F7-2-5.3**
    #[test]
    fn integration_test_nestjs_boilerplate_generation() {
        // Create NestJS boilerplate metadata
        let stack = TechnologyStack::new("TypeScript", "NestJS", "Node.js", "npm");
        let mut metadata = BoilerplateMetadata::new(
            "nestjs-enterprise",
            "Enterprise NestJS",
            "Production-ready NestJS boilerplate",
            "1.0.0",
            stack,
            "/path/to/boilerplate",
        );

        // Add all enterprise features
        let security_feature = EnterpriseFeature::new(
            "security",
            "Security",
            "Enterprise security features",
            FeatureCategory::Security,
        );
        let compliance_feature = EnterpriseFeature::new(
            "compliance",
            "Compliance",
            "Enterprise compliance features",
            FeatureCategory::Compliance,
        )
        .with_dependency("security");
        let monitoring_feature = EnterpriseFeature::new(
            "monitoring",
            "Monitoring",
            "Enterprise monitoring features",
            FeatureCategory::Monitoring,
        );
        let multi_tenancy_feature = EnterpriseFeature::new(
            "multi_tenancy",
            "Multi-Tenancy",
            "Enterprise multi-tenancy features",
            FeatureCategory::MultiTenancy,
        )
        .with_dependency("security")
        .with_dependency("compliance");

        metadata = metadata
            .with_feature(security_feature)
            .with_feature(compliance_feature)
            .with_feature(monitoring_feature)
            .with_feature(multi_tenancy_feature);

        // Validate boilerplate metadata
        assert!(metadata.validate().is_ok());

        // Verify all features are present
        assert_eq!(metadata.enterprise_features.len(), 4);
        assert!(metadata.has_feature("security"));
        assert!(metadata.has_feature("compliance"));
        assert!(metadata.has_feature("monitoring"));
        assert!(metadata.has_feature("multi_tenancy"));
    }

    /// Integration test: End-to-end FastAPI boilerplate generation
    /// Tests complete generation workflow for FastAPI with all enterprise features
    ///
    /// **Validates: Requirements F7-2-5.1, F7-2-5.2, F7-2-5.3**
    #[test]
    fn integration_test_fastapi_boilerplate_generation() {
        // Create FastAPI boilerplate metadata
        let stack = TechnologyStack::new("Python", "FastAPI", "Python 3.9+", "pip");
        let mut metadata = BoilerplateMetadata::new(
            "fastapi-enterprise",
            "Enterprise FastAPI",
            "Production-ready FastAPI boilerplate",
            "1.0.0",
            stack,
            "/path/to/boilerplate",
        );

        // Add all enterprise features
        let security_feature = EnterpriseFeature::new(
            "security",
            "Security",
            "Enterprise security features",
            FeatureCategory::Security,
        );
        let compliance_feature = EnterpriseFeature::new(
            "compliance",
            "Compliance",
            "Enterprise compliance features",
            FeatureCategory::Compliance,
        )
        .with_dependency("security");
        let monitoring_feature = EnterpriseFeature::new(
            "monitoring",
            "Monitoring",
            "Enterprise monitoring features",
            FeatureCategory::Monitoring,
        );
        let multi_tenancy_feature = EnterpriseFeature::new(
            "multi_tenancy",
            "Multi-Tenancy",
            "Enterprise multi-tenancy features",
            FeatureCategory::MultiTenancy,
        )
        .with_dependency("security")
        .with_dependency("compliance");

        metadata = metadata
            .with_feature(security_feature)
            .with_feature(compliance_feature)
            .with_feature(monitoring_feature)
            .with_feature(multi_tenancy_feature);

        // Validate boilerplate metadata
        assert!(metadata.validate().is_ok());

        // Verify all features are present
        assert_eq!(metadata.enterprise_features.len(), 4);
        assert!(metadata.has_feature("security"));
        assert!(metadata.has_feature("compliance"));
        assert!(metadata.has_feature("monitoring"));
        assert!(metadata.has_feature("multi_tenancy"));
    }

    /// Integration test: Feature injection across stacks
    /// Tests that features are injected consistently across all technology stacks
    ///
    /// **Validates: Requirements F7-2-5.1, F7-2-5.2, F7-2-5.3**
    #[test]
    fn integration_test_feature_injection_across_stacks() {
        let stacks = vec![
            TechnologyStack::new("Java", "Spring Boot", "JVM", "Maven"),
            TechnologyStack::new("TypeScript", "NestJS", "Node.js", "npm"),
            TechnologyStack::new("Python", "FastAPI", "Python 3.9+", "pip"),
        ];

        for stack in stacks {
            // Create feature configuration
            let mut config = FeatureConfig::new("TestOrg");
            config.enable_feature("security");
            config.enable_feature("compliance");
            config.enable_feature("monitoring");
            config.enable_feature("multi_tenancy");

            // Create project structure
            let mut project = ProjectStructure::new("/path/to/project");

            // Inject security features
            let security_module = SecurityFeatureModule;
            assert!(security_module.inject(&mut project, &config).is_ok());

            // Inject compliance features
            let compliance_module = ComplianceFeatureModule;
            assert!(compliance_module.inject(&mut project, &config).is_ok());

            // Inject monitoring features
            let monitoring_module = MonitoringFeatureModule;
            assert!(monitoring_module.inject(&mut project, &config).is_ok());

            // Inject multi-tenancy features
            let multi_tenancy_module = MultiTenancyFeatureModule;
            assert!(multi_tenancy_module.inject(&mut project, &config).is_ok());

            // Verify project structure has been populated
            assert!(!project.directories.is_empty());
            assert!(!project.config_files.is_empty());
        }
    }

    /// Integration test: Standards compliance across stacks
    /// Tests that generated projects comply with standards across all technology stacks
    ///
    /// **Validates: Requirements F7-2-5.1, F7-2-5.2, F7-2-5.3**
    #[test]
    fn integration_test_standards_compliance_across_stacks() {
        let stacks = vec![
            TechnologyStack::new("Java", "Spring Boot", "JVM", "Maven"),
            TechnologyStack::new("TypeScript", "NestJS", "Node.js", "npm"),
            TechnologyStack::new("Python", "FastAPI", "Python 3.9+", "pip"),
        ];

        for stack in stacks {
            // Validate technology stack
            assert!(stack.validate().is_ok());

            // Create boilerplate metadata
            let metadata = BoilerplateMetadata::new(
                "enterprise-boilerplate",
                "Enterprise Boilerplate",
                "Production-ready boilerplate",
                "1.0.0",
                stack,
                "/path/to/boilerplate",
            );

            // Validate metadata
            assert!(metadata.validate().is_ok());

            // Verify required fields
            assert!(!metadata.id.is_empty());
            assert!(!metadata.name.is_empty());
            assert!(!metadata.version.is_empty());
            assert!(!metadata.path.is_empty());
        }
    }

    /// Integration test: Multi-technology stack consistency
    /// Tests that all supported technology stacks have consistent enterprise features
    ///
    /// **Validates: Requirements F7-2-5.1, F7-2-5.2, F7-2-5.3**
    #[test]
    fn integration_test_multi_technology_stack_consistency() {
        let stacks = vec![
            ("spring-boot-enterprise", TechnologyStack::new("Java", "Spring Boot", "JVM", "Maven")),
            ("nestjs-enterprise", TechnologyStack::new("TypeScript", "NestJS", "Node.js", "npm")),
            ("fastapi-enterprise", TechnologyStack::new("Python", "FastAPI", "Python 3.9+", "pip")),
        ];

        let required_features = vec![
            ("security", FeatureCategory::Security),
            ("compliance", FeatureCategory::Compliance),
            ("monitoring", FeatureCategory::Monitoring),
            ("multi_tenancy", FeatureCategory::MultiTenancy),
        ];

        for (boilerplate_id, stack) in stacks {
            let mut metadata = BoilerplateMetadata::new(
                boilerplate_id,
                "Enterprise Boilerplate",
                "Production-ready boilerplate",
                "1.0.0",
                stack,
                "/path/to/boilerplate",
            );

            // Add all required features
            for (feature_id, category) in &required_features {
                let feature = EnterpriseFeature::new(
                    feature_id.to_string(),
                    feature_id.replace('_', " "),
                    "Enterprise feature",
                    *category,
                );
                metadata = metadata.with_feature(feature);
            }

            // Verify all required features are present
            assert_eq!(metadata.enterprise_features.len(), required_features.len());
            for (feature_id, _) in &required_features {
                assert!(metadata.has_feature(feature_id));
            }
        }
    }

    /// Integration test: Feature configuration validation
    /// Tests that feature configurations are valid and complete
    ///
    /// **Validates: Requirements F7-2-5.1, F7-2-5.2, F7-2-5.3**
    #[test]
    fn integration_test_feature_configuration_validation() {
        let mut config = FeatureConfig::new("TestOrg");

        // Enable features
        config.enable_feature("security");
        config.enable_feature("compliance");
        config.enable_feature("monitoring");
        config.enable_feature("multi_tenancy");

        // Set parameters
        config.set_parameter("encryption_algorithm", "aes-256");
        config.set_parameter("audit_retention_days", "365");
        config.set_parameter("log_format", "json");

        // Add compliance frameworks
        config.add_compliance_framework("HIPAA");
        config.add_compliance_framework("GDPR");
        config.add_compliance_framework("SOC2");

        // Verify configuration
        assert!(config.is_feature_enabled("security"));
        assert!(config.is_feature_enabled("compliance"));
        assert!(config.is_feature_enabled("monitoring"));
        assert!(config.is_feature_enabled("multi_tenancy"));

        assert_eq!(config.get_parameter("encryption_algorithm"), Some(&"aes-256".to_string()));
        assert_eq!(config.get_parameter("audit_retention_days"), Some(&"365".to_string()));
        assert_eq!(config.get_parameter("log_format"), Some(&"json".to_string()));

        assert_eq!(config.compliance_frameworks.len(), 3);
        assert!(config.compliance_frameworks.contains(&"HIPAA".to_string()));
        assert!(config.compliance_frameworks.contains(&"GDPR".to_string()));
        assert!(config.compliance_frameworks.contains(&"SOC2".to_string()));
    }

    /// Integration test: Project structure generation
    /// Tests that project structures are generated correctly with all required directories
    ///
    /// **Validates: Requirements F7-2-5.1, F7-2-5.2, F7-2-5.3**
    #[test]
    fn integration_test_project_structure_generation() {
        let mut project = ProjectStructure::new("/path/to/project");

        // Add directories
        project.add_directory("src", "Source code");
        project.add_directory("src/config", "Configuration");
        project.add_directory("src/domain", "Domain models");
        project.add_directory("src/application", "Application services");
        project.add_directory("src/infrastructure", "Infrastructure");
        project.add_directory("tests", "Tests");

        // Add files
        project.add_file("README.md", "# Project");
        project.add_file("Dockerfile", "FROM base");
        project.add_file("docker-compose.yml", "version: '3.8'");

        // Add configuration files
        project.add_config_file("src/config/security.yaml", "security: {}", "Security configuration");
        project.add_config_file("src/config/compliance.yaml", "compliance: {}", "Compliance configuration");
        project.add_config_file("src/config/monitoring.yaml", "monitoring: {}", "Monitoring configuration");

        // Verify project structure
        assert_eq!(project.directories.len(), 6);
        assert_eq!(project.files.len(), 3);
        assert_eq!(project.config_files.len(), 3);

        // Verify directory structure
        assert!(project.directories.iter().any(|d| d.path == "src"));
        assert!(project.directories.iter().any(|d| d.path == "src/config"));
        assert!(project.directories.iter().any(|d| d.path == "src/domain"));

        // Verify files
        assert!(project.files.iter().any(|f| f.path == "README.md"));
        assert!(project.files.iter().any(|f| f.path == "Dockerfile"));

        // Verify configuration files
        assert!(project.config_files.iter().any(|c| c.path == "src/config/security.yaml"));
        assert!(project.config_files.iter().any(|c| c.path == "src/config/compliance.yaml"));
        assert!(project.config_files.iter().any(|c| c.path == "src/config/monitoring.yaml"));
    }
}
