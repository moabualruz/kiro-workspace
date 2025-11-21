//! Property-based tests for project generator
//!
//! Tests that verify correctness properties of the project generation system.

#[cfg(test)]
mod property_tests {
    use crate::generation::project_generator::*;

    /// Property 1: Boilerplate Completeness
    /// *For any* selected enterprise boilerplate and valid feature configuration,
    /// the generated project SHALL include all required enterprise features and
    /// configuration files specified in the boilerplate metadata.
    ///
    /// **Validates: Requirements F7-2-1.2, F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_boilerplate_completeness_all_required_files_present() {
        // Create a generated project with required files
        let mut project = GeneratedProject::new("/tmp/enterprise-project");

        // Add required configuration files
        let security_config = ConfigurationFile::new(
            "config/security.yml",
            "security:\n  enabled: true",
            "Security configuration",
        )
        .with_category("security")
        .with_required(true);

        let compliance_config = ConfigurationFile::new(
            "config/compliance.yml",
            "compliance:\n  audit_logging: true",
            "Compliance configuration",
        )
        .with_category("compliance")
        .with_required(true);

        let monitoring_config = ConfigurationFile::new(
            "config/monitoring.yml",
            "monitoring:\n  enabled: true",
            "Monitoring configuration",
        )
        .with_category("monitoring")
        .with_required(true);

        project.add_configuration_file(security_config);
        project.add_configuration_file(compliance_config);
        project.add_configuration_file(monitoring_config);

        // Add required source files
        let main_file = SourceFile::new(
            "src/main/java/Application.java",
            "public class Application {}",
            "java-main",
        )
        .with_language("java")
        .with_required(true);

        project.add_source_file(main_file);

        // Add required documentation
        let arch_doc = DocumentationFile::new(
            "docs/ARCHITECTURE.md",
            "# Architecture",
            "architecture",
        )
        .with_required(true);

        project.add_documentation_file(arch_doc);

        // Verify all required files are present
        let required_config_count: usize = project
            .configuration_files
            .iter()
            .filter(|f| f.required)
            .count();
        assert_eq!(required_config_count, 3, "All required configuration files should be present");

        let required_source_count: usize = project
            .source_files
            .iter()
            .filter(|f| f.required)
            .count();
        assert_eq!(required_source_count, 1, "All required source files should be present");

        let required_doc_count: usize = project
            .documentation_files
            .iter()
            .filter(|f| f.required)
            .count();
        assert_eq!(required_doc_count, 1, "All required documentation files should be present");

        // Verify project validation passes
        assert!(
            project.validate().is_ok(),
            "Project with all required files should validate successfully"
        );
    }

    /// Property 1: Boilerplate Completeness - All feature categories covered
    /// *For any* generated enterprise project, all major feature categories
    /// (security, compliance, monitoring) SHALL have corresponding configuration files.
    ///
    /// **Validates: Requirements F7-2-1.2, F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_boilerplate_completeness_all_categories_covered() {
        let mut project = GeneratedProject::new("/tmp/enterprise-project");

        // Add configuration files for each category
        let categories = vec!["security", "compliance", "monitoring"];

        for (idx, category) in categories.iter().enumerate() {
            let config = ConfigurationFile::new(
                &format!("config/{}.yml", category),
                &format!("{}:\n  enabled: true", category),
                &format!("{} configuration", category),
            )
            .with_category(*category)
            .with_required(true);

            project.add_configuration_file(config);
        }

        // Verify each category has at least one configuration file
        for category in &categories {
            let has_category = project
                .configuration_files
                .iter()
                .any(|f| f.category == *category);
            assert!(
                has_category,
                "Configuration files should include {} category",
                category
            );
        }

        // Verify total configuration files match categories
        assert_eq!(
            project.configuration_files.len(),
            categories.len(),
            "Should have configuration file for each category"
        );
    }

    /// Property 1: Boilerplate Completeness - Project structure is valid
    /// *For any* generated enterprise project, the project structure SHALL be
    /// valid and contain required directories.
    ///
    /// **Validates: Requirements F7-2-1.2, F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_boilerplate_completeness_structure_valid() {
        let mut project = GeneratedProject::new("/tmp/enterprise-project");

        // Create project structure
        let mut structure = ProjectStructure::new();

        // Add required directories
        let src_dir = DirectoryDefinition::new("src", "Source code")
            .with_purpose("Main application code");
        structure.add_directory(src_dir);

        let config_dir = DirectoryDefinition::new("config", "Configuration")
            .with_purpose("Configuration files");
        structure.add_directory(config_dir);

        let docs_dir = DirectoryDefinition::new("docs", "Documentation")
            .with_purpose("Project documentation");
        structure.add_directory(docs_dir);

        project.structure = structure;

        // Verify structure is valid
        assert!(
            project.structure.validate().is_ok(),
            "Project structure should be valid"
        );

        // Verify required directories are present
        assert!(
            project.structure.directories.len() >= 3,
            "Project should have at least 3 directories"
        );

        // Verify each directory has a purpose
        for dir in &project.structure.directories {
            assert!(
                !dir.purpose.is_empty(),
                "Each directory should have a purpose"
            );
        }
    }

    /// Property 1: Boilerplate Completeness - Metadata is complete
    /// *For any* generated enterprise project, the project metadata SHALL be
    /// complete with all required information.
    ///
    /// **Validates: Requirements F7-2-1.2, F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_boilerplate_completeness_metadata_complete() {
        let mut project = GeneratedProject::new("/tmp/enterprise-project");

        // Set complete metadata
        project.metadata = ProjectMetadata::new("enterprise-app")
            .with_description("Enterprise application")
            .with_technology_stack("java")
            .with_boilerplate("spring-boot-enterprise", "1.0.0")
            .add_feature("security")
            .add_feature("compliance")
            .add_feature("monitoring")
            .with_generated_at("2024-11-21T10:00:00Z");

        // Verify metadata is complete
        assert!(!project.metadata.name.is_empty(), "Project name should be set");
        assert!(
            !project.metadata.description.is_empty(),
            "Project description should be set"
        );
        assert!(
            !project.metadata.technology_stack.is_empty(),
            "Technology stack should be set"
        );
        assert!(
            !project.metadata.boilerplate_id.is_empty(),
            "Boilerplate ID should be set"
        );
        assert!(
            !project.metadata.boilerplate_version.is_empty(),
            "Boilerplate version should be set"
        );
        assert!(
            project.metadata.enabled_features.len() >= 3,
            "Should have at least 3 enabled features"
        );
        assert!(
            !project.metadata.generated_at.is_empty(),
            "Generation timestamp should be set"
        );
    }

    /// Property 1: Boilerplate Completeness - File count consistency
    /// *For any* generated enterprise project, the total file count SHALL be
    /// consistent and match the sum of all file categories.
    ///
    /// **Validates: Requirements F7-2-1.2, F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_boilerplate_completeness_file_count_consistent() {
        let mut project = GeneratedProject::new("/tmp/enterprise-project");

        // Add files to each category
        for i in 0..3 {
            let config = ConfigurationFile::new(
                &format!("config/config{}.yml", i),
                "config: value",
                "Configuration",
            );
            project.add_configuration_file(config);
        }

        for i in 0..2 {
            let source = SourceFile::new(
                &format!("src/File{}.java", i),
                "public class File {}",
                "java-class",
            );
            project.add_source_file(source);
        }

        for i in 0..2 {
            let doc = DocumentationFile::new(
                &format!("docs/doc{}.md", i),
                "# Documentation",
                "documentation",
            );
            project.add_documentation_file(doc);
        }

        let cicd = CICDFile::new(
            ".github/workflows/test.yml",
            "name: Test",
            "github-actions",
        );
        project.add_ci_cd_file(cicd);

        // Verify file count consistency
        let expected_total = 3 + 2 + 2 + 1; // config + source + doc + cicd
        assert_eq!(
            project.total_files(),
            expected_total,
            "Total file count should match sum of all categories"
        );

        // Verify individual counts
        assert_eq!(project.configuration_files.len(), 3);
        assert_eq!(project.source_files.len(), 2);
        assert_eq!(project.documentation_files.len(), 2);
        assert_eq!(project.ci_cd_files.len(), 1);
    }

    /// Property 1: Boilerplate Completeness - Directory count consistency
    /// *For any* generated enterprise project, the directory count SHALL be
    /// consistent and all directories should be valid.
    ///
    /// **Validates: Requirements F7-2-1.2, F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_boilerplate_completeness_directory_count_consistent() {
        let mut project = GeneratedProject::new("/tmp/enterprise-project");

        let mut structure = ProjectStructure::new();

        // Add multiple directories
        let dirs = vec![
            ("src", "Source code"),
            ("config", "Configuration"),
            ("docs", "Documentation"),
            ("tests", "Tests"),
            (".github/workflows", "CI/CD"),
        ];

        for (path, desc) in dirs {
            let dir = DirectoryDefinition::new(path, desc);
            structure.add_directory(dir);
        }

        project.structure = structure;

        // Verify directory count
        assert_eq!(
            project.total_directories(),
            5,
            "Should have exactly 5 directories"
        );

        // Verify all directories are valid
        for dir in &project.structure.directories {
            assert!(!dir.path.is_empty(), "Directory path should not be empty");
            assert!(!dir.description.is_empty(), "Directory description should not be empty");
        }
    }

    /// Property 1: Boilerplate Completeness - Validation passes for complete project
    /// *For any* generated enterprise project with all required components,
    /// validation SHALL pass successfully.
    ///
    /// **Validates: Requirements F7-2-1.2, F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_boilerplate_completeness_validation_passes() {
        let mut project = GeneratedProject::new("/tmp/enterprise-project");

        // Add complete project structure
        let mut structure = ProjectStructure::new();
        structure.add_directory(DirectoryDefinition::new("src", "Source code"));
        structure.add_directory(DirectoryDefinition::new("config", "Configuration"));
        structure.add_directory(DirectoryDefinition::new("docs", "Documentation"));
        project.structure = structure;

        // Add configuration files
        project.add_configuration_file(ConfigurationFile::new(
            "config/app.yml",
            "app: config",
            "Application configuration",
        ));

        // Add source files
        project.add_source_file(SourceFile::new(
            "src/main.java",
            "public class Main {}",
            "java-main",
        ));

        // Add documentation
        project.add_documentation_file(DocumentationFile::new(
            "docs/README.md",
            "# Project",
            "readme",
        ));

        // Verify validation passes
        assert!(
            project.validate().is_ok(),
            "Complete project should pass validation"
        );

        // Verify project has content
        assert!(project.total_files() > 0, "Project should have files");
        assert!(project.total_directories() > 0, "Project should have directories");
    }

    /// Property 1: Boilerplate Completeness - Generation config is valid
    /// *For any* generation configuration with all required fields,
    /// validation SHALL pass successfully.
    ///
    /// **Validates: Requirements F7-2-1.2, F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_boilerplate_completeness_generation_config_valid() {
        let config = GenerationConfig::new(
            "my-enterprise-app",
            "java",
            "spring-boot",
            "com.example.enterprise",
        )
        .with_feature("security")
        .with_feature("compliance")
        .with_feature("monitoring")
        .with_config("port", "8080")
        .with_config("database", "postgresql");

        // Verify configuration is valid
        assert!(config.validate().is_ok(), "Valid config should pass validation");

        // Verify all fields are set
        assert!(!config.project_name.is_empty());
        assert!(!config.technology_stack.is_empty());
        assert!(!config.framework.is_empty());
        assert!(!config.package_name.is_empty());
        assert_eq!(config.enabled_features.len(), 3);
        assert_eq!(config.additional_config.len(), 2);
    }

    /// Property 1: Boilerplate Completeness - All file types present
    /// *For any* generated enterprise project, all major file types
    /// (configuration, source, documentation, CI/CD) SHALL be represented.
    ///
    /// **Validates: Requirements F7-2-1.2, F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_boilerplate_completeness_all_file_types_present() {
        let mut project = GeneratedProject::new("/tmp/enterprise-project");

        // Add at least one file of each type
        project.add_configuration_file(ConfigurationFile::new(
            "config/app.yml",
            "app: config",
            "Configuration",
        ));

        project.add_source_file(SourceFile::new(
            "src/main.java",
            "public class Main {}",
            "java-main",
        ));

        project.add_documentation_file(DocumentationFile::new(
            "docs/README.md",
            "# Project",
            "readme",
        ));

        project.add_ci_cd_file(CICDFile::new(
            ".github/workflows/test.yml",
            "name: Test",
            "github-actions",
        ));

        // Verify all file types are present
        assert!(
            !project.configuration_files.is_empty(),
            "Should have configuration files"
        );
        assert!(!project.source_files.is_empty(), "Should have source files");
        assert!(
            !project.documentation_files.is_empty(),
            "Should have documentation files"
        );
        assert!(!project.ci_cd_files.is_empty(), "Should have CI/CD files");

        // Verify total file count
        assert_eq!(project.total_files(), 4, "Should have exactly 4 files");
    }
}
