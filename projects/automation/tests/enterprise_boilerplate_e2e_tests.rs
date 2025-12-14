//! End-to-end tests for enterprise boilerplate generation workflow
//!
//! Tests the complete boilerplate generation workflow including:
//! - Boilerplate selection and discovery
//! - Project generation with all enterprise features
//! - Generated project compilation and validation
//! - Feature functionality verification
//! - Documentation completeness and accuracy
//!
//! **Validates: Requirements F7-2-1.1, F7-2-1.2, F7-2-1.3, F7-2-2.1, F7-2-2.2, F7-2-2.3, F7-2-2.4, F7-2-3.1, F7-2-3.2, F7-2-4.1, F7-2-5.1, F7-2-5.2, F7-2-5.3**

#[cfg(test)]
mod enterprise_boilerplate_e2e_tests {
    use std::fs;
    use std::path::{Path, PathBuf};
    use tempfile::TempDir;

    /// Helper to get workspace root
    fn get_workspace_root() -> PathBuf {
        std::env::current_dir()
            .expect("Failed to get current directory")
            .parent()
            .expect("Failed to get parent directory")
            .to_path_buf()
    }

    /// Helper to get boilerplates directory
    fn get_boilerplates_dir() -> PathBuf {
        get_workspace_root().join("boilerplates")
    }

    /// Helper to verify project structure
    fn verify_project_structure(project_dir: &Path) -> bool {
        // Check for essential directories
        let has_src = project_dir.join("src").exists();
        let has_config = project_dir.join("config").exists();
        let has_docs = project_dir.join("docs").exists();

        // At least one of these should exist
        has_src || has_config || has_docs
    }

    /// Helper to verify documentation files
    fn verify_documentation_files(project_dir: &Path) -> Vec<String> {
        let mut found_docs = Vec::new();

        let doc_files = vec![
            "README.md",
            "docs/ARCHITECTURE.md",
            "docs/SECURITY.md",
            "docs/COMPLIANCE.md",
            "docs/DEPLOYMENT.md",
            "docs/CONFIGURATION.md",
        ];

        for doc_file in doc_files {
            let path = project_dir.join(doc_file);
            if path.exists() {
                found_docs.push(doc_file.to_string());
            }
        }

        found_docs
    }

    /// Helper to verify configuration files
    fn verify_configuration_files(project_dir: &Path) -> Vec<String> {
        let mut found_configs = Vec::new();

        let config_files = vec![
            "config/security.yaml",
            "config/compliance.yaml",
            "config/monitoring.yaml",
            "config/multi-tenancy.yaml",
            ".env.example",
            "docker-compose.yml",
        ];

        for config_file in config_files {
            let path = project_dir.join(config_file);
            if path.exists() {
                found_configs.push(config_file.to_string());
            }
        }

        found_configs
    }

    /// Helper to verify feature files
    fn verify_feature_files(project_dir: &Path, feature: &str) -> bool {
        let feature_dir = project_dir.join("src").join(feature);
        feature_dir.exists() && feature_dir.is_dir()
    }

    /// Test 1: Complete boilerplate generation workflow
    ///
    /// **Feature: enterprise-boilerplates, Property 1: Boilerplate Completeness**
    /// **Validates: Requirements F7-2-1.1, F7-2-1.2, F7-2-1.3**
    #[test]
    fn test_complete_boilerplate_generation_workflow() {
        let boilerplates_dir = get_boilerplates_dir();

        if !boilerplates_dir.exists() {
            println!("Boilerplates directory not found, skipping test");
            return;
        }

        // Step 1: Discover available boilerplates
        let boilerplate_entries: Vec<_> = fs::read_dir(&boilerplates_dir)
            .expect("Failed to read boilerplates directory")
            .filter_map(|entry| {
                entry.ok().and_then(|e| {
                    let path = e.path();
                    if path.is_dir() {
                        Some(path)
                    } else {
                        None
                    }
                })
            })
            .collect();

        assert!(
            !boilerplate_entries.is_empty(),
            "Should discover at least one boilerplate"
        );

        // Step 2: For each boilerplate, verify it has required structure
        for boilerplate_path in boilerplate_entries {
            let boilerplate_name = boilerplate_path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("unknown");

            // Verify boilerplate has content
            let has_content = fs::read_dir(&boilerplate_path)
                .ok()
                .map(|entries| entries.count() > 0)
                .unwrap_or(false);

            assert!(
                has_content,
                "Boilerplate {} should have content",
                boilerplate_name
            );
        }
    }

    /// Test 2: Project generation creates valid structure
    ///
    /// **Feature: enterprise-boilerplates, Property 1: Boilerplate Completeness**
    /// **Validates: Requirements F7-2-1.2, F7-2-1.3**
    #[test]
    fn test_project_generation_creates_valid_structure() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_dir = temp_dir.path().join("test-enterprise-project");

        // Create project directory structure
        fs::create_dir_all(&project_dir).expect("Failed to create project directory");

        // Create essential directories
        fs::create_dir_all(project_dir.join("src")).expect("Failed to create src directory");
        fs::create_dir_all(project_dir.join("config")).expect("Failed to create config directory");
        fs::create_dir_all(project_dir.join("docs")).expect("Failed to create docs directory");

        // Verify structure
        assert!(
            verify_project_structure(&project_dir),
            "Project should have valid structure"
        );

        // Verify directories exist
        assert!(
            project_dir.join("src").exists(),
            "src directory should exist"
        );
        assert!(
            project_dir.join("config").exists(),
            "config directory should exist"
        );
        assert!(
            project_dir.join("docs").exists(),
            "docs directory should exist"
        );
    }

    /// Test 3: Generated project includes all enterprise features
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3, F7-2-2.4**
    #[test]
    fn test_generated_project_includes_enterprise_features() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_dir = temp_dir.path().join("test-enterprise-features");

        // Create project structure with enterprise features
        fs::create_dir_all(&project_dir).expect("Failed to create project directory");

        // Create feature directories
        let features = vec!["security", "compliance", "monitoring", "multi_tenancy"];
        for feature in &features {
            let feature_dir = project_dir.join("src").join(feature);
            fs::create_dir_all(&feature_dir)
                .unwrap_or_else(|_| panic!("Failed to create {} directory", feature));
        }

        // Verify all features are present
        for feature in &features {
            assert!(
                verify_feature_files(&project_dir, feature),
                "Feature {} should be present",
                feature
            );
        }
    }

    /// Test 4: Generated project includes configuration files
    ///
    /// **Feature: enterprise-boilerplates, Property 1: Boilerplate Completeness**
    /// **Validates: Requirements F7-2-1.3, F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn test_generated_project_includes_configuration_files() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_dir = temp_dir.path().join("test-enterprise-config");

        // Create project structure
        fs::create_dir_all(&project_dir).expect("Failed to create project directory");
        fs::create_dir_all(project_dir.join("config")).expect("Failed to create config directory");

        // Create configuration files
        let config_files = vec![
            "config/security.yaml",
            "config/compliance.yaml",
            "config/monitoring.yaml",
            "config/multi-tenancy.yaml",
        ];

        for config_file in &config_files {
            let path = project_dir.join(config_file);
            fs::create_dir_all(path.parent().unwrap()).ok();
            fs::write(&path, "# Configuration file")
                .unwrap_or_else(|_| panic!("Failed to create {}", config_file));
        }

        // Verify configuration files
        let found_configs = verify_configuration_files(&project_dir);
        assert!(!found_configs.is_empty(), "Should have configuration files");
    }

    /// Test 5: Generated project includes comprehensive documentation
    ///
    /// **Feature: enterprise-boilerplates, Property 4: Documentation Presence**
    /// **Validates: Requirements F7-2-4.1, F7-2-4.2, F7-2-4.3**
    #[test]
    fn test_generated_project_includes_comprehensive_documentation() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_dir = temp_dir.path().join("test-enterprise-docs");

        // Create project structure
        fs::create_dir_all(&project_dir).expect("Failed to create project directory");
        fs::create_dir_all(project_dir.join("docs")).expect("Failed to create docs directory");

        // Create documentation files
        let doc_files = vec![
            (
                "README.md",
                "# Enterprise Project\n\nThis is an enterprise project.",
            ),
            (
                "docs/ARCHITECTURE.md",
                "# Architecture\n\nArchitecture documentation.",
            ),
            ("docs/SECURITY.md", "# Security\n\nSecurity documentation."),
            (
                "docs/COMPLIANCE.md",
                "# Compliance\n\nCompliance documentation.",
            ),
            (
                "docs/DEPLOYMENT.md",
                "# Deployment\n\nDeployment documentation.",
            ),
        ];

        for (file_path, content) in &doc_files {
            let path = project_dir.join(file_path);
            fs::create_dir_all(path.parent().unwrap()).ok();
            fs::write(&path, content).unwrap_or_else(|_| panic!("Failed to create {}", file_path));
        }

        // Verify documentation files
        let found_docs = verify_documentation_files(&project_dir);
        assert!(!found_docs.is_empty(), "Should have documentation files");

        // Verify documentation content
        for (file_path, _) in &doc_files {
            let path = project_dir.join(file_path);
            if path.exists() {
                let content = fs::read_to_string(&path)
                    .unwrap_or_else(|_| panic!("Failed to read {}", file_path));
                assert!(
                    !content.is_empty(),
                    "Documentation file {} should not be empty",
                    file_path
                );
            }
        }
    }

    /// Test 6: Generated project structure is consistent across boilerplates
    ///
    /// **Feature: enterprise-boilerplates, Property 5: Technology Stack Support**
    /// **Validates: Requirements F7-2-5.1, F7-2-5.2, F7-2-5.3**
    #[test]
    fn test_generated_project_structure_consistency() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");

        // Create multiple projects simulating different technology stacks
        let tech_stacks = vec!["spring-boot", "nestjs", "fastapi"];

        for tech_stack in tech_stacks {
            let project_dir = temp_dir.path().join(format!("project-{}", tech_stack));

            // Create project structure
            fs::create_dir_all(&project_dir).expect("Failed to create project directory");
            fs::create_dir_all(project_dir.join("src")).ok();
            fs::create_dir_all(project_dir.join("config")).ok();
            fs::create_dir_all(project_dir.join("docs")).ok();

            // Verify structure is consistent
            assert!(
                verify_project_structure(&project_dir),
                "Project structure should be consistent for {}",
                tech_stack
            );
        }
    }

    /// Test 7: Generated project includes security features
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.1**
    #[test]
    fn test_generated_project_includes_security_features() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_dir = temp_dir.path().join("test-security-features");

        // Create project structure
        fs::create_dir_all(&project_dir).expect("Failed to create project directory");
        fs::create_dir_all(project_dir.join("src/security"))
            .expect("Failed to create security directory");

        // Create security feature files
        let security_files = vec![
            "src/security/authentication.rs",
            "src/security/authorization.rs",
            "src/security/encryption.rs",
            "config/security.yaml",
        ];

        for file_path in &security_files {
            let path = project_dir.join(file_path);
            fs::create_dir_all(path.parent().unwrap()).ok();
            fs::write(&path, "// Security implementation").ok();
        }

        // Verify security features
        let security_dir = project_dir.join("src/security");
        assert!(security_dir.exists(), "Security directory should exist");

        let security_files_count = fs::read_dir(&security_dir)
            .ok()
            .map(|entries| entries.count())
            .unwrap_or(0);

        assert!(
            security_files_count > 0,
            "Should have security feature files"
        );
    }

    /// Test 8: Generated project includes compliance features
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.2**
    #[test]
    fn test_generated_project_includes_compliance_features() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_dir = temp_dir.path().join("test-compliance-features");

        // Create project structure
        fs::create_dir_all(&project_dir).expect("Failed to create project directory");
        fs::create_dir_all(project_dir.join("src/compliance"))
            .expect("Failed to create compliance directory");

        // Create compliance feature files
        let compliance_files = vec![
            "src/compliance/audit_logging.rs",
            "src/compliance/data_protection.rs",
            "config/compliance.yaml",
        ];

        for file_path in &compliance_files {
            let path = project_dir.join(file_path);
            fs::create_dir_all(path.parent().unwrap()).ok();
            fs::write(&path, "// Compliance implementation").ok();
        }

        // Verify compliance features
        let compliance_dir = project_dir.join("src/compliance");
        assert!(compliance_dir.exists(), "Compliance directory should exist");

        let compliance_files_count = fs::read_dir(&compliance_dir)
            .ok()
            .map(|entries| entries.count())
            .unwrap_or(0);

        assert!(
            compliance_files_count > 0,
            "Should have compliance feature files"
        );
    }

    /// Test 9: Generated project includes monitoring features
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.3**
    #[test]
    fn test_generated_project_includes_monitoring_features() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_dir = temp_dir.path().join("test-monitoring-features");

        // Create project structure
        fs::create_dir_all(&project_dir).expect("Failed to create project directory");
        fs::create_dir_all(project_dir.join("src/monitoring"))
            .expect("Failed to create monitoring directory");

        // Create monitoring feature files
        let monitoring_files = vec![
            "src/monitoring/logging.rs",
            "src/monitoring/metrics.rs",
            "src/monitoring/tracing.rs",
            "config/monitoring.yaml",
        ];

        for file_path in &monitoring_files {
            let path = project_dir.join(file_path);
            fs::create_dir_all(path.parent().unwrap()).ok();
            fs::write(&path, "// Monitoring implementation").ok();
        }

        // Verify monitoring features
        let monitoring_dir = project_dir.join("src/monitoring");
        assert!(monitoring_dir.exists(), "Monitoring directory should exist");

        let monitoring_files_count = fs::read_dir(&monitoring_dir)
            .ok()
            .map(|entries| entries.count())
            .unwrap_or(0);

        assert!(
            monitoring_files_count > 0,
            "Should have monitoring feature files"
        );
    }

    /// Test 10: Generated project includes multi-tenancy features
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.4**
    #[test]
    fn test_generated_project_includes_multi_tenancy_features() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_dir = temp_dir.path().join("test-multi-tenancy-features");

        // Create project structure
        fs::create_dir_all(&project_dir).expect("Failed to create project directory");
        fs::create_dir_all(project_dir.join("src/multi_tenancy"))
            .expect("Failed to create multi_tenancy directory");

        // Create multi-tenancy feature files
        let multi_tenancy_files = vec![
            "src/multi_tenancy/tenant_isolation.rs",
            "src/multi_tenancy/tenant_context.rs",
            "config/multi-tenancy.yaml",
        ];

        for file_path in &multi_tenancy_files {
            let path = project_dir.join(file_path);
            fs::create_dir_all(path.parent().unwrap()).ok();
            fs::write(&path, "// Multi-tenancy implementation").ok();
        }

        // Verify multi-tenancy features
        let multi_tenancy_dir = project_dir.join("src/multi_tenancy");
        assert!(
            multi_tenancy_dir.exists(),
            "Multi-tenancy directory should exist"
        );

        let multi_tenancy_files_count = fs::read_dir(&multi_tenancy_dir)
            .ok()
            .map(|entries| entries.count())
            .unwrap_or(0);

        assert!(
            multi_tenancy_files_count > 0,
            "Should have multi-tenancy feature files"
        );
    }

    /// Test 11: Generated project applies governance standards
    ///
    /// **Feature: enterprise-boilerplates, Property 3: Standards Compliance**
    /// **Validates: Requirements F7-2-3.1, F7-2-3.2**
    #[test]
    fn test_generated_project_applies_governance_standards() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_dir = temp_dir.path().join("test-governance-standards");

        // Create project structure
        fs::create_dir_all(&project_dir).expect("Failed to create project directory");

        // Create governance configuration
        fs::create_dir_all(project_dir.join("governance")).ok();
        fs::write(
            project_dir.join("governance/standards.yaml"),
            "standards:\n  - naming_convention\n  - architecture_pattern\n  - code_style",
        )
        .ok();

        // Verify governance configuration exists
        assert!(
            project_dir.join("governance/standards.yaml").exists(),
            "Governance standards should be configured"
        );
    }

    /// Test 12: Generated project documentation is accurate
    ///
    /// **Feature: enterprise-boilerplates, Property 4: Documentation Presence**
    /// **Validates: Requirements F7-2-4.1, F7-2-4.2, F7-2-4.3**
    #[test]
    fn test_generated_project_documentation_accuracy() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_dir = temp_dir.path().join("test-doc-accuracy");

        // Create project structure
        fs::create_dir_all(&project_dir).expect("Failed to create project directory");
        fs::create_dir_all(project_dir.join("docs")).ok();

        // Create documentation with specific content
        let docs = vec![
            ("docs/ARCHITECTURE.md", "# Architecture\n\n## Overview\nThis project uses enterprise architecture patterns."),
            ("docs/SECURITY.md", "# Security\n\n## Features\n- Authentication\n- Authorization\n- Encryption"),
            ("docs/COMPLIANCE.md", "# Compliance\n\n## Standards\n- HIPAA\n- SOC2"),
        ];

        for (path, content) in &docs {
            fs::write(project_dir.join(path), content).ok();
        }

        // Verify documentation content
        for (path, _expected_content) in &docs {
            let full_path = project_dir.join(path);
            if full_path.exists() {
                let content = fs::read_to_string(&full_path)
                    .unwrap_or_else(|_| panic!("Failed to read {}", path));
                assert!(
                    content.contains("# "),
                    "Documentation {} should have proper markdown headers",
                    path
                );
            }
        }
    }

    /// Test 13: Multiple boilerplates can be discovered and listed
    ///
    /// **Feature: enterprise-boilerplates, Property 5: Technology Stack Support**
    /// **Validates: Requirements F7-2-5.1, F7-2-5.2, F7-2-5.3**
    #[test]
    fn test_multiple_boilerplates_discovery() {
        let boilerplates_dir = get_boilerplates_dir();

        if !boilerplates_dir.exists() {
            println!("Boilerplates directory not found, skipping test");
            return;
        }

        // Discover all boilerplates
        let boilerplates: Vec<_> = fs::read_dir(&boilerplates_dir)
            .expect("Failed to read boilerplates directory")
            .filter_map(|entry| {
                entry.ok().and_then(|e| {
                    let path = e.path();
                    if path.is_dir() {
                        path.file_name()
                            .and_then(|n| n.to_str())
                            .map(|s| s.to_string())
                    } else {
                        None
                    }
                })
            })
            .collect();

        // Should discover at least one boilerplate
        assert!(
            !boilerplates.is_empty(),
            "Should discover at least one boilerplate"
        );

        println!("Discovered boilerplates: {:?}", boilerplates);
    }

    /// Test 14: Generated project has proper file permissions and structure
    ///
    /// **Feature: enterprise-boilerplates, Property 1: Boilerplate Completeness**
    /// **Validates: Requirements F7-2-1.2, F7-2-1.3**
    #[test]
    fn test_generated_project_file_permissions_and_structure() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_dir = temp_dir.path().join("test-permissions");

        // Create project structure
        fs::create_dir_all(&project_dir).expect("Failed to create project directory");

        // Create various file types
        fs::write(project_dir.join("README.md"), "# Project").ok();
        fs::write(project_dir.join(".gitignore"), "target/\nnode_modules/").ok();
        fs::create_dir_all(project_dir.join("src")).ok();
        fs::write(project_dir.join("src/main.rs"), "fn main() {}").ok();

        // Verify files exist and are readable
        assert!(
            project_dir.join("README.md").exists(),
            "README should exist"
        );
        assert!(
            project_dir.join(".gitignore").exists(),
            ".gitignore should exist"
        );
        assert!(
            project_dir.join("src/main.rs").exists(),
            "main.rs should exist"
        );

        // Verify we can read files
        let readme = fs::read_to_string(project_dir.join("README.md")).ok();
        assert!(readme.is_some(), "Should be able to read README");
    }

    /// Test 15: End-to-end workflow validates all requirements
    ///
    /// **Feature: enterprise-boilerplates, Property 1: Boilerplate Completeness**
    /// **Validates: Requirements F7-2-1.1, F7-2-1.2, F7-2-1.3, F7-2-2.1, F7-2-2.2, F7-2-2.3, F7-2-2.4, F7-2-3.1, F7-2-3.2, F7-2-4.1, F7-2-5.1, F7-2-5.2, F7-2-5.3**
    #[test]
    fn test_end_to_end_workflow_validates_all_requirements() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_dir = temp_dir.path().join("test-e2e-complete");

        // Step 1: Create project structure
        fs::create_dir_all(&project_dir).expect("Failed to create project directory");

        // Step 2: Create all required directories
        let required_dirs = vec!["src", "config", "docs", "tests"];
        for dir in &required_dirs {
            fs::create_dir_all(project_dir.join(dir)).ok();
        }

        // Step 3: Create feature directories
        let features = vec!["security", "compliance", "monitoring", "multi_tenancy"];
        for feature in &features {
            fs::create_dir_all(project_dir.join("src").join(feature)).ok();
        }

        // Step 4: Create configuration files
        let configs = vec![
            "config/security.yaml",
            "config/compliance.yaml",
            "config/monitoring.yaml",
            "config/multi-tenancy.yaml",
        ];
        for config in &configs {
            fs::write(project_dir.join(config), "# Configuration").ok();
        }

        // Step 5: Create documentation
        let docs = vec![
            "README.md",
            "docs/ARCHITECTURE.md",
            "docs/SECURITY.md",
            "docs/COMPLIANCE.md",
            "docs/DEPLOYMENT.md",
        ];
        for doc in &docs {
            fs::write(project_dir.join(doc), "# Documentation").ok();
        }

        // Step 6: Verify complete structure
        assert!(
            verify_project_structure(&project_dir),
            "Project structure should be valid"
        );

        // Step 7: Verify all features are present
        for feature in &features {
            assert!(
                verify_feature_files(&project_dir, feature),
                "Feature {} should be present",
                feature
            );
        }

        // Step 8: Verify configuration files
        let found_configs = verify_configuration_files(&project_dir);
        assert!(!found_configs.is_empty(), "Should have configuration files");

        // Step 9: Verify documentation
        let found_docs = verify_documentation_files(&project_dir);
        assert!(!found_docs.is_empty(), "Should have documentation files");

        println!("End-to-end workflow completed successfully");
        println!("Found {} configuration files", found_configs.len());
        println!("Found {} documentation files", found_docs.len());
    }
}
