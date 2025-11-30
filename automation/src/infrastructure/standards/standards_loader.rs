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
    pub fn new(config_path: &Path) -> Self {
        Self {
            config_path: config_path.to_path_buf(),
        }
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
    fn load_from_directory(
        &self,
        dir: &Path,
    ) -> StandardsEnforcementResult<Vec<StandardDefinition>> {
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
            let extension = path.extension().and_then(|ext| ext.to_str()).unwrap_or("");

            if extension == "yaml" || extension == "yml" || extension == "json" {
                match self.load_single_file(&path) {
                    Ok(mut file_standards) => standards.append(&mut file_standards),
                    Err(e) => {
                        // Log error but continue loading other files
                        eprintln!(
                            "Warning: Failed to load standards from {}: {}",
                            path.display(),
                            e
                        );
                    },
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
        ConfigurationParser::parse_standard_file(path)
            .map(|standard| vec![standard])
            .map_err(|_| {
                // If it fails, it might be a collection of standards
                // For now, return error
                StandardsEnforcementError::ConfigurationParseError(format!(
                    "Failed to parse standards from file: {}",
                    path.display()
                ))
            })
    }

    /// Load standards from YAML content string
    pub fn load_from_yaml(
        &self,
        content: &str,
    ) -> StandardsEnforcementResult<Vec<StandardDefinition>> {
        // Try to parse as a single standard
        ConfigurationParser::parse_standard_yaml(content)
            .map(|standard| vec![standard])
            .map_err(|e| {
                StandardsEnforcementError::ConfigurationParseError(format!(
                    "Failed to parse YAML standards: {}",
                    e
                ))
            })
    }

    /// Load standards from JSON content string
    pub fn load_from_json(
        &self,
        content: &str,
    ) -> StandardsEnforcementResult<Vec<StandardDefinition>> {
        // Try to parse as a single standard
        ConfigurationParser::parse_standard_json(content)
            .map(|standard| vec![standard])
            .map_err(|e| {
                StandardsEnforcementError::ConfigurationParseError(format!(
                    "Failed to parse JSON standards: {}",
                    e
                ))
            })
    }

    /// Load standards into a registry
    pub fn load_into_registry(&self) -> StandardsEnforcementResult<InMemoryStandardsRegistry> {
        let standards = self.load_from_file()?;
        InMemoryStandardsRegistry::with_standards(&standards)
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
