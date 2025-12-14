#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generated_project_creation() {
        let project = GeneratedProject::new("/tmp/project");
        assert_eq!(project.root_path, "/tmp/project");
        assert_eq!(project.total_files(), 0);
        assert_eq!(project.total_directories(), 0);
    }

    #[test]
    fn test_generated_project_add_files() {
        let mut project = GeneratedProject::new("/tmp/project");

        let config_file = ConfigurationFile::new(
            "config/application.yml",
            "server:\n  port: 8080",
            "Application configuration",
        );
        project.add_configuration_file(config_file);

        let source_file = SourceFile::new(
            "src/main/java/Application.java",
            "public class Application {}",
            "java-class",
        );
        project.add_source_file(source_file);

        assert_eq!(project.total_files(), 2);
        assert_eq!(project.configuration_files.len(), 1);
        assert_eq!(project.source_files.len(), 1);
    }

    #[test]
    fn test_generated_project_validation() {
        let project = GeneratedProject::new("/tmp/project");
        assert!(project.validate().is_ok());
    }

    #[test]
    fn test_generated_project_validation_empty_root() {
        let project = GeneratedProject::new("");
        assert!(project.validate().is_err());
    }

    #[test]
    fn test_project_structure_creation() {
        let mut structure = ProjectStructure::new();

        let dir = DirectoryDefinition::new("src", "Source code");
        structure.add_directory(dir);

        let file = FileDefinition::new("README.md", "Project readme");
        structure.add_file(file);

        assert_eq!(structure.directories.len(), 1);
        assert_eq!(structure.files.len(), 1);
    }

    #[test]
    fn test_project_structure_validation() {
        let structure = ProjectStructure::new();
        assert!(structure.validate().is_ok());
    }

    #[test]
    fn test_configuration_file_creation() {
        let file = ConfigurationFile::new(
            "config/app.yml",
            "app: config",
            "Application configuration",
        )
        .with_category("security");

        assert_eq!(file.path, "config/app.yml");
        assert_eq!(file.category, "security");
        assert!(file.required);
    }

    #[test]
    fn test_source_file_creation() {
        let file = SourceFile::new(
            "src/main.ts",
            "console.log('hello');",
            "typescript-main",
        )
        .with_language("typescript");

        assert_eq!(file.path, "src/main.ts");
        assert_eq!(file.language, "typescript");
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
    }

    #[test]
    fn test_project_metadata_creation() {
        let metadata = ProjectMetadata::new("my-project")
            .with_description("My project description")
            .with_technology_stack("java")
            .with_boilerplate("spring-boot-enterprise", "1.0.0")
            .add_feature("security")
            .add_feature("compliance");

        assert_eq!(metadata.name, "my-project");
        assert_eq!(metadata.description, "My project description");
        assert_eq!(metadata.technology_stack, "java");
        assert_eq!(metadata.boilerplate_id, "spring-boot-enterprise");
        assert_eq!(metadata.enabled_features.len(), 2);
    }

    #[test]
    fn test_generation_config_creation() {
        let config = GenerationConfig::new(
            "my-project",
            "java",
            "spring-boot",
            "com.example.myproject",
        )
        .with_feature("security")
        .with_config("port", "8080");

        assert_eq!(config.project_name, "my-project");
        assert_eq!(config.technology_stack, "java");
        assert_eq!(config.framework, "spring-boot");
        assert_eq!(config.enabled_features.len(), 1);
        assert_eq!(config.additional_config.len(), 1);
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
    fn test_directory_definition_creation() {
        let dir = DirectoryDefinition::new("src", "Source code")
            .with_purpose("Main application code");

        assert_eq!(dir.path, "src");
        assert_eq!(dir.purpose, "Main application code");
        assert!(dir.required);
    }

    #[test]
    fn test_file_definition_creation() {
        let file = FileDefinition::new("README.md", "Project readme")
            .with_file_type("markdown")
            .with_required(false);

        assert_eq!(file.path, "README.md");
        assert_eq!(file.file_type, "markdown");
        assert!(!file.required);
    }
}

