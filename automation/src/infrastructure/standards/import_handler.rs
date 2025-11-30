use crate::infrastructure::standards::{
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
    pub fn new(cache_dir: &Path) -> Self {
        Self {
            cache_dir: cache_dir.to_path_buf(),
        }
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
            .map_err(|e| {
                ImportError::ParseError(format!("Failed to parse {}: {}", file_path, e))
            })?;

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
        let _raw_url = if repo_url.contains("github.com") {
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
    pub fn import_from_library(
        &self,
        library_name: &str,
        standard_id: &str,
    ) -> ImportResult<StandardDefinition> {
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
            let json_path = standard_file_json.to_str().ok_or_else(|| {
                ImportError::FileReadError("Invalid UTF-8 in JSON file path".to_string())
            })?;
            return self.import_from_local_file(json_path);
        }

        let yaml_path = standard_file.to_str().ok_or_else(|| {
            ImportError::FileReadError("Invalid UTF-8 in YAML file path".to_string())
        })?;
        self.import_from_local_file(yaml_path)
    }

    /// Import a standard from any source
    pub fn import_standard(
        &self,
        source: ImportSource,
        source_url: &str,
        file_path: Option<&str>,
    ) -> ImportResult<StandardDefinition> {
        match source {
            ImportSource::Local => self.import_from_local_file(source_url),
            ImportSource::Remote => {
                let file_path = file_path.ok_or(ImportError::InvalidImportSource)?;
                self.import_from_remote_repository(source_url, file_path)
            },
            ImportSource::Library => {
                let file_path = file_path.ok_or(ImportError::InvalidImportSource)?;
                self.import_from_library(source_url, file_path)
            },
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
