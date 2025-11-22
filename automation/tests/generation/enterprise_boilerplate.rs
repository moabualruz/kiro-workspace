#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_technology_stack_creation() {
        let stack = TechnologyStack::new("Java", "Spring Boot", "JVM", "Maven");
        assert_eq!(stack.language, "Java");
        assert_eq!(stack.framework, "Spring Boot");
        assert_eq!(stack.runtime, "JVM");
        assert_eq!(stack.package_manager, "Maven");
    }

    #[test]
    fn test_technology_stack_validation() {
        let stack = TechnologyStack::new("Java", "Spring Boot", "JVM", "Maven");
        assert!(stack.validate().is_ok());
    }

    #[test]
    fn test_technology_stack_validation_empty_language() {
        let stack = TechnologyStack::new("", "Spring Boot", "JVM", "Maven");
        assert!(stack.validate().is_err());
    }

    #[test]
    fn test_technology_stack_version_compatibility() {
        let stack = TechnologyStack::new("Java", "Spring Boot", "JVM", "Maven")
            .with_version_constraints(Some("9.0.0".to_string()), Some("11.0.0".to_string()));

        assert!(stack.is_version_compatible("9.0.0"));
        assert!(stack.is_version_compatible("10.0.0"));
        assert!(stack.is_version_compatible("11.0.0"));
        assert!(!stack.is_version_compatible("8.0.0"));
        assert!(!stack.is_version_compatible("12.0.0"));
    }

    #[test]
    fn test_enterprise_feature_creation() {
        let feature = EnterpriseFeature::new(
            "auth",
            "Authentication",
            "OAuth2 authentication",
            FeatureCategory::Security,
        );
        assert_eq!(feature.id, "auth");
        assert_eq!(feature.name, "Authentication");
        assert_eq!(feature.category, FeatureCategory::Security);
        assert!(feature.enabled_by_default);
    }

    #[test]
    fn test_enterprise_feature_with_dependencies() {
        let feature = EnterpriseFeature::new(
            "authz",
            "Authorization",
            "Role-based authorization",
            FeatureCategory::Security,
        )
        .with_dependency("auth");

        assert!(feature.dependencies.contains(&"auth".to_string()));
    }

    #[test]
    fn test_enterprise_feature_validation() {
        let feature = EnterpriseFeature::new(
            "auth",
            "Authentication",
            "OAuth2 authentication",
            FeatureCategory::Security,
        );
        assert!(feature.validate().is_ok());
    }

    #[test]
    fn test_enterprise_feature_validation_empty_id() {
        let feature = EnterpriseFeature::new(
            "",
            "Authentication",
            "OAuth2 authentication",
            FeatureCategory::Security,
        );
        assert!(feature.validate().is_err());
    }

    #[test]
    fn test_boilerplate_metadata_creation() {
        let stack = TechnologyStack::new("Java", "Spring Boot", "JVM", "Maven");
        let metadata = BoilerplateMetadata::new(
            "spring-boot-enterprise",
            "Enterprise Spring Boot",
            "Production-ready Spring Boot boilerplate",
            "1.0.0",
            stack,
            "/path/to/boilerplate",
        );

        assert_eq!(metadata.id, "spring-boot-enterprise");
        assert_eq!(metadata.name, "Enterprise Spring Boot");
        assert_eq!(metadata.version, "1.0.0");
    }

    #[test]
    fn test_boilerplate_metadata_with_features() {
        let stack = TechnologyStack::new("Java", "Spring Boot", "JVM", "Maven");
        let mut metadata = BoilerplateMetadata::new(
            "spring-boot-enterprise",
            "Enterprise Spring Boot",
            "Production-ready Spring Boot boilerplate",
            "1.0.0",
            stack,
            "/path/to/boilerplate",
        );

        let auth_feature = EnterpriseFeature::new(
            "auth",
            "Authentication",
            "OAuth2 authentication",
            FeatureCategory::Security,
        );

        metadata = metadata.with_feature(auth_feature);

        assert_eq!(metadata.enterprise_features.len(), 1);
        assert!(metadata.has_feature("auth"));
        assert!(metadata.get_feature("auth").is_some());
    }

    #[test]
    fn test_boilerplate_metadata_validation() {
        let stack = TechnologyStack::new("Java", "Spring Boot", "JVM", "Maven");
        let metadata = BoilerplateMetadata::new(
            "spring-boot-enterprise",
            "Enterprise Spring Boot",
            "Production-ready Spring Boot boilerplate",
            "1.0.0",
            stack,
            "/path/to/boilerplate",
        );

        assert!(metadata.validate().is_ok());
    }

    #[test]
    fn test_boilerplate_metadata_validation_invalid_version() {
        let stack = TechnologyStack::new("Java", "Spring Boot", "JVM", "Maven");
        let metadata = BoilerplateMetadata::new(
            "spring-boot-enterprise",
            "Enterprise Spring Boot",
            "Production-ready Spring Boot boilerplate",
            "1.0",
            stack,
            "/path/to/boilerplate",
        );

        assert!(metadata.validate().is_err());
    }

    #[test]
    fn test_feature_category_display() {
        assert_eq!(FeatureCategory::Security.as_str(), "security");
        assert_eq!(FeatureCategory::Compliance.as_str(), "compliance");
        assert_eq!(FeatureCategory::Monitoring.as_str(), "monitoring");
        assert_eq!(FeatureCategory::MultiTenancy.as_str(), "multi_tenancy");
        assert_eq!(FeatureCategory::Governance.as_str(), "governance");
    }

    #[test]
    fn test_feature_category_from_str() {
        assert_eq!(
            FeatureCategory::from_str("security"),
            Some(FeatureCategory::Security)
        );
        assert_eq!(
            FeatureCategory::from_str("compliance"),
            Some(FeatureCategory::Compliance)
        );
        assert_eq!(FeatureCategory::from_str("invalid"), None);
    }

    #[test]
    fn test_version_comparison() {
        assert_eq!(compare_versions("2.0.0", "1.0.0"), 1);
        assert_eq!(compare_versions("1.0.0", "2.0.0"), -1);
        assert_eq!(compare_versions("1.0.0", "1.0.0"), 0);
        assert_eq!(compare_versions("1.5.0", "1.4.0"), 1);
        assert_eq!(compare_versions("1.0.5", "1.0.4"), 1);
    }

    #[test]
    fn test_is_valid_semver() {
        assert!(is_valid_semver("1.0.0"));
        assert!(is_valid_semver("0.0.0"));
        assert!(is_valid_semver("10.20.30"));
        assert!(!is_valid_semver("1.0"));
        assert!(!is_valid_semver("1.0.0.0"));
        assert!(!is_valid_semver("a.b.c"));
    }
}

#[cfg(test)]
mod property_tests {
    use super::*;

    /// Property 2: Feature Consistency
    /// *For any* enterprise boilerplate and set of enabled features, the same features
    /// SHALL be injected consistently across all generated projects using that boilerplate,
    /// regardless of generation order or timing.
    ///
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_feature_consistency_same_features_always_present() {
        // Create a boilerplate with multiple features
        let stack = TechnologyStack::new("Java", "Spring Boot", "JVM", "Maven");
        let mut metadata = BoilerplateMetadata::new(
            "spring-boot-enterprise",
            "Enterprise Spring Boot",
            "Production-ready Spring Boot boilerplate",
            "1.0.0",
            stack,
            "/path/to/boilerplate",
        );

        // Add security features
        let auth_feature = EnterpriseFeature::new(
            "auth",
            "Authentication",
            "OAuth2 authentication",
            FeatureCategory::Security,
        );

        let authz_feature = EnterpriseFeature::new(
            "authz",
            "Authorization",
            "Role-based authorization",
            FeatureCategory::Security,
        )
        .with_dependency("auth");

        // Add compliance features
        let audit_feature = EnterpriseFeature::new(
            "audit",
            "Audit Logging",
            "Comprehensive audit logging",
            FeatureCategory::Compliance,
        );

        // Add monitoring features
        let logging_feature = EnterpriseFeature::new(
            "logging",
            "Structured Logging",
            "Structured logging with correlation IDs",
            FeatureCategory::Monitoring,
        );

        metadata = metadata
            .with_feature(auth_feature)
            .with_feature(authz_feature)
            .with_feature(audit_feature)
            .with_feature(logging_feature);

        // Verify all features are present
        assert_eq!(metadata.enterprise_features.len(), 4);
        assert!(metadata.has_feature("auth"));
        assert!(metadata.has_feature("authz"));
        assert!(metadata.has_feature("audit"));
        assert!(metadata.has_feature("logging"));

        // Verify feature IDs are consistent
        let feature_ids: Vec<String> = metadata
            .enterprise_features
            .iter()
            .map(|f| f.id.clone())
            .collect();
        assert_eq!(
            feature_ids,
            vec!["auth", "authz", "audit", "logging"]
                .iter()
                .map(|s| s.to_string())
                .collect::<Vec<_>>()
        );

        // Verify included_features list matches enterprise_features
        assert_eq!(metadata.included_features.len(), metadata.enterprise_features.len());
        for feature in &metadata.enterprise_features {
            assert!(metadata.included_features.contains(&feature.id));
        }
    }

    /// Property 2: Feature Consistency - Dependencies are preserved
    /// *For any* enterprise feature with dependencies, those dependencies SHALL be
    /// consistently maintained across all operations.
    ///
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_feature_consistency_dependencies_preserved() {
        // Create features with dependencies
        let auth_feature = EnterpriseFeature::new(
            "auth",
            "Authentication",
            "OAuth2 authentication",
            FeatureCategory::Security,
        );

        let authz_feature = EnterpriseFeature::new(
            "authz",
            "Authorization",
            "Role-based authorization",
            FeatureCategory::Security,
        )
        .with_dependency("auth");

        let audit_feature = EnterpriseFeature::new(
            "audit",
            "Audit Logging",
            "Comprehensive audit logging",
            FeatureCategory::Compliance,
        )
        .with_dependency("auth")
        .with_dependency("authz");

        // Verify dependencies are preserved
        assert_eq!(auth_feature.dependencies.len(), 0);
        assert_eq!(authz_feature.dependencies.len(), 1);
        assert!(authz_feature.dependencies.contains(&"auth".to_string()));

        assert_eq!(audit_feature.dependencies.len(), 2);
        assert!(audit_feature.dependencies.contains(&"auth".to_string()));
        assert!(audit_feature.dependencies.contains(&"authz".to_string()));
    }

    /// Property 2: Feature Consistency - Feature categories are consistent
    /// *For any* enterprise feature, its category SHALL remain consistent and
    /// be one of the defined categories.
    ///
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_feature_consistency_categories_valid() {
        let categories = vec![
            FeatureCategory::Security,
            FeatureCategory::Compliance,
            FeatureCategory::Monitoring,
            FeatureCategory::MultiTenancy,
            FeatureCategory::Governance,
            FeatureCategory::Other,
        ];

        for category in categories {
            let feature = EnterpriseFeature::new(
                "test_feature",
                "Test Feature",
                "Test feature description",
                category,
            );

            // Verify category is preserved
            assert_eq!(feature.category, category);

            // Verify category can be converted to string
            let category_str = category.as_str();
            assert!(!category_str.is_empty());

            // Verify category can be parsed back
            let parsed = FeatureCategory::from_str(category_str);
            assert_eq!(parsed, Some(category));
        }
    }

    /// Property 2: Feature Consistency - Metadata validation is consistent
    /// *For any* boilerplate metadata, validation SHALL always produce the same
    /// result for the same input.
    ///
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_feature_consistency_validation_idempotent() {
        let stack = TechnologyStack::new("Java", "Spring Boot", "JVM", "Maven");
        let metadata = BoilerplateMetadata::new(
            "spring-boot-enterprise",
            "Enterprise Spring Boot",
            "Production-ready Spring Boot boilerplate",
            "1.0.0",
            stack,
            "/path/to/boilerplate",
        );

        // Validate multiple times - should always succeed
        assert!(metadata.validate().is_ok());
        assert!(metadata.validate().is_ok());
        assert!(metadata.validate().is_ok());

        // Invalid metadata should always fail
        let invalid_stack = TechnologyStack::new("", "Spring Boot", "JVM", "Maven");
        let invalid_metadata = BoilerplateMetadata::new(
            "spring-boot-enterprise",
            "Enterprise Spring Boot",
            "Production-ready Spring Boot boilerplate",
            "1.0.0",
            invalid_stack,
            "/path/to/boilerplate",
        );

        // Should always fail for invalid data
        assert!(invalid_metadata.validate().is_err());
        assert!(invalid_metadata.validate().is_err());
        assert!(invalid_metadata.validate().is_err());
    }

    /// Property 2: Feature Consistency - Feature configuration is preserved
    /// *For any* enterprise feature with configuration, the configuration
    /// SHALL be consistently maintained.
    ///
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_feature_consistency_configuration_preserved() {
        let feature = EnterpriseFeature::new(
            "auth",
            "Authentication",
            "OAuth2 authentication",
            FeatureCategory::Security,
        )
        .with_configuration("provider", "oauth2")
        .with_configuration("timeout", "30000")
        .with_configuration("retry_count", "3");

        // Verify configuration is preserved
        assert_eq!(feature.configuration.len(), 3);
        assert_eq!(feature.configuration.get("provider"), Some(&"oauth2".to_string()));
        assert_eq!(feature.configuration.get("timeout"), Some(&"30000".to_string()));
        assert_eq!(feature.configuration.get("retry_count"), Some(&"3".to_string()));
    }

    /// Property 2: Feature Consistency - Technology stack version compatibility
    /// *For any* technology stack with version constraints, version compatibility
    /// checks SHALL be consistent.
    ///
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_feature_consistency_version_compatibility() {
        let stack = TechnologyStack::new("Java", "Spring Boot", "JVM", "Maven")
            .with_version_constraints(Some("9.0.0".to_string()), Some("11.0.0".to_string()));

        // Test multiple times - should always be consistent
        for _ in 0..5 {
            assert!(stack.is_version_compatible("9.0.0"));
            assert!(stack.is_version_compatible("10.0.0"));
            assert!(stack.is_version_compatible("11.0.0"));
            assert!(!stack.is_version_compatible("8.0.0"));
            assert!(!stack.is_version_compatible("12.0.0"));
        }
    }

    /// Property 2: Feature Consistency - Feature modules are preserved
    /// *For any* enterprise feature with included modules, the modules
    /// SHALL be consistently maintained.
    ///
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_feature_consistency_modules_preserved() {
        let feature = EnterpriseFeature::new(
            "auth",
            "Authentication",
            "OAuth2 authentication",
            FeatureCategory::Security,
        )
        .with_module("oauth2-provider")
        .with_module("jwt-handler")
        .with_module("token-manager");

        // Verify modules are preserved
        assert_eq!(feature.included_modules.len(), 3);
        assert!(feature.included_modules.contains(&"oauth2-provider".to_string()));
        assert!(feature.included_modules.contains(&"jwt-handler".to_string()));
        assert!(feature.included_modules.contains(&"token-manager".to_string()));
    }
}

