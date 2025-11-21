use super::config_parser::ConfigurationParser;
use super::configuration::StandardDefinition;
use super::errors::{StandardsEnforcementError, StandardsEnforcementResult};
use super::registry::InMemoryStandardsRegistry;
use std::path::{Path, PathBuf};

/// Loads standards from YAML configuration files
pub struct StandardsConfigLoader {
    config_path: PathBuf,
}

impl StandardsConfigLoader {
    /// Create a new standards loader with a configuration path
    pub fn new(config_path: PathBuf) -> Self {
        Self { config_path }
    }

    /// Load standards from a YAML configuration file
    pub fn load_from_file(&self) -> StandardsEnforcementResult<Vec<StandardDefinition>> {
        if !self.config_path.exists() {
            return Err(StandardsEnforcementError::ConfigurationNotFound(format!(
                "Configuration file not found: {}",
                self.config_path.display()
            )));
        }

        // Check if it's a directory (standards directory)
        if self.config_path.is_dir() {
            return self.load_from_directory(&self.config_path);
        }

        // Load single file
        self.load_single_file(&self.config_path)
    }

    /// Load standards from a directory containing YAML files
    fn load_from_directory(&self, dir: &Path) -> StandardsEnforcementResult<Vec<StandardDefinition>> {
        let mut standards = Vec::new();

        // Read all YAML files in the directory
        let entries = std::fs::read_dir(dir).map_err(|e| {
            StandardsEnforcementError::ConfigurationNotFound(format!(
                "Failed to read directory {}: {}",
                dir.display(),
                e
            ))
        })?;

        for entry in entries {
            let entry = entry.map_err(|e| {
                StandardsEnforcementError::ConfigurationNotFound(format!(
                    "Failed to read directory entry: {}",
                    e
                ))
            })?;

            let path = entry.path();

            // Skip directories
            if path.is_dir() {
                continue;
            }

            // Only process YAML files
            let extension = path
                .extension()
                .and_then(|ext| ext.to_str())
                .unwrap_or("");

            if extension == "yaml" || extension == "yml" || extension == "json" {
                match self.load_single_file(&path) {
                    Ok(mut file_standards) => standards.append(&mut file_standards),
                    Err(e) => {
                        // Log error but continue loading other files
                        eprintln!("Warning: Failed to load standards from {}: {}", path.display(), e);
                    }
                }
            }
        }

        if standards.is_empty() {
            return Err(StandardsEnforcementError::ConfigurationNotFound(format!(
                "No standards found in directory: {}",
                dir.display()
            )));
        }

        Ok(standards)
    }

    /// Load standards from a single file
    fn load_single_file(&self, path: &Path) -> StandardsEnforcementResult<Vec<StandardDefinition>> {
        // Try to parse as a single standard
        match ConfigurationParser::parse_standard_file(path) {
            Ok(standard) => Ok(vec![standard]),
            Err(_) => {
                // If it fails, it might be a collection of standards
                // For now, return error
                Err(StandardsEnforcementError::ConfigurationParseError(format!(
                    "Failed to parse standards from file: {}",
                    path.display()
                )))
            }
        }
    }

    /// Load standards from YAML content string
    pub fn load_from_yaml(&self, content: &str) -> StandardsEnforcementResult<Vec<StandardDefinition>> {
        // Try to parse as a single standard
        match ConfigurationParser::parse_standard_yaml(content) {
            Ok(standard) => Ok(vec![standard]),
            Err(e) => Err(StandardsEnforcementError::ConfigurationParseError(format!(
                "Failed to parse YAML standards: {}",
                e
            ))),
        }
    }

    /// Load standards from JSON content string
    pub fn load_from_json(&self, content: &str) -> StandardsEnforcementResult<Vec<StandardDefinition>> {
        // Try to parse as a single standard
        match ConfigurationParser::parse_standard_json(content) {
            Ok(standard) => Ok(vec![standard]),
            Err(e) => Err(StandardsEnforcementError::ConfigurationParseError(format!(
                "Failed to parse JSON standards: {}",
                e
            ))),
        }
    }

    /// Load standards into a registry
    pub fn load_into_registry(
        &self,
    ) -> StandardsEnforcementResult<InMemoryStandardsRegistry> {
        let standards = self.load_from_file()?;
        InMemoryStandardsRegistry::with_standards(standards)
    }

    /// Validate configuration structure
    pub fn validate_configuration(&self) -> StandardsEnforcementResult<()> {
        if !self.config_path.exists() {
            return Err(StandardsEnforcementError::ConfigurationNotFound(format!(
                "Configuration path does not exist: {}",
                self.config_path.display()
            )));
        }

        // Try to load standards to validate structure
        self.load_from_file()?;
        Ok(())
    }

    /// Get the configuration path
    pub fn config_path(&self) -> &Path {
        &self.config_path
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::configuration::{StandardCategory, StandardRuleDefinition, Severity};
    use tempfile::TempDir;

    fn create_test_standard_yaml() -> String {
        r#"
id: naming
name: Naming Conventions
description: Test naming standard
category: naming
version: 1.0.0
author: test
license: MIT
rules:
  - id: rule1
    name: Test Rule
    description: A test rule
    pattern: "^[a-z]+$"
    severity: warning
    auto_fixable: false
tags:
  - typescript
"#
        .to_string()
    }

    #[test]
    fn test_load_from_yaml_string() {
        let temp_dir = TempDir::new().unwrap();
        let loader = StandardsConfigLoader::new(temp_dir.path().to_path_buf());

        let yaml = create_test_standard_yaml();
        let standards = loader.load_from_yaml(&yaml).unwrap();

        assert_eq!(standards.len(), 1);
        assert_eq!(standards[0].id, "naming");
    }

    #[test]
    fn test_load_from_yaml_file() {
        let temp_dir = TempDir::new().unwrap();
        let config_file = temp_dir.path().join("standards.yaml");

        let yaml = create_test_standard_yaml();
        std::fs::write(&config_file, yaml).unwrap();

        let loader = StandardsConfigLoader::new(config_file);
        let standards = loader.load_from_file().unwrap();

        assert_eq!(standards.len(), 1);
        assert_eq!(standards[0].id, "naming");
    }

    #[test]
    fn test_load_from_directory() {
        let temp_dir = TempDir::new().unwrap();

        // Create multiple standard files
        let yaml1 = create_test_standard_yaml();
        std::fs::write(temp_dir.path().join("naming.yaml"), yaml1).unwrap();

        let yaml2 = r#"
id: formatting
name: Formatting Rules
description: Test formatting standard
category: formatting
version: 1.0.0
author: test
license: MIT
rules:
  - id: rule1
    name: Line Length
    description: Max line length
    pattern: "^.{1,120}$"
    severity: warning
    auto_fixable: false
tags:
  - typescript
"#;
        std::fs::write(temp_dir.path().join("formatting.yaml"), yaml2).unwrap();

        let loader = StandardsConfigLoader::new(temp_dir.path().to_path_buf());
        let standards = loader.load_from_file().unwrap();

        assert_eq!(standards.len(), 2);
        let ids: Vec<_> = standards.iter().map(|s| s.id.as_str()).collect();
        assert!(ids.contains(&"naming"));
        assert!(ids.contains(&"formatting"));
    }

    #[test]
    fn test_load_nonexistent_file() {
        let loader = StandardsConfigLoader::new(PathBuf::from("/nonexistent/path.yaml"));
        let result = loader.load_from_file();
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_configuration_success() {
        let temp_dir = TempDir::new().unwrap();
        let config_file = temp_dir.path().join("standards.yaml");

        let yaml = create_test_standard_yaml();
        std::fs::write(&config_file, yaml).unwrap();

        let loader = StandardsConfigLoader::new(config_file);
        let result = loader.validate_configuration();
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_configuration_failure() {
        let loader = StandardsConfigLoader::new(PathBuf::from("/nonexistent/path.yaml"));
        let result = loader.validate_configuration();
        assert!(result.is_err());
    }

    #[test]
    fn test_load_into_registry() {
        let temp_dir = TempDir::new().unwrap();
        let config_file = temp_dir.path().join("standards.yaml");

        let yaml = create_test_standard_yaml();
        std::fs::write(&config_file, yaml).unwrap();

        use crate::standards::registry::StandardsRegistry;
        
        let loader = StandardsConfigLoader::new(config_file);
        let registry = loader.load_into_registry().unwrap();

        assert_eq!(registry.count().unwrap(), 1);
        let standard = registry.get_standard("naming").unwrap();
        assert_eq!(standard.name, "Naming Conventions");
    }

    #[test]
    fn test_load_invalid_yaml() {
        let temp_dir = TempDir::new().unwrap();
        let loader = StandardsConfigLoader::new(temp_dir.path().to_path_buf());

        let invalid_yaml = "invalid: [yaml: content:";
        let result = loader.load_from_yaml(invalid_yaml);
        assert!(result.is_err());
    }

    #[test]
    fn test_skip_non_yaml_files() {
        let temp_dir = TempDir::new().unwrap();

        // Create a YAML file
        let yaml = create_test_standard_yaml();
        std::fs::write(temp_dir.path().join("standards.yaml"), yaml).unwrap();

        // Create a non-YAML file
        std::fs::write(temp_dir.path().join("readme.txt"), "This is not a standard").unwrap();

        let loader = StandardsConfigLoader::new(temp_dir.path().to_path_buf());
        let standards = loader.load_from_file().unwrap();

        // Should only load the YAML file
        assert_eq!(standards.len(), 1);
        assert_eq!(standards[0].id, "naming");
    }
}
