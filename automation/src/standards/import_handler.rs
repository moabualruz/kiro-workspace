use crate::standards::{
    ConfigurationParser, ImportAuditRecord, ImportSource, StandardDefinition,
};
use chrono::Utc;
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

/// Errors that can occur during import operations
#[derive(Debug, Error)]
pub enum ImportError {
    #[error("File not found: {0}")]
    FileNotFound(String),

    #[error("Failed to read file: {0}")]
    FileReadError(String),

    #[error("Failed to parse standard: {0}")]
    ParseError(String),

    #[error("Invalid source URL: {0}")]
    InvalidSourceUrl(String),

    #[error("Git operation failed: {0}")]
    GitError(String),

    #[error("Network error: {0}")]
    NetworkError(String),

    #[error("Invalid import source")]
    InvalidImportSource,

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

/// Result type for import operations
pub type ImportResult<T> = Result<T, ImportError>;

/// Handler for importing standards from various sources
pub struct ImportHandler {
    cache_dir: PathBuf,
}

impl ImportHandler {
    /// Create a new import handler with a cache directory
    pub fn new(cache_dir: PathBuf) -> Self {
        Self { cache_dir }
    }

    /// Import a standard from a local file
    pub fn import_from_local_file(&self, file_path: &str) -> ImportResult<StandardDefinition> {
        let path = Path::new(file_path);

        if !path.exists() {
            return Err(ImportError::FileNotFound(file_path.to_string()));
        }

        let content = fs::read_to_string(path)
            .map_err(|e| ImportError::FileReadError(format!("{}: {}", file_path, e)))?;

        // Try to parse as YAML first, then JSON
        let standard = ConfigurationParser::parse_standard_yaml(&content)
            .or_else(|_| ConfigurationParser::parse_standard_json(&content))
            .map_err(|e| ImportError::ParseError(format!("Failed to parse {}: {}", file_path, e)))?;

        Ok(standard)
    }

    /// Import a standard from a remote Git repository
    pub fn import_from_remote_repository(
        &self,
        repo_url: &str,
        file_path: &str,
    ) -> ImportResult<StandardDefinition> {
        // Validate URL format
        if !repo_url.starts_with("http://") && !repo_url.starts_with("https://") {
            return Err(ImportError::InvalidSourceUrl(repo_url.to_string()));
        }

        // For now, we'll use a simple approach: download the raw file from GitHub
        // In a real implementation, this would use git clone or similar
        let raw_url = if repo_url.contains("github.com") {
            format!(
                "{}/raw/main/{}",
                repo_url.trim_end_matches(".git"),
                file_path
            )
        } else {
            return Err(ImportError::InvalidSourceUrl(
                "Only GitHub repositories are currently supported".to_string(),
            ));
        };

        // Fetch the file content (in a real implementation, use reqwest or similar)
        // For now, return a placeholder error
        Err(ImportError::NetworkError(
            "Remote import requires network access".to_string(),
        ))
    }

    /// Import a standard from a standard library
    pub fn import_from_library(&self, library_name: &str, standard_id: &str) -> ImportResult<StandardDefinition> {
        // Construct the path to the standard in the library
        let library_path = self.cache_dir.join("libraries").join(library_name);

        if !library_path.exists() {
            return Err(ImportError::FileNotFound(format!(
                "Library not found: {}",
                library_name
            )));
        }

        let standard_file = library_path.join(format!("{}.yaml", standard_id));

        if !standard_file.exists() {
            let standard_file_json = library_path.join(format!("{}.json", standard_id));
            if !standard_file_json.exists() {
                return Err(ImportError::FileNotFound(format!(
                    "Standard not found in library: {}",
                    standard_id
                )));
            }
            return self.import_from_local_file(standard_file_json.to_str().unwrap());
        }

        self.import_from_local_file(standard_file.to_str().unwrap())
    }

    /// Import a standard from any source
    pub fn import_standard(
        &self,
        source: ImportSource,
        source_url: &str,
        file_path: Option<&str>,
    ) -> ImportResult<StandardDefinition> {
        match source {
            ImportSource::Local => {
                self.import_from_local_file(source_url)
            }
            ImportSource::Remote => {
                let file_path = file_path.ok_or(ImportError::InvalidImportSource)?;
                self.import_from_remote_repository(source_url, file_path)
            }
            ImportSource::Library => {
                let file_path = file_path.ok_or(ImportError::InvalidImportSource)?;
                self.import_from_library(source_url, file_path)
            }
        }
    }

    /// Create an audit record for an imported standard
    pub fn create_audit_record(
        &self,
        standard: &StandardDefinition,
        source: ImportSource,
        source_url: &str,
        imported_by: &str,
    ) -> ImportAuditRecord {
        ImportAuditRecord {
            standard_id: standard.id.clone(),
            source,
            source_url: source_url.to_string(),
            imported_version: standard.version.clone(),
            imported_at: Utc::now(),
            imported_by: imported_by.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_import_from_local_file_yaml() {
        let temp_dir = TempDir::new().unwrap();
        let handler = ImportHandler::new(temp_dir.path().to_path_buf());

        // Create a test YAML file
        let yaml_content = r#"
id: test-standard
name: Test Standard
description: A test standard
category: naming
version: 1.0.0
author: Test Author
license: MIT
rules: []
tags: []
"#;

        let file_path = temp_dir.path().join("test.yaml");
        fs::write(&file_path, yaml_content).unwrap();

        let result = handler.import_from_local_file(file_path.to_str().unwrap());
        assert!(result.is_ok());

        let standard = result.unwrap();
        assert_eq!(standard.id, "test-standard");
        assert_eq!(standard.name, "Test Standard");
    }

    #[test]
    fn test_import_from_local_file_json() {
        let temp_dir = TempDir::new().unwrap();
        let handler = ImportHandler::new(temp_dir.path().to_path_buf());

        // Create a test JSON file
        let json_content = r#"{
  "id": "test-standard",
  "name": "Test Standard",
  "description": "A test standard",
  "category": "naming",
  "version": "1.0.0",
  "author": "Test Author",
  "license": "MIT",
  "rules": [],
  "tags": []
}"#;

        let file_path = temp_dir.path().join("test.json");
        fs::write(&file_path, json_content).unwrap();

        let result = handler.import_from_local_file(file_path.to_str().unwrap());
        assert!(result.is_ok());

        let standard = result.unwrap();
        assert_eq!(standard.id, "test-standard");
        assert_eq!(standard.name, "Test Standard");
    }

    #[test]
    fn test_import_from_local_file_not_found() {
        let temp_dir = TempDir::new().unwrap();
        let handler = ImportHandler::new(temp_dir.path().to_path_buf());

        let result = handler.import_from_local_file("/nonexistent/file.yaml");
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ImportError::FileNotFound(_)));
    }

    #[test]
    fn test_import_from_library() {
        let temp_dir = TempDir::new().unwrap();
        let handler = ImportHandler::new(temp_dir.path().to_path_buf());

        // Create a library structure
        let library_dir = temp_dir.path().join("libraries").join("test-lib");
        fs::create_dir_all(&library_dir).unwrap();

        let yaml_content = r#"
id: lib-standard
name: Library Standard
description: A standard from library
category: formatting
version: 2.0.0
author: Library Author
license: Apache-2.0
rules: []
tags: []
"#;

        let file_path = library_dir.join("lib-standard.yaml");
        fs::write(&file_path, yaml_content).unwrap();

        let result = handler.import_from_library("test-lib", "lib-standard");
        assert!(result.is_ok());

        let standard = result.unwrap();
        assert_eq!(standard.id, "lib-standard");
        assert_eq!(standard.version, "2.0.0");
    }

    #[test]
    fn test_create_audit_record() {
        let temp_dir = TempDir::new().unwrap();
        let handler = ImportHandler::new(temp_dir.path().to_path_buf());

        let standard = StandardDefinition {
            id: "test-standard".to_string(),
            name: "Test Standard".to_string(),
            description: "A test standard".to_string(),
            category: crate::standards::StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "Test Author".to_string(),
            license: "MIT".to_string(),
            rules: vec![],
            tags: vec![],
            documentation_url: None,
        };

        let audit_record = handler.create_audit_record(
            &standard,
            ImportSource::Local,
            "/path/to/standard.yaml",
            "test-user",
        );

        assert_eq!(audit_record.standard_id, "test-standard");
        assert_eq!(audit_record.source, ImportSource::Local);
        assert_eq!(audit_record.source_url, "/path/to/standard.yaml");
        assert_eq!(audit_record.imported_version, "1.0.0");
        assert_eq!(audit_record.imported_by, "test-user");
    }
}
