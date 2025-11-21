//! Property-based tests for boilerplate management
//!
//! These tests verify correctness properties that should hold across all valid inputs.

#[cfg(test)]
mod tests {
    use crate::boilerplate_management::{
        BoilerplateGenerationConfig, BoilerplateManagementService, BoilerplateMetadata,
        EnterpriseFeature, TechnologyStack,
    };
    use proptest::prelude::*;
    use std::collections::HashMap;

    /// Strategy for generating valid boilerplate IDs
    fn boilerplate_id_strategy() -> impl Strategy<Value = String> {
        r"[a-z0-9]([a-z0-9-]{0,30}[a-z0-9])?"
            .prop_map(|s| format!("boilerplate-{}", s))
    }

    /// Strategy for generating valid project names
    fn project_name_strategy() -> impl Strategy<Value = String> {
        r"[a-z0-9]([a-z0-9-]{0,30}[a-z0-9])?"
            .prop_map(|s| format!("project-{}", s))
    }

    /// Strategy for generating feature names
    fn feature_name_strategy() -> impl Strategy<Value = String> {
        prop_oneof![
            Just("security".to_string()),
            Just("compliance".to_string()),
            Just("monitoring".to_string()),
            Just("multi-tenancy".to_string()),
        ]
    }

    /// Strategy for generating enterprise features
    fn enterprise_feature_strategy() -> impl Strategy<Value = EnterpriseFeature> {
        (feature_name_strategy(), 0..3u32)
            .prop_map(|(name, _seed)| EnterpriseFeature {
                name: name.clone(),
                description: format!("Feature: {}", name),
                enabled_by_default: true,
                dependencies: vec![],
                config: HashMap::new(),
            })
    }

    /// Strategy for generating boilerplate metadata
    fn boilerplate_metadata_strategy() -> impl Strategy<Value = BoilerplateMetadata> {
        (
            boilerplate_id_strategy(),
            r"[A-Z][a-z]{2,20}",
            prop::collection::vec(enterprise_feature_strategy(), 1..4),
        )
            .prop_map(|(id, name, features)| BoilerplateMetadata {
                id: id.clone(),
                name: format!("Boilerplate {}", name),
                description: "Test boilerplate".to_string(),
                version: "1.0.0".to_string(),
                technology_stack: TechnologyStack {
                    language: "Rust".to_string(),
                    framework: "Axum".to_string(),
                    runtime: "Tokio".to_string(),
                    package_manager: "Cargo".to_string(),
                },
                included_features: features.iter().map(|f| f.name.clone()).collect(),
                enterprise_features: features,
                documentation_url: "https://example.com/docs".to_string(),
                path: "/path/to/boilerplate".to_string(),
            })
    }

    /// Property 2: Feature Consistency
    ///
    /// For any enterprise boilerplate and set of enabled features, the same features
    /// SHALL be injected consistently across all generated projects using that boilerplate.
    ///
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    proptest! {
        #[test]
        fn prop_feature_consistency(
            boilerplate in boilerplate_metadata_strategy(),
            project_name1 in project_name_strategy(),
            project_name2 in project_name_strategy(),
        ) {
            // Skip if project names are identical (we need different projects)
            prop_assume!(project_name1 != project_name2);

            let mut service = BoilerplateManagementService::new();
            let boilerplate_id = boilerplate.id.clone();
            let enabled_features: Vec<String> = boilerplate
                .enterprise_features
                .iter()
                .map(|f| f.name.clone())
                .collect();

            // Register the boilerplate
            service.register_boilerplate(boilerplate).unwrap();

            // Generate first project
            let config1 = BoilerplateGenerationConfig {
                boilerplate_id: boilerplate_id.clone(),
                project_name: project_name1,
                enabled_features: enabled_features.clone(),
                custom_config: HashMap::new(),
            };
            let project1 = service.generate_project(config1).unwrap();

            // Generate second project with same boilerplate and features
            let config2 = BoilerplateGenerationConfig {
                boilerplate_id: boilerplate_id.clone(),
                project_name: project_name2,
                enabled_features: enabled_features.clone(),
                custom_config: HashMap::new(),
            };
            let project2 = service.generate_project(config2).unwrap();

            // Verify that both projects have the same applied standards
            prop_assert_eq!(
                project1.applied_standards.len(),
                project2.applied_standards.len(),
                "Applied standards count should be identical"
            );

            // Verify that both projects have the same configuration files
            prop_assert_eq!(
                project1.configuration_files.len(),
                project2.configuration_files.len(),
                "Configuration files count should be identical"
            );

            // Verify that configuration file paths are identical
            let paths1: Vec<_> = project1
                .configuration_files
                .iter()
                .map(|f| f.path.clone())
                .collect();
            let paths2: Vec<_> = project2
                .configuration_files
                .iter()
                .map(|f| f.path.clone())
                .collect();

            prop_assert_eq!(
                paths1, paths2,
                "Configuration file paths should be identical across projects"
            );

            // Verify that both projects have the same compliance status
            match (&project1.compliance_status, &project2.compliance_status) {
                (
                    crate::boilerplate_management::ComplianceStatus::Compliant,
                    crate::boilerplate_management::ComplianceStatus::Compliant,
                ) => {
                    // Both compliant - good
                }
                (
                    crate::boilerplate_management::ComplianceStatus::Violations(v1),
                    crate::boilerplate_management::ComplianceStatus::Violations(v2),
                ) => {
                    prop_assert_eq!(
                        v1.len(),
                        v2.len(),
                        "Violation count should be identical"
                    );
                }
                _ => {
                    prop_assert!(
                        false,
                        "Compliance status should be identical across projects"
                    );
                }
            }
        }
    }

    /// Property: Boilerplate Registry Consistency
    ///
    /// For any boilerplate registered in the registry, retrieving it should return
    /// identical metadata to what was registered.
    ///
    /// **Validates: Requirements F7-2-1.1**
    proptest! {
        #[test]
        fn prop_registry_consistency(boilerplate in boilerplate_metadata_strategy()) {
            let mut service = BoilerplateManagementService::new();
            let boilerplate_id = boilerplate.id.clone();
            let original_name = boilerplate.name.clone();
            let original_features_count = boilerplate.enterprise_features.len();

            // Register the boilerplate
            service.register_boilerplate(boilerplate).unwrap();

            // Retrieve the boilerplate
            let retrieved = service.get_boilerplate(&boilerplate_id).unwrap();

            // Verify that retrieved metadata matches original
            prop_assert_eq!(
                retrieved.id, boilerplate_id,
                "Boilerplate ID should match"
            );
            prop_assert_eq!(
                retrieved.name, original_name,
                "Boilerplate name should match"
            );
            prop_assert_eq!(
                retrieved.enterprise_features.len(),
                original_features_count,
                "Enterprise features count should match"
            );
        }
    }

    /// Property: Feature Injection Idempotence
    ///
    /// For any boilerplate, generating a project multiple times with the same
    /// configuration should produce identical results.
    ///
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    proptest! {
        #[test]
        fn prop_feature_injection_idempotence(
            boilerplate in boilerplate_metadata_strategy(),
            project_name in project_name_strategy(),
        ) {
            let mut service = BoilerplateManagementService::new();
            let boilerplate_id = boilerplate.id.clone();
            let enabled_features: Vec<String> = boilerplate
                .enterprise_features
                .iter()
                .map(|f| f.name.clone())
                .collect();

            // Register the boilerplate
            service.register_boilerplate(boilerplate).unwrap();

            // Generate project first time
            let config1 = BoilerplateGenerationConfig {
                boilerplate_id: boilerplate_id.clone(),
                project_name: project_name.clone(),
                enabled_features: enabled_features.clone(),
                custom_config: HashMap::new(),
            };
            let project1 = service.generate_project(config1).unwrap();

            // Generate project second time with identical config
            let config2 = BoilerplateGenerationConfig {
                boilerplate_id: boilerplate_id.clone(),
                project_name: project_name.clone(),
                enabled_features: enabled_features.clone(),
                custom_config: HashMap::new(),
            };
            let project2 = service.generate_project(config2).unwrap();

            // Verify that both generations produce identical results
            prop_assert_eq!(
                project1.applied_standards, project2.applied_standards,
                "Applied standards should be identical"
            );
            prop_assert_eq!(
                project1.configuration_files.len(),
                project2.configuration_files.len(),
                "Configuration files count should be identical"
            );
        }
    }
}
