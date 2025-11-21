//! Unit tests for project generator
//!
//! Tests for directory structure creation, configuration file generation,
//! and file writing with validation.

#[cfg(test)]
mod tests {
    use crate::generation::project_generator::*;
    use std::path::PathBuf;

    // ============================================================================
    // Directory Structure Creation Tests
    // ============================================================================

    #[test]
    fn test_project_generator_creates_java_structure() {
        let config = GenerationConfig::new(
            "test-project",
            "java",
            "spring-boot",
            "com.example.test",
        );

        let generator = ProjectGenerator::new(
            "/tmp/templates",
            "/tmp/output",
            config,
        );

        let result = generator.generate_structure();
        assert!(result.is_ok());

        let structure = result.unwrap();
        let paths: Vec<String> = structure.directories.iter().map(|d| d.path.clone()).collect();

        // Verify Java-specific directories
        assert!(paths.contains(&"src/main/java".to_string()));
        assert!(paths.contains(&"src/main/resources".to_string()));
        assert!(paths.contains(&"src/test/java".to_string()));

        // Verify common directories
        assert!(paths.contains(&"config".to_string()));
        assert!(paths.contains(&"docs".to_string()));
    }

    #[test]
    fn test_project_generator_creates_typescript_structure() {
        let config = GenerationConfig::new(
            "test-project",
            "typescript",
            "nestjs",
            "com.example.test",
        );

        let generator = ProjectGenerator::new(
            "/tmp/templates",
            "/tmp/output",
            config,
        );

        let result = generator.generate_structure();
        assert!(result.is_ok());

        let structure = result.unwrap();
        let paths: Vec<String> = structure.directories.iter().map(|d| d.path.clone()).collect();

        // Verify TypeScript-specific directories
        assert!(paths.contains(&"src".to_string()));
        assert!(paths.contains(&"tests".to_string()));
        assert!(paths.contains(&"dist".to_string()));

        // Verify common directories
        assert!(paths.contains(&"config".to_string()));
        assert!(paths.contains(&"docs".to_string()));
    }

    #[test]
    fn test_project_generator_creates_python_structure() {
        let config = GenerationConfig::new(
            "test-project",
            "python",
            "fastapi",
            "com.example.test",
        );

        let generator = ProjectGenerator::new(
            "/tmp/templates",
            "/tmp/output",
            config,
        );

        let result = generator.generate_structure();
        assert!(result.is_ok());

        let structure = result.unwrap();
        let paths: Vec<String> = structure.directories.iter().map(|d| d.path.clone()).collect();

        // Verify Python-specific directories
        assert!(paths.contains(&"src".to_string()));
        assert!(paths.contains(&"tests".to_string()));

        // Verify common directories
        assert!(paths.contains(&"config".to_string()));
        assert!(paths.contains(&"docs".to_string()));
    }

    #[test]
    fn test_project_generator_unsupported_stack() {
        let config = GenerationConfig::new(
            "test-project",
            "rust",
            "actix",
            "com.example.test",
        );

        let generator = ProjectGenerator::new(
            "/tmp/templates",
            "/tmp/output",
            config,
        );

        let result = generator.generate_structure();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Unsupported technology stack"));
    }

    #[test]
    fn test_project_structure_has_required_directories() {
        let config = GenerationConfig::new(
            "test-project",
            "java",
            "spring-boot",
            "com.example.test",
        );

        let generator = ProjectGenerator::new(
            "/tmp/templates",
            "/tmp/output",
            config,
        );

        let structure = generator.generate_structure().unwrap();

        // Verify core directories are marked as required
        let required_dirs = vec!["src", "tests", "config", "docs"];
        for dir in &structure.directories {
            if required_dirs.iter().any(|d| dir.path.contains(d)) {
                assert!(dir.required, "Directory {} should be required", dir.path);
            }
        }
    }

    #[test]
    fn test_project_structure_directories_have_descriptions() {
        let config = GenerationConfig::new(
            "test-project",
            "java",
            "spring-boot",
            "com.example.test",
        );

        let generator = ProjectGenerator::new(
            "/tmp/templates",
            "/tmp/output",
            config,
        );

        let structure = generator.generate_structure().unwrap();

        // Verify all directories have descriptions
        for dir in &structure.directories {
            assert!(
                !dir.description.is_empty(),
                "Directory {} should have a description",
                dir.path
            );
        }
    }

    // ============================================================================
    // Configuration File Generation Tests
    // ============================================================================

    #[test]
    fn test_configuration_file_creation() {
        let file = ConfigurationFile::new(
            "config/app.yml",
            "app:\n  name: test",
            "Application configuration",
        );

        assert_eq!(file.path, "config/app.yml");
        assert_eq!(file.content, "app:\n  name: test");
        assert_eq!(file.purpose, "Application configuration");
        assert!(file.required);
    }

    #[test]
    fn test_configuration_file_with_category() {
        let file = ConfigurationFile::new(
            "config/security.yml",
            "security: config",
            "Security configuration",
        )
        .with_category("security");

        assert_eq!(file.category, "security");
    }

    #[test]
    fn test_configuration_file_optional() {
        let file = ConfigurationFile::new(
            "config/optional.yml",
            "optional: config",
            "Optional configuration",
        )
        .with_required(false);

        assert!(!file.required);
    }

    #[test]
    fn test_multiple_configuration_files() {
        let mut project = GeneratedProject::new("/tmp/project");

        let security_config = ConfigurationFile::new(
            "config/security.yml",
            "security: config",
            "Security configuration",
        )
        .with_category("security");

        let compliance_config = ConfigurationFile::new(
            "config/compliance.yml",
            "compliance: config",
            "Compliance configuration",
        )
        .with_category("compliance");

        let monitoring_config = ConfigurationFile::new(
            "config/monitoring.yml",
            "monitoring: config",
            "Monitoring configuration",
        )
        .with_category("monitoring");

        project.add_configuration_file(security_config);
        project.add_configuration_file(compliance_config);
        project.add_configuration_file(monitoring_config);

        assert_eq!(project.configuration_files.len(), 3);

        // Verify categories
        let categories: Vec<String> = project
            .configuration_files
            .iter()
            .map(|f| f.category.clone())
            .collect();
        assert!(categories.contains(&"security".to_string()));
        assert!(categories.contains(&"compliance".to_string()));
        assert!(categories.contains(&"monitoring".to_string()));
    }

    // ============================================================================
    // File Writing and Validation Tests
    // ============================================================================

    #[test]
    fn test_source_file_creation() {
        let file = SourceFile::new(
            "src/main/java/Application.java",
            "public class Application {}",
            "java-main",
        )
        .with_language("java");

        assert_eq!(file.path, "src/main/java/Application.java");
        assert_eq!(file.language, "java");
        assert_eq!(file.template_used, "java-main");
        assert!(file.required);
    }

    #[test]
    fn test_documentation_file_creation() {
        let file = DocumentationFile::new(
            "docs/ARCHITECTURE.md",
            "# Architecture",
            "architecture",
        );

        assert_eq!(file.path, "docs/ARCHITECTURE.md");
        assert_eq!(file.section, "architecture");
        assert!(file.required);
    }

    #[test]
    fn test_cicd_file_creation() {
        let file = CICDFile::new(
            ".github/workflows/test.yml",
            "name: Test",
            "github-actions",
        );

        assert_eq!(file.path, ".github/workflows/test.yml");
        assert_eq!(file.platform, "github-actions");
        assert!(file.required);
    }

    #[test]
    fn test_generated_project_validation_success() {
        let mut project = GeneratedProject::new("/tmp/project");

        // Add required files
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

        assert!(project.validate().is_ok());
    }

    #[test]
    fn test_generated_project_validation_empty_root() {
        let project = GeneratedProject::new("");
        assert!(project.validate().is_err());
    }

    #[test]
    fn test_generated_project_validation_empty_file_path() {
        let mut project = GeneratedProject::new("/tmp/project");

        let file = ConfigurationFile::new("", "content", "purpose");
        project.add_configuration_file(file);

        assert!(project.validate().is_err());
    }

    #[test]
    fn test_project_structure_validation() {
        let mut structure = ProjectStructure::new();

        structure.add_directory(DirectoryDefinition::new("src", "Source code"));
        structure.add_file(FileDefinition::new("README.md", "Project readme"));

        assert!(structure.validate().is_ok());
    }

    #[test]
    fn test_project_structure_validation_empty_path() {
        let mut structure = ProjectStructure::new();

        structure.add_directory(DirectoryDefinition::new("", "Invalid directory"));

        assert!(structure.validate().is_err());
    }

    #[test]
    fn test_generation_config_validation() {
        let config = GenerationConfig::new(
            "my-project",
            "java",
            "spring-boot",
            "com.example.myproject",
        );

        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_generation_config_validation_empty_project_name() {
        let config = GenerationConfig::new("", "java", "spring-boot", "com.example.myproject");
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_generation_config_validation_empty_technology_stack() {
        let config = GenerationConfig::new("my-project", "", "spring-boot", "com.example.myproject");
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_generation_config_validation_empty_framework() {
        let config = GenerationConfig::new("my-project", "java", "", "com.example.myproject");
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_generation_config_validation_empty_package_name() {
        let config = GenerationConfig::new("my-project", "java", "spring-boot", "");
        assert!(config.validate().is_err());
    }

    // ============================================================================
    // Project Completeness Tests
    // ============================================================================

    #[test]
    fn test_project_completeness_validation() {
        let config = GenerationConfig::new(
            "test-project",
            "java",
            "spring-boot",
            "com.example.test",
        );

        let generator = ProjectGenerator::new(
            "/tmp/templates",
            "/tmp/output",
            config,
        );

        let mut project = GeneratedProject::new("/tmp/project");

        // Add required files
        project.add_configuration_file(ConfigurationFile::new(
            "config/app.yml",
            "app: config",
            "Configuration",
        )
        .with_required(true));

        project.add_source_file(SourceFile::new(
            "src/main.java",
            "public class Main {}",
            "java-main",
        )
        .with_required(true));

        // Add structure
        let mut structure = ProjectStructure::new();
        structure.add_directory(DirectoryDefinition::new("src", "Source code"));
        structure.add_directory(DirectoryDefinition::new("config", "Configuration"));
        project.structure = structure;

        assert!(generator.validate_completeness(&project).is_ok());
    }

    #[test]
    fn test_project_completeness_validation_no_files() {
        let config = GenerationConfig::new(
            "test-project",
            "java",
            "spring-boot",
            "com.example.test",
        );

        let generator = ProjectGenerator::new(
            "/tmp/templates",
            "/tmp/output",
            config,
        );

        let project = GeneratedProject::new("/tmp/project");

        assert!(generator.validate_completeness(&project).is_err());
    }

    #[test]
    fn test_project_completeness_validation_no_directories() {
        let config = GenerationConfig::new(
            "test-project",
            "java",
            "spring-boot",
            "com.example.test",
        );

        let generator = ProjectGenerator::new(
            "/tmp/templates",
            "/tmp/output",
            config,
        );

        let mut project = GeneratedProject::new("/tmp/project");

        // Add files but no directories
        project.add_configuration_file(ConfigurationFile::new(
            "config/app.yml",
            "app: config",
            "Configuration",
        ));

        assert!(generator.validate_completeness(&project).is_err());
    }

    // ============================================================================
    // Project Metadata Tests
    // ============================================================================

    #[test]
    fn test_project_metadata_creation() {
        let metadata = ProjectMetadata::new("my-project")
            .with_description("My project description")
            .with_technology_stack("java")
            .with_boilerplate("spring-boot-enterprise", "1.0.0")
            .add_feature("security")
            .add_feature("compliance")
            .with_generated_at("2024-11-21T10:00:00Z");

        assert_eq!(metadata.name, "my-project");
        assert_eq!(metadata.description, "My project description");
        assert_eq!(metadata.technology_stack, "java");
        assert_eq!(metadata.boilerplate_id, "spring-boot-enterprise");
        assert_eq!(metadata.boilerplate_version, "1.0.0");
        assert_eq!(metadata.enabled_features.len(), 2);
        assert_eq!(metadata.generated_at, "2024-11-21T10:00:00Z");
    }

    #[test]
    fn test_project_metadata_with_additional_metadata() {
        let metadata = ProjectMetadata::new("my-project")
            .with_metadata("author", "John Doe")
            .with_metadata("license", "MIT");

        assert_eq!(metadata.additional_metadata.len(), 2);
        assert_eq!(metadata.additional_metadata.get("author"), Some(&"John Doe".to_string()));
        assert_eq!(metadata.additional_metadata.get("license"), Some(&"MIT".to_string()));
    }

    // ============================================================================
    // Directory Definition Tests
    // ============================================================================

    #[test]
    fn test_directory_definition_creation() {
        let dir = DirectoryDefinition::new("src", "Source code")
            .with_purpose("Main application code");

        assert_eq!(dir.path, "src");
        assert_eq!(dir.description, "Source code");
        assert_eq!(dir.purpose, "Main application code");
        assert!(dir.required);
    }

    #[test]
    fn test_directory_definition_optional() {
        let dir = DirectoryDefinition::new("dist", "Build output")
            .with_required(false);

        assert!(!dir.required);
    }

    // ============================================================================
    // File Definition Tests
    // ============================================================================

    #[test]
    fn test_file_definition_creation() {
        let file = FileDefinition::new("README.md", "Project readme")
            .with_file_type("markdown")
            .with_required(false);

        assert_eq!(file.path, "README.md");
        assert_eq!(file.description, "Project readme");
        assert_eq!(file.file_type, "markdown");
        assert!(!file.required);
    }

    // ============================================================================
    // Total File and Directory Count Tests
    // ============================================================================

    #[test]
    fn test_total_files_count() {
        let mut project = GeneratedProject::new("/tmp/project");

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

        assert_eq!(project.total_files(), 4);
    }

    #[test]
    fn test_total_directories_count() {
        let mut project = GeneratedProject::new("/tmp/project");

        let mut structure = ProjectStructure::new();
        structure.add_directory(DirectoryDefinition::new("src", "Source code"));
        structure.add_directory(DirectoryDefinition::new("config", "Configuration"));
        structure.add_directory(DirectoryDefinition::new("docs", "Documentation"));

        project.structure = structure;

        assert_eq!(project.total_directories(), 3);
    }
}
