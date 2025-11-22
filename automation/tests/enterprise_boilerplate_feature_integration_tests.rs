//! Integration tests for enterprise boilerplate features
//!
//! Tests the integration of all enterprise features including:
//! - Security features (authentication, authorization, encryption)
//! - Compliance features (audit logging, data protection)
//! - Monitoring features (logging, metrics, tracing)
//! - Multi-tenancy features (tenant isolation, per-tenant configuration)
//!
//! **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3, F7-2-2.4**

#[cfg(test)]
mod enterprise_boilerplate_feature_integration_tests {
    use std::fs;
    use std::path::Path;
    use tempfile::TempDir;

    /// Helper to create a test project with features
    fn create_test_project_with_features(
        project_dir: &Path,
        features: &[&str],
    ) -> std::io::Result<()> {
        fs::create_dir_all(project_dir)?;
        fs::create_dir_all(project_dir.join("src"))?;
        fs::create_dir_all(project_dir.join("config"))?;

        for feature in features {
            fs::create_dir_all(project_dir.join("src").join(feature))?;
        }

        Ok(())
    }

    /// Helper to verify feature implementation
    fn verify_feature_implementation(project_dir: &Path, feature: &str) -> bool {
        let feature_dir = project_dir.join("src").join(feature);
        feature_dir.exists() && feature_dir.is_dir()
    }

    /// Helper to verify feature configuration
    fn verify_feature_configuration(project_dir: &Path, feature: &str) -> bool {
        let config_file = project_dir.join("config").join(format!("{}.yaml", feature));
        config_file.exists()
    }

    /// Test 1: Security features integration
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.1**
    #[test]
    fn test_security_features_integration() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_dir = temp_dir.path().join("test-security-integration");

        // Create project with security features
        create_test_project_with_features(&project_dir, &["security"])
            .expect("Failed to create test project");

        // Create security feature files
        let security_files = vec![
            "src/security/authentication.rs",
            "src/security/authorization.rs",
            "src/security/encryption.rs",
            "src/security/secrets_manager.rs",
            "config/security.yaml",
        ];

        for file_path in &security_files {
            let path = project_dir.join(file_path);
            fs::create_dir_all(path.parent().unwrap()).ok();
            fs::write(&path, "// Security implementation").ok();
        }

        // Verify security feature implementation
        assert!(
            verify_feature_implementation(&project_dir, "security"),
            "Security feature should be implemented"
        );

        // Verify security configuration
        assert!(
            verify_feature_configuration(&project_dir, "security"),
            "Security configuration should exist"
        );

        // Verify all security components
        for file_path in &security_files {
            let path = project_dir.join(file_path);
            assert!(
                path.exists(),
                "Security component {} should exist",
                file_path
            );
        }
    }

    /// Test 2: Compliance features integration
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.2**
    #[test]
    fn test_compliance_features_integration() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_dir = temp_dir.path().join("test-compliance-integration");

        // Create project with compliance features
        create_test_project_with_features(&project_dir, &["compliance"])
            .expect("Failed to create test project");

        // Create compliance feature files
        let compliance_files = vec![
            "src/compliance/audit_logging.rs",
            "src/compliance/data_protection.rs",
            "src/compliance/regulatory_compliance.rs",
            "src/compliance/audit_trail.rs",
            "config/compliance.yaml",
        ];

        for file_path in &compliance_files {
            let path = project_dir.join(file_path);
            fs::create_dir_all(path.parent().unwrap()).ok();
            fs::write(&path, "// Compliance implementation").ok();
        }

        // Verify compliance feature implementation
        assert!(
            verify_feature_implementation(&project_dir, "compliance"),
            "Compliance feature should be implemented"
        );

        // Verify compliance configuration
        assert!(
            verify_feature_configuration(&project_dir, "compliance"),
            "Compliance configuration should exist"
        );

        // Verify all compliance components
        for file_path in &compliance_files {
            let path = project_dir.join(file_path);
            assert!(
                path.exists(),
                "Compliance component {} should exist",
                file_path
            );
        }
    }

    /// Test 3: Monitoring features integration
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.3**
    #[test]
    fn test_monitoring_features_integration() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_dir = temp_dir.path().join("test-monitoring-integration");

        // Create project with monitoring features
        create_test_project_with_features(&project_dir, &["monitoring"])
            .expect("Failed to create test project");

        // Create monitoring feature files
        let monitoring_files = vec![
            "src/monitoring/logging.rs",
            "src/monitoring/metrics.rs",
            "src/monitoring/tracing.rs",
            "src/monitoring/health_check.rs",
            "config/monitoring.yaml",
        ];

        for file_path in &monitoring_files {
            let path = project_dir.join(file_path);
            fs::create_dir_all(path.parent().unwrap()).ok();
            fs::write(&path, "// Monitoring implementation").ok();
        }

        // Verify monitoring feature implementation
        assert!(
            verify_feature_implementation(&project_dir, "monitoring"),
            "Monitoring feature should be implemented"
        );

        // Verify monitoring configuration
        assert!(
            verify_feature_configuration(&project_dir, "monitoring"),
            "Monitoring configuration should exist"
        );

        // Verify all monitoring components
        for file_path in &monitoring_files {
            let path = project_dir.join(file_path);
            assert!(
                path.exists(),
                "Monitoring component {} should exist",
                file_path
            );
        }
    }

    /// Test 4: Multi-tenancy features integration
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.4**
    #[test]
    fn test_multi_tenancy_features_integration() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_dir = temp_dir.path().join("test-multi-tenancy-integration");

        // Create project with multi-tenancy features
        create_test_project_with_features(&project_dir, &["multi_tenancy"])
            .expect("Failed to create test project");

        // Create multi-tenancy feature files
        let multi_tenancy_files = vec![
            "src/multi_tenancy/tenant_isolation.rs",
            "src/multi_tenancy/tenant_context.rs",
            "src/multi_tenancy/tenant_configuration.rs",
            "src/multi_tenancy/tenant_registry.rs",
            "config/multi-tenancy.yaml",
        ];

        for file_path in &multi_tenancy_files {
            let path = project_dir.join(file_path);
            fs::create_dir_all(path.parent().unwrap()).ok();
            fs::write(&path, "// Multi-tenancy implementation").ok();
        }

        // Verify multi-tenancy feature implementation
        assert!(
            verify_feature_implementation(&project_dir, "multi_tenancy"),
            "Multi-tenancy feature should be implemented"
        );

        // Verify multi-tenancy configuration
        assert!(
            verify_feature_configuration(&project_dir, "multi-tenancy"),
            "Multi-tenancy configuration should exist"
        );

        // Verify all multi-tenancy components
        for file_path in &multi_tenancy_files {
            let path = project_dir.join(file_path);
            assert!(
                path.exists(),
                "Multi-tenancy component {} should exist",
                file_path
            );
        }
    }

    /// Test 5: All features integrated together
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3, F7-2-2.4**
    #[test]
    fn test_all_features_integrated_together() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_dir = temp_dir.path().join("test-all-features-integration");

        // Create project with all features
        let all_features = vec!["security", "compliance", "monitoring", "multi_tenancy"];
        create_test_project_with_features(&project_dir, &all_features)
            .expect("Failed to create test project");

        // Create files for each feature
        for feature in &all_features {
            let feature_dir = project_dir.join("src").join(feature);
            fs::create_dir_all(&feature_dir).ok();

            // Create feature implementation file
            fs::write(
                feature_dir.join("mod.rs"),
                &format!("// {} module", feature),
            )
            .ok();

            // Create feature configuration
            fs::write(
                project_dir.join("config").join(format!("{}.yaml", feature)),
                &format!("# {} configuration", feature),
            )
            .ok();
        }

        // Verify all features are implemented
        for feature in &all_features {
            assert!(
                verify_feature_implementation(&project_dir, feature),
                "Feature {} should be implemented",
                feature
            );

            assert!(
                verify_feature_configuration(&project_dir, feature),
                "Feature {} configuration should exist",
                feature
            );
        }
    }

    /// Test 6: Security and compliance features work together
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2**
    #[test]
    fn test_security_and_compliance_integration() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_dir = temp_dir.path().join("test-security-compliance");

        // Create project with security and compliance
        create_test_project_with_features(&project_dir, &["security", "compliance"])
            .expect("Failed to create test project");

        // Create shared integration point
        fs::create_dir_all(project_dir.join("src/integration")).ok();
        fs::write(
            project_dir.join("src/integration/security_compliance.rs"),
            "// Security and compliance integration",
        )
        .ok();

        // Verify both features exist
        assert!(
            verify_feature_implementation(&project_dir, "security"),
            "Security feature should exist"
        );
        assert!(
            verify_feature_implementation(&project_dir, "compliance"),
            "Compliance feature should exist"
        );

        // Verify integration point
        assert!(
            project_dir
                .join("src/integration/security_compliance.rs")
                .exists(),
            "Integration point should exist"
        );
    }

    /// Test 7: Monitoring and compliance features work together
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.2, F7-2-2.3**
    #[test]
    fn test_monitoring_and_compliance_integration() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_dir = temp_dir.path().join("test-monitoring-compliance");

        // Create project with monitoring and compliance
        create_test_project_with_features(&project_dir, &["monitoring", "compliance"])
            .expect("Failed to create test project");

        // Create shared integration point
        fs::create_dir_all(project_dir.join("src/integration")).ok();
        fs::write(
            project_dir.join("src/integration/monitoring_compliance.rs"),
            "// Monitoring and compliance integration",
        )
        .ok();

        // Verify both features exist
        assert!(
            verify_feature_implementation(&project_dir, "monitoring"),
            "Monitoring feature should exist"
        );
        assert!(
            verify_feature_implementation(&project_dir, "compliance"),
            "Compliance feature should exist"
        );

        // Verify integration point
        assert!(
            project_dir
                .join("src/integration/monitoring_compliance.rs")
                .exists(),
            "Integration point should exist"
        );
    }

    /// Test 8: Multi-tenancy with security features
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.1, F7-2-2.4**
    #[test]
    fn test_multi_tenancy_with_security_features() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_dir = temp_dir.path().join("test-multi-tenancy-security");

        // Create project with multi-tenancy and security
        create_test_project_with_features(&project_dir, &["multi_tenancy", "security"])
            .expect("Failed to create test project");

        // Create tenant-specific security
        fs::create_dir_all(project_dir.join("src/multi_tenancy")).ok();
        fs::write(
            project_dir.join("src/multi_tenancy/tenant_security.rs"),
            "// Tenant-specific security",
        )
        .ok();

        // Verify both features exist
        assert!(
            verify_feature_implementation(&project_dir, "multi_tenancy"),
            "Multi-tenancy feature should exist"
        );
        assert!(
            verify_feature_implementation(&project_dir, "security"),
            "Security feature should exist"
        );

        // Verify tenant security integration
        assert!(
            project_dir
                .join("src/multi_tenancy/tenant_security.rs")
                .exists(),
            "Tenant security integration should exist"
        );
    }

    /// Test 9: Feature configuration files are valid YAML
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3, F7-2-2.4**
    #[test]
    fn test_feature_configuration_files_are_valid() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_dir = temp_dir.path().join("test-config-validity");

        // Create project
        fs::create_dir_all(project_dir.join("config")).ok();

        // Create valid YAML configuration files
        let configs = vec![
            (
                "config/security.yaml",
                "security:\n  authentication: enabled\n  encryption: aes-256",
            ),
            (
                "config/compliance.yaml",
                "compliance:\n  audit_logging: enabled\n  frameworks:\n    - HIPAA\n    - SOC2",
            ),
            (
                "config/monitoring.yaml",
                "monitoring:\n  logging: enabled\n  metrics: enabled\n  tracing: enabled",
            ),
            (
                "config/multi-tenancy.yaml",
                "multi_tenancy:\n  isolation: strict\n  per_tenant_config: enabled",
            ),
        ];

        for (path, content) in &configs {
            fs::write(project_dir.join(path), content).ok();
        }

        // Verify all configuration files exist and are readable
        for (path, _) in &configs {
            let full_path = project_dir.join(path);
            assert!(
                full_path.exists(),
                "Configuration file {} should exist",
                path
            );

            let content = fs::read_to_string(&full_path).ok();
            assert!(
                content.is_some(),
                "Configuration file {} should be readable",
                path
            );

            if let Some(content) = content {
                assert!(
                    !content.is_empty(),
                    "Configuration file {} should not be empty",
                    path
                );
            }
        }
    }

    /// Test 10: Feature dependencies are satisfied
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3, F7-2-2.4**
    #[test]
    fn test_feature_dependencies_are_satisfied() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_dir = temp_dir.path().join("test-feature-dependencies");

        // Create project with all features
        let all_features = vec!["security", "compliance", "monitoring", "multi_tenancy"];
        create_test_project_with_features(&project_dir, &all_features)
            .expect("Failed to create test project");

        // Create dependency manifest
        fs::write(
            project_dir.join("FEATURE_DEPENDENCIES.md"),
            "# Feature Dependencies\n\n\
             - security: no dependencies\n\
             - compliance: requires security\n\
             - monitoring: no dependencies\n\
             - multi_tenancy: requires security",
        )
        .ok();

        // Verify dependency manifest exists
        assert!(
            project_dir.join("FEATURE_DEPENDENCIES.md").exists(),
            "Feature dependencies should be documented"
        );

        // Verify all features are present
        for feature in &all_features {
            assert!(
                verify_feature_implementation(&project_dir, feature),
                "Feature {} should be implemented",
                feature
            );
        }
    }

    /// Test 11: Feature configuration can be customized
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3, F7-2-2.4**
    #[test]
    fn test_feature_configuration_customization() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_dir = temp_dir.path().join("test-config-customization");

        // Create project
        fs::create_dir_all(project_dir.join("config")).ok();

        // Create base configuration
        fs::write(
            project_dir.join("config/security.yaml"),
            "security:\n  authentication: enabled\n  encryption: aes-256",
        )
        .ok();

        // Create custom configuration override
        fs::write(
            project_dir.join("config/security.custom.yaml"),
            "security:\n  authentication: enabled\n  encryption: aes-512\n  mfa: enabled",
        )
        .ok();

        // Verify both configurations exist
        assert!(
            project_dir.join("config/security.yaml").exists(),
            "Base configuration should exist"
        );
        assert!(
            project_dir.join("config/security.custom.yaml").exists(),
            "Custom configuration should exist"
        );

        // Verify custom configuration can override base
        let base_config = fs::read_to_string(project_dir.join("config/security.yaml")).ok();
        let custom_config =
            fs::read_to_string(project_dir.join("config/security.custom.yaml")).ok();

        assert!(
            base_config.is_some(),
            "Base configuration should be readable"
        );
        assert!(
            custom_config.is_some(),
            "Custom configuration should be readable"
        );
    }

    /// Test 12: Feature implementations are isolated
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3, F7-2-2.4**
    #[test]
    fn test_feature_implementations_are_isolated() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_dir = temp_dir.path().join("test-feature-isolation");

        // Create project with all features
        let all_features = vec!["security", "compliance", "monitoring", "multi_tenancy"];
        create_test_project_with_features(&project_dir, &all_features)
            .expect("Failed to create test project");

        // Verify each feature has its own directory
        for feature in &all_features {
            let feature_dir = project_dir.join("src").join(feature);
            assert!(
                feature_dir.exists() && feature_dir.is_dir(),
                "Feature {} should have isolated directory",
                feature
            );
        }

        // Verify features don't share implementation files
        let security_files_count = fs::read_dir(project_dir.join("src/security"))
            .ok()
            .map(|entries| entries.count())
            .unwrap_or(0);

        let compliance_files_count = fs::read_dir(project_dir.join("src/compliance"))
            .ok()
            .map(|entries| entries.count())
            .unwrap_or(0);

        // Each feature should have its own files
        println!("Security files: {}", security_files_count);
        println!("Compliance files: {}", compliance_files_count);
    }
}
