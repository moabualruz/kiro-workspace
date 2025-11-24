//! Document Validation

use crate::infrastructure::document_management::{DocumentError, DocumentResult};

/// Document validator
pub struct DocumentValidator {
    /// Maximum file size in bytes (default: 100MB)
    max_file_size: u64,
    /// Supported MIME types
    supported_mime_types: Vec<String>,
}

impl DocumentValidator {
    /// Create new document validator with defaults
    pub fn new() -> Self {
        DocumentValidator {
            max_file_size: 100 * 1024 * 1024, // 100MB
            supported_mime_types: vec![
                "application/pdf".to_string(),
                "text/markdown".to_string(),
                "text/plain".to_string(),
                "application/json".to_string(),
                "application/yaml".to_string(),
                "text/yaml".to_string(),
                "image/png".to_string(),
                "image/svg+xml".to_string(),
            ],
        }
    }

    /// Create with custom max file size
    pub fn with_max_size(mut self, size: u64) -> Self {
        self.max_file_size = size;
        self
    }

    /// Add supported MIME type
    pub fn add_mime_type(mut self, mime_type: impl Into<String>) -> Self {
        self.supported_mime_types.push(mime_type.into());
        self
    }

    /// Validate document format
    pub fn validate_format(&self, mime_type: &str) -> DocumentResult<()> {
        if mime_type.is_empty() {
            return Err(DocumentError::invalid_format("MIME type cannot be empty"));
        }

        if !self.supported_mime_types.contains(&mime_type.to_string()) {
            return Err(DocumentError::invalid_format(format!(
                "Unsupported MIME type: {}. Supported types: {}",
                mime_type,
                self.supported_mime_types.join(", ")
            )));
        }

        Ok(())
    }

    /// Validate file size
    pub fn validate_size(&self, size: u64) -> DocumentResult<()> {
        if size == 0 {
            return Err(DocumentError::empty_file());
        }

        if size > self.max_file_size {
            return Err(DocumentError::file_size_exceeded(self.max_file_size, size));
        }

        Ok(())
    }

    /// Validate document content
    pub fn validate_content(&self, content: &[u8]) -> DocumentResult<()> {
        if content.is_empty() {
            return Err(DocumentError::empty_file());
        }

        // Check for null bytes (potential binary file issues)
        if content.contains(&0) {
            // Allow null bytes for binary formats like PDF and images
            // This is a basic check; more sophisticated validation could be added
        }

        Ok(())
    }

    /// Validate document name
    pub fn validate_name(&self, name: &str) -> DocumentResult<()> {
        if name.is_empty() {
            return Err(DocumentError::validation_error(
                "Document name cannot be empty",
            ));
        }

        if name.len() > 255 {
            return Err(DocumentError::validation_error(
                "Document name cannot exceed 255 characters",
            ));
        }

        // Check for invalid characters
        if name.contains('\0') || name.contains('/') || name.contains('\\') {
            return Err(DocumentError::validation_error(
                "Document name contains invalid characters",
            ));
        }

        Ok(())
    }

    /// Get supported MIME types
    pub fn supported_formats(&self) -> &[String] {
        &self.supported_mime_types
    }

    /// Infer MIME type from file extension
    pub fn infer_mime_type(&self, filename: &str) -> Option<String> {
        let extension = filename.split('.').next_back()?.to_lowercase();

        match extension.as_str() {
            "pdf" => Some("application/pdf".to_string()),
            "md" | "markdown" => Some("text/markdown".to_string()),
            "txt" => Some("text/plain".to_string()),
            "json" => Some("application/json".to_string()),
            "yaml" | "yml" => Some("application/yaml".to_string()),
            "png" => Some("image/png".to_string()),
            "svg" => Some("image/svg+xml".to_string()),
            _ => None,
        }
    }
}

impl Default for DocumentValidator {
    fn default() -> Self {
        Self::new()
    }
}
