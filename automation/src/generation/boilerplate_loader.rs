//! Boilerplate loader for loading boilerplates from filesystem
//!
//! Handles discovery, loading, and validation of boilerplates from the workspace.

use crate::generation::{Boilerplate, BoilerplateFile, GenerationError, GenerationResult};
use std::fs;
use std::path::Path;

/// Boilerplate loader
pub struct BoilerplateLoader;

impl BoilerplateLoader {
    /// Load boilerplate from directory
    pub fn load_from_dir(boilerplate_dir: &Path) -> GenerationResult<Boilerplate> {
        // Check if directory exists
        if !boilerplate_dir.exists() {
            return Err(GenerationError::boilerplate_not_found(format!(
                "Boilerplate directory not found: {}",
                boilerplate_dir.display()
            )));
        }

        // Load boilerplate.yaml or boilerplate.json
        let boilerplate_config = Self::load_config(boilerplate_dir)?;

        // Load all files from the boilerplate directory
        let files = Self::load_files(boilerplate_dir)?;

        let mut boilerplate = boilerplate_config;
        boilerplate.files = files;

        // Validate boilerplate
        boilerplate.validate()?;

        Ok(boilerplate)
    }

    /// Load boilerplate configuration from YAML or JSON
    fn load_config(boilerplate_dir: &Path) -> GenerationResult<Boilerplate> {
        // Try loading boilerplate.yaml first
        let yaml_path = boilerplate_dir.join("boilerplate.yaml");
        if yaml_path.exists() {
            let content = fs::read_to_string(&yaml_path)
                .map_err(|e| GenerationError::boilerplate(format!(
                    "Failed to read boilerplate.yaml: {}",
                    e
                )))?;

            let boilerplate: Boilerplate = serde_yaml::from_str(&content)
                .map_err(|e| GenerationError::boilerplate(format!(
                    "Failed to parse boilerplate.yaml: {}",
                    e
                )))?;

            return Ok(boilerplate);
        }

        // Try loading boilerplate.json
        let json_path = boilerplate_dir.join("boilerplate.json");
        if json_path.exists() {
            let content = fs::read_to_string(&json_path)
                .map_err(|e| GenerationError::boilerplate(format!(
                    "Failed to read boilerplate.json: {}",
                    e
                )))?;

            let boilerplate: Boilerplate = serde_json::from_str(&content)
                .map_err(|e| GenerationError::boilerplate(format!(
                    "Failed to parse boilerplate.json: {}",
                    e
                )))?;

            return Ok(boilerplate);
        }

        Err(GenerationError::boilerplate(
            "No boilerplate.yaml or boilerplate.json found".to_string(),
        ))
    }

    /// Load all files from boilerplate directory
    fn load_files(boilerplate_dir: &Path) -> GenerationResult<Vec<BoilerplateFile>> {
        let mut files = Vec::new();

        // Walk through directory, excluding config files
        Self::walk_directory(boilerplate_dir, boilerplate_dir, &mut files)?;

        Ok(files)
    }

    /// Recursively walk directory and collect files
    fn walk_directory(
        root_dir: &Path,
        current_dir: &Path,
        files: &mut Vec<BoilerplateFile>,
    ) -> GenerationResult<()> {
        for entry in fs::read_dir(current_dir)
            .map_err(|e| GenerationError::boilerplate(format!(
                "Failed to read directory: {}",
                e
            )))? {
            let entry = entry.map_err(|e| GenerationError::boilerplate(format!(
                "Failed to read directory entry: {}",
                e
            )))?;

            let path = entry.path();
            let file_name = entry.file_name();
            let file_name_str = file_name.to_string_lossy();

            // Skip config files and hidden files
            if file_name_str.starts_with("boilerplate.")
                || file_name_str.starts_with(".")
                || file_name_str == "node_modules"
                || file_name_str == "target"
            {
                continue;
            }

            if path.is_dir() {
                Self::walk_directory(root_dir, &path, files)?;
            } else if path.is_file() {
                // Get relative path from root
                let relative_path = path
                    .strip_prefix(root_dir)
                    .map_err(|e| GenerationError::boilerplate(format!(
                        "Failed to get relative path: {}",
                        e
                    )))?;

                // Read file content
                let content = fs::read_to_string(&path)
                    .map_err(|e| GenerationError::boilerplate(format!(
                        "Failed to read file {}: {}",
                        path.display(),
                        e
                    )))?;

                // Determine if file is a template (contains {{...}})
                let is_template = content.contains("{{") && content.contains("}}");

                let mut file = BoilerplateFile::new(
                    relative_path.to_string_lossy().to_string(),
                    content,
                );

                if is_template {
                    file = file.as_template();
                }

                files.push(file);
            }
        }

        Ok(())
    }

    /// Discover all boilerplates in a directory
    pub fn discover_boilerplates(boilerplates_dir: &Path) -> GenerationResult<Vec<Boilerplate>> {
        let mut boilerplates = Vec::new();

        if !boilerplates_dir.exists() {
            return Ok(boilerplates);
        }

        for entry in fs::read_dir(boilerplates_dir)
            .map_err(|e| GenerationError::boilerplate(format!(
                "Failed to read boilerplates directory: {}",
                e
            )))? {
            let entry = entry.map_err(|e| GenerationError::boilerplate(format!(
                "Failed to read directory entry: {}",
                e
            )))?;

            let path = entry.path();

            if path.is_dir() {
                match Self::load_from_dir(&path) {
                    Ok(boilerplate) => boilerplates.push(boilerplate),
                    Err(e) => {
                        // Log error but continue discovering other boilerplates
                        eprintln!("Failed to load boilerplate from {}: {}", path.display(), e);
                    }
                }
            }
        }

        Ok(boilerplates)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_load_boilerplate_from_yaml() {
        let temp_dir = TempDir::new().unwrap();
        let boilerplate_dir = temp_dir.path();

        // Create boilerplate.yaml
        let yaml_content = r#"
name: test-boilerplate
version: 1.0.0
boilerplate_type: test
description: Test boilerplate
tags:
  - test
compatibility:
  framework: null
  language: null
  min_version: null
  max_version: null
  constraints: []
files: []
"#;
        fs::write(boilerplate_dir.join("boilerplate.yaml"), yaml_content).unwrap();

        // Create a test file
        fs::write(boilerplate_dir.join("test.txt"), "Hello {{name}}").unwrap();

        let boilerplate = BoilerplateLoader::load_from_dir(boilerplate_dir).unwrap();
        assert_eq!(boilerplate.name, "test-boilerplate");
        assert_eq!(boilerplate.version, "1.0.0");
        assert_eq!(boilerplate.files.len(), 1);
    }

    #[test]
    fn test_load_boilerplate_missing_config() {
        let temp_dir = TempDir::new().unwrap();
        let boilerplate_dir = temp_dir.path();

        let result = BoilerplateLoader::load_from_dir(boilerplate_dir);
        assert!(result.is_err());
    }

    #[test]
    fn test_discover_boilerplates() {
        let temp_dir = TempDir::new().unwrap();
        let boilerplates_dir = temp_dir.path();

        // Create first boilerplate
        let bp1_dir = boilerplates_dir.join("bp1");
        fs::create_dir(&bp1_dir).unwrap();
        let yaml_content = r#"
name: bp1
version: 1.0.0
boilerplate_type: test
tags: []
compatibility:
  framework: null
  language: null
  min_version: null
  max_version: null
  constraints: []
files: []
"#;
        fs::write(bp1_dir.join("boilerplate.yaml"), yaml_content).unwrap();

        // Create second boilerplate
        let bp2_dir = boilerplates_dir.join("bp2");
        fs::create_dir(&bp2_dir).unwrap();
        fs::write(bp2_dir.join("boilerplate.yaml"), yaml_content.replace("bp1", "bp2")).unwrap();

        let boilerplates = BoilerplateLoader::discover_boilerplates(boilerplates_dir).unwrap();
        assert_eq!(boilerplates.len(), 2);
    }
}
