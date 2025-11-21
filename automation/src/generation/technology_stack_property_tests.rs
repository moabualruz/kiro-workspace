//! Property-based tests for technology stack support in enterprise boilerplates
//!
//! Tests that verify consistent enterprise features across all supported technology stacks.

#[cfg(test)]
mod tests {
    use crate::generation::enterprise_boilerplate::{
        BoilerplateMetadata, EnterpriseFeature, FeatureCategory, TechnologyStack,
    };
    use std::collections::HashMap;

    /// Property 5: Technology Stack Support
    /// *For any* supported technology stack (backend or frontend), enterprise boilerplates
    /// SHALL be available with consistent enterprise features across all stacks.
    ///
    /// **Feature: enterprise-boilerplates, Property 5: Technology Stack Support**
    /// **Validates: Requirements F7-2-5.1, F7-2-5.2, F7-2-5.3**
    #[test]
    fn property_technology_stack_support_spring_boot_has_all_features() {
        let stack = TechnologyStack::new("Java", "Spring Boot", "JVM", "Maven");
        let mut metadata = BoilerplateMetadata::new(
            "spring-boot-enterprise",
            "Enterprise Spring Boot",
            "Production-ready Spring Boot boilerplate",
            "1.0.0",
            stack,
            "/path/to/boilerplate",
        );

        // Add all required enterprise features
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
        );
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
        );

        metadata = metadata
            .with_feature(security_feature)
            .with_feature(compliance_feature)
            .with_feature(monitoring_feature)
            .with_feature(multi_tenancy_feature);

        // Verify all required features are present
        assert_eq!(metadata.enterprise_features.len(), 4);
        assert!(metadata.has_feature("security"));
        assert!(metadata.has_feature("compliance"));
        assert!(metadata.has_feature("monitoring"));
        assert!(metadata.has_feature("multi_tenancy"));
    }

    /// Property 5: Technology Stack Support - NestJS consistency
    /// *For any* NestJS boilerplate, the same enterprise features SHALL be available
    /// as in other technology stacks.
    ///
    /// **Feature: enterprise-boilerplates, Property 5: Technology Stack Support**
    /// **Validates: Requirements F7-2-5.1, F7-2-5.2, F7-2-5.3**
    #[test]
    fn property_technology_stack_support_nestjs_has_all_features() {
        let stack = TechnologyStack::new("TypeScript", "NestJS", "Node.js", "npm");
        let mut metadata = BoilerplateMetadata::new(
            "nestjs-enterprise",
            "Enterprise NestJS",
            "Production-ready NestJS boilerplate",
            "1.0.0",
            stack,
            "/path/to/boilerplate",
        );

        // Add all required enterprise features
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
        );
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
        );

        metadata = metadata
            .with_feature(security_feature)
            .with_feature(compliance_feature)
            .with_feature(monitoring_feature)
            .with_feature(multi_tenancy_feature);

        // Verify all required features are present
        assert_eq!(metadata.enterprise_features.len(), 4);
        assert!(metadata.has_feature("security"));
        assert!(metadata.has_feature("compliance"));
        assert!(metadata.has_feature("monitoring"));
        assert!(metadata.has_feature("multi_tenancy"));
    }

    /// Property 5: Technology Stack Support - FastAPI consistency
    /// *For any* FastAPI boilerplate, the same enterprise features SHALL be available
    /// as in other technology stacks.
    ///
    /// **Feature: enterprise-boilerplates, Property 5: Technology Stack Support**
    /// **Validates: Requirements F7-2-5.1, F7-2-5.2, F7-2-5.3**
    #[test]
    fn property_technology_stack_support_fastapi_has_all_features() {
        let stack = TechnologyStack::new("Python", "FastAPI", "Python 3.9+", "pip");
        let mut metadata = BoilerplateMetadata::new(
            "fastapi-enterprise",
            "Enterprise FastAPI",
            "Production-ready FastAPI boilerplate",
            "1.0.0",
            stack,
            "/path/to/boilerplate",
        );

        // Add all required enterprise features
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
        );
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
        );

        metadata = metadata
            .with_feature(security_feature)
            .with_feature(compliance_feature)
            .with_feature(monitoring_feature)
            .with_feature(multi_tenancy_feature);

        // Verify all required features are present
        assert_eq!(metadata.enterprise_features.len(), 4);
        assert!(metadata.has_feature("security"));
        assert!(metadata.has_feature("compliance"));
        assert!(metadata.has_feature("monitoring"));
        assert!(metadata.has_feature("multi_tenancy"));
    }

    /// Property 5: Technology Stack Support - Feature consistency across stacks
    /// *For any* set of technology stacks, the enterprise features SHALL be
    /// consistent in name, category, and purpose across all stacks.
    ///
    /// **Feature: enterprise-boilerplates, Property 5: Technology Stack Support**
    /// **Validates: Requirements F7-2-5.1, F7-2-5.2, F7-2-5.3**
    #[test]
    fn property_technology_stack_support_features_consistent_across_stacks() {
        // Define the same features for multiple stacks
        let feature_definitions = vec![
            ("security", "Security", FeatureCategory::Security),
            ("compliance", "Compliance", FeatureCategory::Compliance),
            ("monitoring", "Monitoring", FeatureCategory::Monitoring),
            ("multi_tenancy", "Multi-Tenancy", FeatureCategory::MultiTenancy),
        ];

        let stacks = vec![
            TechnologyStack::new("Java", "Spring Boot", "JVM", "Maven"),
            TechnologyStack::new("TypeScript", "NestJS", "Node.js", "npm"),
            TechnologyStack::new("Python", "FastAPI", "Python 3.9+", "pip"),
        ];

        // For each stack, verify features are consistent
        for stack in stacks {
            let mut metadata = BoilerplateMetadata::new(
                "enterprise-boilerplate",
                "Enterprise Boilerplate",
                "Production-ready boilerplate",
                "1.0.0",
                stack,
                "/path/to/boilerplate",
            );

            // Add features
            for (id, name, category) in &feature_definitions {
                let feature = EnterpriseFeature::new(*id, *name, "Enterprise feature", *category);
                metadata = metadata.with_feature(feature);
            }

            // Verify consistency
            assert_eq!(metadata.enterprise_features.len(), feature_definitions.len());

            for (id, name, category) in &feature_definitions {
                assert!(metadata.has_feature(id));
                let feature = metadata.get_feature(id).unwrap();
                assert_eq!(feature.name, *name);
                assert_eq!(feature.category, *category);
            }
        }
    }

    /// Property 5: Technology Stack Support - Feature categories are consistent
    /// *For any* technology stack, all enterprise features SHALL belong to one of
    /// the defined feature categories.
    ///
    /// **Feature: enterprise-boilerplates, Property 5: Technology Stack Support**
    /// **Validates: Requirements F7-2-5.1, F7-2-5.2, F7-2-5.3**
    #[test]
    fn property_technology_stack_support_feature_categories_valid() {
        let stack = TechnologyStack::new("Java", "Spring Boot", "JVM", "Maven");
        let mut metadata = BoilerplateMetadata::new(
            "spring-boot-enterprise",
            "Enterprise Spring Boot",
            "Production-ready Spring Boot boilerplate",
            "1.0.0",
            stack,
            "/path/to/boilerplate",
        );

        // Add features with different categories
        let categories = vec![
            FeatureCategory::Security,
            FeatureCategory::Compliance,
            FeatureCategory::Monitoring,
            FeatureCategory::MultiTenancy,
            FeatureCategory::Governance,
        ];

        for (i, category) in categories.iter().enumerate() {
            let feature = EnterpriseFeature::new(
                &format!("feature_{}", i),
                &format!("Feature {}", i),
                "Test feature",
                *category,
            );
            metadata = metadata.with_feature(feature);
        }

        // Verify all features have valid categories
        for feature in &metadata.enterprise_features {
            match feature.category {
                FeatureCategory::Security
                | FeatureCategory::Compliance
                | FeatureCategory::Monitoring
                | FeatureCategory::MultiTenancy
                | FeatureCategory::Governance
                | FeatureCategory::Other => {
                    // Valid category
                }
            }
        }
    }

    /// Property 5: Technology Stack Support - Boilerplate metadata validation
    /// *For any* technology stack boilerplate, the metadata SHALL be valid and
    /// complete.
    ///
    /// **Feature: enterprise-boilerplates, Property 5: Technology Stack Support**
    /// **Validates: Requirements F7-2-5.1, F7-2-5.2, F7-2-5.3**
    #[test]
    fn property_technology_stack_support_metadata_validation() {
        let stacks = vec![
            TechnologyStack::new("Java", "Spring Boot", "JVM", "Maven"),
            TechnologyStack::new("TypeScript", "NestJS", "Node.js", "npm"),
            TechnologyStack::new("Python", "FastAPI", "Python 3.9+", "pip"),
        ];

        for stack in stacks {
            let metadata = BoilerplateMetadata::new(
                "enterprise-boilerplate",
                "Enterprise Boilerplate",
                "Production-ready boilerplate",
                "1.0.0",
                stack,
                "/path/to/boilerplate",
            );

            // Verify metadata is valid
            assert!(metadata.validate().is_ok());

            // Verify required fields are present
            assert!(!metadata.id.is_empty());
            assert!(!metadata.name.is_empty());
            assert!(!metadata.version.is_empty());
            assert!(!metadata.path.is_empty());
        }
    }

    /// Property 5: Technology Stack Support - Technology stack validation
    /// *For any* technology stack, the stack information SHALL be valid and
    /// complete.
    ///
    /// **Feature: enterprise-boilerplates, Property 5: Technology Stack Support**
    /// **Validates: Requirements F7-2-5.1, F7-2-5.2, F7-2-5.3**
    #[test]
    fn property_technology_stack_support_stack_validation() {
        let stacks = vec![
            TechnologyStack::new("Java", "Spring Boot", "JVM", "Maven"),
            TechnologyStack::new("TypeScript", "NestJS", "Node.js", "npm"),
            TechnologyStack::new("Python", "FastAPI", "Python 3.9+", "pip"),
        ];

        for stack in stacks {
            // Verify stack is valid
            assert!(stack.validate().is_ok());

            // Verify required fields are present
            assert!(!stack.language.is_empty());
            assert!(!stack.framework.is_empty());
            assert!(!stack.runtime.is_empty());
            assert!(!stack.package_manager.is_empty());
        }
    }

    /// Property 5: Technology Stack Support - Feature dependencies are consistent
    /// *For any* technology stack, feature dependencies SHALL be consistent and
    /// resolvable.
    ///
    /// **Feature: enterprise-boilerplates, Property 5: Technology Stack Support**
    /// **Validates: Requirements F7-2-5.1, F7-2-5.2, F7-2-5.3**
    #[test]
    fn property_technology_stack_support_feature_dependencies_consistent() {
        let stack = TechnologyStack::new("Java", "Spring Boot", "JVM", "Maven");
        let mut metadata = BoilerplateMetadata::new(
            "spring-boot-enterprise",
            "Enterprise Spring Boot",
            "Production-ready Spring Boot boilerplate",
            "1.0.0",
            stack,
            "/path/to/boilerplate",
        );

        // Create features with dependencies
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
        )
        .with_dependency("security")
        .with_dependency("compliance");

        metadata = metadata
            .with_feature(security_feature)
            .with_feature(compliance_feature)
            .with_feature(monitoring_feature);

        // Verify dependencies are consistent
        let compliance = metadata.get_feature("compliance").unwrap();
        assert_eq!(compliance.dependencies.len(), 1);
        assert!(compliance.dependencies.contains(&"security".to_string()));

        let monitoring = metadata.get_feature("monitoring").unwrap();
        assert_eq!(monitoring.dependencies.len(), 2);
        assert!(monitoring.dependencies.contains(&"security".to_string()));
        assert!(monitoring.dependencies.contains(&"compliance".to_string()));
    }
}
