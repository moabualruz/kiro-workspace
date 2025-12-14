use std::path::PathBuf;

/// Configuration for documentation generation
#[derive(Debug, Clone)]
pub struct DocumentationConfig {
    /// Project name
    pub project_name: String,
    /// Project description
    pub project_description: String,
    /// Source directory to extract documentation from
    pub source_dir: PathBuf,
    /// Output directory for generated documentation
    pub output_dir: PathBuf,
    /// Whether to generate README
    pub include_readme: bool,
    /// Whether to generate CLI reference
    pub include_cli_reference: bool,
    /// Whether to generate architecture documentation
    pub include_architecture: bool,
    /// Whether to generate API documentation
    pub include_api_docs: bool,
    /// Optional template directory
    pub template_dir: Option<PathBuf>,
}

impl DocumentationConfig {
    /// Create a new documentation configuration
    pub fn new(
        project_name: String,
        project_description: String,
        source_dir: PathBuf,
        output_dir: PathBuf,
    ) -> Self {
        Self {
            project_name,
            project_description,
            source_dir,
            output_dir,
            include_readme: true,
            include_cli_reference: true,
            include_architecture: true,
            include_api_docs: true,
            template_dir: None,
        }
    }

    /// Set whether to include README generation
    pub fn with_readme(mut self, include: bool) -> Self {
        self.include_readme = include;
        self
    }

    /// Set whether to include CLI reference generation
    pub fn with_cli_reference(mut self, include: bool) -> Self {
        self.include_cli_reference = include;
        self
    }

    /// Set whether to include architecture documentation generation
    pub fn with_architecture(mut self, include: bool) -> Self {
        self.include_architecture = include;
        self
    }

    /// Set whether to include API documentation generation
    pub fn with_api_docs(mut self, include: bool) -> Self {
        self.include_api_docs = include;
        self
    }

    /// Set the template directory
    pub fn with_template_dir(mut self, template_dir: PathBuf) -> Self {
        self.template_dir = Some(template_dir);
        self
    }

    /// Validate the configuration
    pub fn validate(&self) -> Result<(), String> {
        if self.project_name.is_empty() {
            return Err("Project name cannot be empty".to_string());
        }
        if self.project_description.is_empty() {
            return Err("Project description cannot be empty".to_string());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_config() {
        let config = DocumentationConfig::new(
            "test-project".to_string(),
            "A test project".to_string(),
            PathBuf::from("./src"),
            PathBuf::from("./docs"),
        );
        assert_eq!(config.project_name, "test-project");
        assert_eq!(config.project_description, "A test project");
        assert_eq!(config.source_dir, PathBuf::from("./src"));
        assert_eq!(config.output_dir, PathBuf::from("./docs"));
        assert!(config.include_readme);
        assert!(config.include_cli_reference);
        assert!(config.include_architecture);
        assert!(config.include_api_docs);
        assert!(config.template_dir.is_none());
    }

    #[test]
    fn test_config_builder() {
        let config = DocumentationConfig::new(
            "test-project".to_string(),
            "A test project".to_string(),
            PathBuf::from("./src"),
            PathBuf::from("./docs"),
        )
        .with_readme(false)
        .with_cli_reference(true)
        .with_template_dir(PathBuf::from("./templates"));

        assert!(!config.include_readme);
        assert!(config.include_cli_reference);
        assert!(config.template_dir.is_some());
    }

    #[test]
    fn test_validate_empty_project_name() {
        let config = DocumentationConfig::new(
            "".to_string(),
            "A test project".to_string(),
            PathBuf::from("./src"),
            PathBuf::from("./docs"),
        );
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_validate_empty_description() {
        let config = DocumentationConfig::new(
            "test-project".to_string(),
            "".to_string(),
            PathBuf::from("./src"),
            PathBuf::from("./docs"),
        );
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_validate_valid_config() {
        let config = DocumentationConfig::new(
            "test-project".to_string(),
            "A test project".to_string(),
            PathBuf::from("./src"),
            PathBuf::from("./docs"),
        );
        assert!(config.validate().is_ok());
    }
}
