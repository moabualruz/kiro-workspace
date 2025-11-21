//! Project Generator for Enterprise Boilerplates
//!
//! This module provides the ProjectGenerator component that creates the complete
//! enterprise project structure and files based on boilerplate templates and
//! configuration.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Generated project structure and files
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedProject {
    /// Root path where the project is generated
    pub root_path: String,

    /// Project structure definition
    pub structure: ProjectStructure,

    /// Configuration files generated
    pub configuration_files: Vec<ConfigurationFile>,

    /// Source code files generated
    pub source_files: Vec<SourceFile>,

    /// Documentation files generated
    pub documentation_files: Vec<DocumentationFile>,

    /// CI/CD pipeline files generated
    pub ci_cd_files: Vec<CICDFile>,

    /// Project metadata
    pub metadata: ProjectMetadata,
}

impl GeneratedProject {
    /// Create a new generated project
    pub fn new(root_path: impl Into<String>) -> Self {
        GeneratedProject {
            root_path: root_path.into(),
            structure: ProjectStructure::default(),
            configuration_files: Vec::new(),
            source_files: Vec::new(),
            documentation_files: Vec::new(),
            ci_cd_files: Vec::new(),
            metadata: ProjectMetadata::default(),
        }
    }

    /// Add a configuration file
    pub fn add_configuration_file(&mut self, file: ConfigurationFile) {
        self.configuration_files.push(file);
    }

    /// Add a source file
    pub fn add_source_file(&mut self, file: SourceFile) {
        self.source_files.push(file);
    }

    /// Add a documentation file
    pub fn add_documentation_file(&mut self, file: DocumentationFile) {
        self.documentation_files.push(file);
    }

    /// Add a CI/CD file
    pub fn add_ci_cd_file(&mut self, file: CICDFile) {
        self.ci_cd_files.push(file);
    }

    /// Validate the generated project
    pub fn validate(&self) -> Result<(), String> {
        if self.root_path.is_empty() {
            return Err("Root path cannot be empty".to_string());
        }

        // Validate structure
        self.structure.validate()?;

        // Validate all files have valid paths
        for file in &self.configuration_files {
            if file.path.is_empty() {
                return Err("Configuration file path cannot be empty".to_string());
            }
        }

        for file in &self.source_files {
            if file.path.is_empty() {
                return Err("Source file path cannot be empty".to_string());
            }
        }

        for file in &self.documentation_files {
            if file.path.is_empty() {
                return Err("Documentation file path cannot be empty".to_string());
            }
        }

        for file in &self.ci_cd_files {
            if file.path.is_empty() {
                return Err("CI/CD file path cannot be empty".to_string());
            }
        }

        Ok(())
    }

    /// Get total file count
    pub fn total_files(&self) -> usize {
        self.configuration_files.len()
            + self.source_files.len()
            + self.documentation_files.len()
            + self.ci_cd_files.len()
    }

    /// Get total directory count
    pub fn total_directories(&self) -> usize {
        self.structure.directories.len()
    }
}

/// Project structure definition
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProjectStructure {
    /// Directory definitions
    pub directories: Vec<DirectoryDefinition>,

    /// File definitions
    pub files: Vec<FileDefinition>,
}

impl ProjectStructure {
    /// Create a new project structure
    pub fn new() -> Self {
        ProjectStructure {
            directories: Vec::new(),
            files: Vec::new(),
        }
    }

    /// Add a directory
    pub fn add_directory(&mut self, directory: DirectoryDefinition) {
        self.directories.push(directory);
    }

    /// Add a file definition
    pub fn add_file(&mut self, file: FileDefinition) {
        self.files.push(file);
    }

    /// Validate the project structure
    pub fn validate(&self) -> Result<(), String> {
        // Validate all directories have valid paths
        for dir in &self.directories {
            if dir.path.is_empty() {
                return Err("Directory path cannot be empty".to_string());
            }
        }

        // Validate all files have valid paths
        for file in &self.files {
            if file.path.is_empty() {
                return Err("File path cannot be empty".to_string());
            }
        }

        Ok(())
    }
}

/// Directory definition in project structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DirectoryDefinition {
    /// Relative path from project root
    pub path: String,

    /// Directory description
    pub description: String,

    /// Whether this directory is required
    pub required: bool,

    /// Directory purpose/responsibility
    pub purpose: String,
}

impl DirectoryDefinition {
    /// Create a new directory definition
    pub fn new(path: impl Into<String>, description: impl Into<String>) -> Self {
        DirectoryDefinition {
            path: path.into(),
            description: description.into(),
            required: true,
            purpose: String::new(),
        }
    }

    /// Set whether directory is required
    pub fn with_required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Set directory purpose
    pub fn with_purpose(mut self, purpose: impl Into<String>) -> Self {
        self.purpose = purpose.into();
        self
    }
}

/// File definition in project structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileDefinition {
    /// Relative path from project root
    pub path: String,

    /// File description
    pub description: String,

    /// Whether this file is required
    pub required: bool,

    /// File type/category
    pub file_type: String,
}

impl FileDefinition {
    /// Create a new file definition
    pub fn new(path: impl Into<String>, description: impl Into<String>) -> Self {
        FileDefinition {
            path: path.into(),
            description: description.into(),
            required: true,
            file_type: String::new(),
        }
    }

    /// Set whether file is required
    pub fn with_required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Set file type
    pub fn with_file_type(mut self, file_type: impl Into<String>) -> Self {
        self.file_type = file_type.into();
        self
    }
}

/// Configuration file in generated project
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigurationFile {
    /// Relative path from project root
    pub path: String,

    /// File content
    pub content: String,

    /// Purpose of this configuration file
    pub purpose: String,

    /// Configuration category (security, compliance, monitoring, etc.)
    pub category: String,

    /// Whether this file is required
    pub required: bool,
}

impl ConfigurationFile {
    /// Create a new configuration file
    pub fn new(
        path: impl Into<String>,
        content: impl Into<String>,
        purpose: impl Into<String>,
    ) -> Self {
        ConfigurationFile {
            path: path.into(),
            content: content.into(),
            purpose: purpose.into(),
            category: String::new(),
            required: true,
        }
    }

    /// Set configuration category
    pub fn with_category(mut self, category: impl Into<String>) -> Self {
        self.category = category.into();
        self
    }

    /// Set whether file is required
    pub fn with_required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }
}

/// Source code file in generated project
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceFile {
    /// Relative path from project root
    pub path: String,

    /// File content
    pub content: String,

    /// Template used to generate this file
    pub template_used: String,

    /// Programming language
    pub language: String,

    /// Whether this file is required
    pub required: bool,
}

impl SourceFile {
    /// Create a new source file
    pub fn new(
        path: impl Into<String>,
        content: impl Into<String>,
        template_used: impl Into<String>,
    ) -> Self {
        SourceFile {
            path: path.into(),
            content: content.into(),
            template_used: template_used.into(),
            language: String::new(),
            required: true,
        }
    }

    /// Set programming language
    pub fn with_language(mut self, language: impl Into<String>) -> Self {
        self.language = language.into();
        self
    }

    /// Set whether file is required
    pub fn with_required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }
}

/// Documentation file in generated project
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentationFile {
    /// Relative path from project root
    pub path: String,

    /// File content
    pub content: String,

    /// Documentation section (architecture, security, compliance, etc.)
    pub section: String,

    /// Whether this file is required
    pub required: bool,
}

impl DocumentationFile {
    /// Create a new documentation file
    pub fn new(
        path: impl Into<String>,
        content: impl Into<String>,
        section: impl Into<String>,
    ) -> Self {
        DocumentationFile {
            path: path.into(),
            content: content.into(),
            section: section.into(),
            required: true,
        }
    }

    /// Set whether file is required
    pub fn with_required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }
}

/// CI/CD pipeline file in generated project
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CICDFile {
    /// Relative path from project root
    pub path: String,

    /// File content
    pub content: String,

    /// CI/CD platform (GitHub Actions, GitLab CI, Jenkins, etc.)
    pub platform: String,

    /// Whether this file is required
    pub required: bool,
}

impl CICDFile {
    /// Create a new CI/CD file
    pub fn new(
        path: impl Into<String>,
        content: impl Into<String>,
        platform: impl Into<String>,
    ) -> Self {
        CICDFile {
            path: path.into(),
            content: content.into(),
            platform: platform.into(),
            required: true,
        }
    }

    /// Set whether file is required
    pub fn with_required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }
}

/// Project metadata
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProjectMetadata {
    /// Project name
    pub name: String,

    /// Project description
    pub description: String,

    /// Technology stack used
    pub technology_stack: String,

    /// Boilerplate ID used
    pub boilerplate_id: String,

    /// Boilerplate version
    pub boilerplate_version: String,

    /// Enabled features
    pub enabled_features: Vec<String>,

    /// Generation timestamp
    pub generated_at: String,

    /// Additional metadata
    pub additional_metadata: HashMap<String, String>,
}

impl ProjectMetadata {
    /// Create new project metadata
    pub fn new(name: impl Into<String>) -> Self {
        ProjectMetadata {
            name: name.into(),
            description: String::new(),
            technology_stack: String::new(),
            boilerplate_id: String::new(),
            boilerplate_version: String::new(),
            enabled_features: Vec::new(),
            generated_at: String::new(),
            additional_metadata: HashMap::new(),
        }
    }

    /// Set description
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    /// Set technology stack
    pub fn with_technology_stack(mut self, stack: impl Into<String>) -> Self {
        self.technology_stack = stack.into();
        self
    }

    /// Set boilerplate information
    pub fn with_boilerplate(
        mut self,
        id: impl Into<String>,
        version: impl Into<String>,
    ) -> Self {
        self.boilerplate_id = id.into();
        self.boilerplate_version = version.into();
        self
    }

    /// Add enabled feature
    pub fn add_feature(mut self, feature: impl Into<String>) -> Self {
        self.enabled_features.push(feature.into());
        self
    }

    /// Set generation timestamp
    pub fn with_generated_at(mut self, timestamp: impl Into<String>) -> Self {
        self.generated_at = timestamp.into();
        self
    }

    /// Add metadata
    pub fn with_metadata(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.additional_metadata.insert(key.into(), value.into());
        self
    }
}

/// Project Generator for creating enterprise projects
pub struct ProjectGenerator {
    /// Template directory path
    pub template_dir: PathBuf,

    /// Output directory path
    pub output_dir: PathBuf,

    /// Configuration for generation
    pub config: GenerationConfig,
}

impl ProjectGenerator {
    /// Create a new project generator
    pub fn new(
        template_dir: impl AsRef<Path>,
        output_dir: impl AsRef<Path>,
        config: GenerationConfig,
    ) -> Self {
        ProjectGenerator {
            template_dir: template_dir.as_ref().to_path_buf(),
            output_dir: output_dir.as_ref().to_path_buf(),
            config,
        }
    }

    /// Generate project structure
    pub fn generate_structure(&self) -> Result<ProjectStructure, String> {
        let mut structure = ProjectStructure::new();

        // Add standard directories based on technology stack
        match self.config.technology_stack.as_str() {
            "java" | "kotlin" => {
                structure.add_directory(
                    DirectoryDefinition::new("src/main/java", "Java source code")
                        .with_purpose("Main application code"),
                );
                structure.add_directory(
                    DirectoryDefinition::new("src/main/resources", "Application resources")
                        .with_purpose("Configuration and resource files"),
                );
                structure.add_directory(
                    DirectoryDefinition::new("src/test/java", "Java test code")
                        .with_purpose("Unit and integration tests"),
                );
            }
            "typescript" | "javascript" => {
                structure.add_directory(
                    DirectoryDefinition::new("src", "TypeScript/JavaScript source code")
                        .with_purpose("Main application code"),
                );
                structure.add_directory(
                    DirectoryDefinition::new("tests", "Test files")
                        .with_purpose("Unit and integration tests"),
                );
                structure.add_directory(
                    DirectoryDefinition::new("dist", "Compiled output")
                        .with_purpose("Build output directory")
                        .with_required(false),
                );
            }
            "python" => {
                structure.add_directory(
                    DirectoryDefinition::new("src", "Python source code")
                        .with_purpose("Main application code"),
                );
                structure.add_directory(
                    DirectoryDefinition::new("tests", "Test files")
                        .with_purpose("Unit and integration tests"),
                );
            }
            _ => {
                return Err(format!(
                    "Unsupported technology stack: {}",
                    self.config.technology_stack
                ))
            }
        }

        // Add common directories
        structure.add_directory(
            DirectoryDefinition::new("config", "Configuration files")
                .with_purpose("Application configuration"),
        );
        structure.add_directory(
            DirectoryDefinition::new("docs", "Documentation")
                .with_purpose("Project documentation"),
        );
        structure.add_directory(
            DirectoryDefinition::new(".github/workflows", "GitHub Actions workflows")
                .with_purpose("CI/CD pipeline definitions")
                .with_required(false),
        );

        Ok(structure)
    }

    /// Create directory structure on filesystem
    pub fn create_directories(&self, structure: &ProjectStructure) -> Result<(), String> {
        for dir in &structure.directories {
            let dir_path = self.output_dir.join(&dir.path);

            std::fs::create_dir_all(&dir_path).map_err(|e| {
                format!(
                    "Failed to create directory {}: {}",
                    dir_path.display(),
                    e
                )
            })?;
        }

        Ok(())
    }

    /// Write file to filesystem with validation
    pub fn write_file(&self, relative_path: &str, content: &str) -> Result<(), String> {
        let file_path = self.output_dir.join(relative_path);

        // Ensure parent directory exists
        if let Some(parent) = file_path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| {
                format!(
                    "Failed to create parent directory for {}: {}",
                    file_path.display(),
                    e
                )
            })?;
        }

        // Write file
        std::fs::write(&file_path, content).map_err(|e| {
            format!(
                "Failed to write file {}: {}",
                file_path.display(),
                e
            )
        })?;

        Ok(())
    }

    /// Validate project structure completeness
    pub fn validate_completeness(&self, project: &GeneratedProject) -> Result<(), String> {
        // Check that all required files are present
        let required_config_files: usize = project
            .configuration_files
            .iter()
            .filter(|f| f.required)
            .count();

        if required_config_files == 0 && !project.configuration_files.is_empty() {
            return Err("No required configuration files found".to_string());
        }

        // Check that project has at least some files
        if project.total_files() == 0 {
            return Err("Generated project has no files".to_string());
        }

        // Check that project has required directories
        if project.total_directories() == 0 {
            return Err("Generated project has no directories".to_string());
        }

        Ok(())
    }
}

/// Configuration for project generation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerationConfig {
    /// Project name
    pub project_name: String,

    /// Technology stack (java, typescript, python, etc.)
    pub technology_stack: String,

    /// Framework (spring-boot, nestjs, fastapi, etc.)
    pub framework: String,

    /// Package name/namespace
    pub package_name: String,

    /// Enabled features
    pub enabled_features: Vec<String>,

    /// Additional configuration
    pub additional_config: HashMap<String, String>,
}

impl GenerationConfig {
    /// Create new generation configuration
    pub fn new(
        project_name: impl Into<String>,
        technology_stack: impl Into<String>,
        framework: impl Into<String>,
        package_name: impl Into<String>,
    ) -> Self {
        GenerationConfig {
            project_name: project_name.into(),
            technology_stack: technology_stack.into(),
            framework: framework.into(),
            package_name: package_name.into(),
            enabled_features: Vec::new(),
            additional_config: HashMap::new(),
        }
    }

    /// Add enabled feature
    pub fn with_feature(mut self, feature: impl Into<String>) -> Self {
        self.enabled_features.push(feature.into());
        self
    }

    /// Add configuration
    pub fn with_config(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.additional_config.insert(key.into(), value.into());
        self
    }

    /// Validate configuration
    pub fn validate(&self) -> Result<(), String> {
        if self.project_name.is_empty() {
            return Err("Project name cannot be empty".to_string());
        }

        if self.technology_stack.is_empty() {
            return Err("Technology stack cannot be empty".to_string());
        }

        if self.framework.is_empty() {
            return Err("Framework cannot be empty".to_string());
        }

        if self.package_name.is_empty() {
            return Err("Package name cannot be empty".to_string());
        }

        Ok(())
    }
}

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
