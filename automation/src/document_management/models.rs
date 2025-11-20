//! Document Management Data Models

use crate::core::workspace::WorkspaceIdentity;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Document metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentMetadata {
    /// Unique document identifier
    pub id: String,
    /// Project identifier
    pub project_id: String,
    /// Document name
    pub name: String,
    /// Document type
    pub document_type: String,
    /// MIME type
    pub mime_type: String,
    /// File size in bytes
    pub size: u64,
    /// Upload timestamp (ISO 8601)
    pub uploaded_at: String,
    /// Last update timestamp (ISO 8601)
    pub updated_at: String,
    /// User who uploaded the document
    pub uploaded_by: String,
    /// Storage reference (path or URL)
    pub storage_reference: String,
    /// SHA-256 checksum for integrity verification
    pub checksum: String,
    /// Optional description
    pub description: Option<String>,
}

impl DocumentMetadata {
    /// Create new document metadata
    pub fn new(
        project_id: impl Into<String>,
        name: impl Into<String>,
        document_type: impl Into<String>,
        mime_type: impl Into<String>,
        size: u64,
        uploaded_by: impl Into<String>,
        storage_reference: impl Into<String>,
        checksum: impl Into<String>,
    ) -> Self {
        let now = chrono::Utc::now().to_rfc3339();
        DocumentMetadata {
            id: Uuid::new_v4().to_string(),
            project_id: project_id.into(),
            name: name.into(),
            document_type: document_type.into(),
            mime_type: mime_type.into(),
            size,
            uploaded_at: now.clone(),
            updated_at: now,
            uploaded_by: uploaded_by.into(),
            storage_reference: storage_reference.into(),
            checksum: checksum.into(),
            description: None,
        }
    }

    /// Set description
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Validate metadata
    pub fn validate(&self) -> crate::document_management::DocumentResult<()> {
        if self.name.is_empty() {
            return Err(crate::document_management::DocumentError::validation_error(
                "Document name cannot be empty",
            ));
        }
        if self.size == 0 {
            return Err(crate::document_management::DocumentError::empty_file());
        }
        if self.checksum.is_empty() {
            return Err(crate::document_management::DocumentError::validation_error(
                "Checksum cannot be empty",
            ));
        }
        Ok(())
    }
}

/// Document content with metadata
#[derive(Debug, Clone)]
pub struct DocumentContent {
    /// Document metadata
    pub metadata: DocumentMetadata,
    /// Document content bytes
    pub content: Vec<u8>,
    /// Content encoding
    pub encoding: String,
}

impl DocumentContent {
    /// Create new document content
    pub fn new(metadata: DocumentMetadata, content: Vec<u8>) -> Self {
        DocumentContent {
            metadata,
            content,
            encoding: "utf-8".to_string(),
        }
    }

    /// Get content as string (for text documents)
    pub fn as_string(&self) -> crate::document_management::DocumentResult<String> {
        String::from_utf8(self.content.clone()).map_err(|e| {
            crate::document_management::DocumentError::corrupted_document(format!(
                "Failed to decode document content: {}",
                e
            ))
        })
    }

    /// Validate content integrity using checksum
    pub fn validate_checksum(&self) -> crate::document_management::DocumentResult<()> {
        let calculated = calculate_sha256(&self.content);
        if calculated != self.metadata.checksum {
            return Err(crate::document_management::DocumentError::corrupted_document(
                format!(
                    "Checksum mismatch: expected {}, got {}",
                    self.metadata.checksum, calculated
                ),
            ));
        }
        Ok(())
    }
}

/// Audit event types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AuditEventType {
    /// Document uploaded
    Upload,
    /// Document accessed
    Access,
    /// Document used in generation
    Usage,
    /// Document deleted
    Deletion,
    /// Document updated
    Update,
}

impl AuditEventType {
    /// Convert to string representation
    pub fn as_str(&self) -> &'static str {
        match self {
            AuditEventType::Upload => "upload",
            AuditEventType::Access => "access",
            AuditEventType::Usage => "usage",
            AuditEventType::Deletion => "deletion",
            AuditEventType::Update => "update",
        }
    }
}

impl std::fmt::Display for AuditEventType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Audit event for document operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEvent {
    /// Unique event identifier
    pub id: String,
    /// Event timestamp (ISO 8601)
    pub timestamp: String,
    /// Event type
    pub event_type: String,
    /// Document identifier
    pub document_id: String,
    /// Project identifier
    pub project_id: String,
    /// User who performed the action
    pub user_id: String,
    /// Generation identifier (optional, for usage events)
    pub generation_id: Option<String>,
    /// Additional event details
    pub details: HashMap<String, String>,
    /// IP address (optional)
    pub ip_address: Option<String>,
}

impl AuditEvent {
    /// Create new audit event
    pub fn new(
        event_type: AuditEventType,
        document_id: impl Into<String>,
        project_id: impl Into<String>,
        user_id: impl Into<String>,
    ) -> Self {
        let now = chrono::Utc::now().to_rfc3339();
        AuditEvent {
            id: Uuid::new_v4().to_string(),
            timestamp: now,
            event_type: event_type.as_str().to_string(),
            document_id: document_id.into(),
            project_id: project_id.into(),
            user_id: user_id.into(),
            generation_id: None,
            details: HashMap::new(),
            ip_address: None,
        }
    }

    /// Set generation ID
    pub fn with_generation_id(mut self, generation_id: impl Into<String>) -> Self {
        self.generation_id = Some(generation_id.into());
        self
    }

    /// Set IP address
    pub fn with_ip_address(mut self, ip_address: impl Into<String>) -> Self {
        self.ip_address = Some(ip_address.into());
        self
    }

    /// Add detail
    pub fn with_detail(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.details.insert(key.into(), value.into());
        self
    }

    /// Validate audit event
    pub fn validate(&self) -> crate::document_management::DocumentResult<()> {
        if self.document_id.is_empty() {
            return Err(crate::document_management::DocumentError::validation_error(
                "Document ID cannot be empty",
            ));
        }
        if self.project_id.is_empty() {
            return Err(crate::document_management::DocumentError::validation_error(
                "Project ID cannot be empty",
            ));
        }
        if self.user_id.is_empty() {
            return Err(crate::document_management::DocumentError::validation_error(
                "User ID cannot be empty",
            ));
        }
        Ok(())
    }
}

/// Project metadata extension for document references
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectDocumentMetadata {
    /// Document references
    pub references: Vec<DocumentMetadata>,
    /// Last update timestamp (ISO 8601)
    pub last_updated: String,
    /// Total size of all documents in bytes
    pub total_size: u64,
    /// Number of documents
    pub document_count: usize,
}

impl ProjectDocumentMetadata {
    /// Create new project document metadata
    pub fn new() -> Self {
        let now = chrono::Utc::now().to_rfc3339();
        ProjectDocumentMetadata {
            references: Vec::new(),
            last_updated: now,
            total_size: 0,
            document_count: 0,
        }
    }

    /// Add document reference
    pub fn add_reference(&mut self, metadata: DocumentMetadata) {
        self.total_size += metadata.size;
        self.document_count += 1;
        self.references.push(metadata);
        self.last_updated = chrono::Utc::now().to_rfc3339();
    }

    /// Remove document reference by ID
    pub fn remove_reference(&mut self, document_id: &str) -> Option<DocumentMetadata> {
        if let Some(pos) = self.references.iter().position(|d| d.id == document_id) {
            let removed = self.references.remove(pos);
            self.total_size = self.total_size.saturating_sub(removed.size);
            self.document_count = self.document_count.saturating_sub(1);
            self.last_updated = chrono::Utc::now().to_rfc3339();
            Some(removed)
        } else {
            None
        }
    }

    /// Get document reference by ID
    pub fn get_reference(&self, document_id: &str) -> Option<&DocumentMetadata> {
        self.references.iter().find(|d| d.id == document_id)
    }

    /// Validate metadata
    pub fn validate(&self) -> crate::document_management::DocumentResult<()> {
        if self.document_count != self.references.len() {
            return Err(crate::document_management::DocumentError::metadata_error(
                "Document count mismatch",
            ));
        }

        let mut total = 0u64;
        for doc in &self.references {
            doc.validate()?;
            total += doc.size;
        }

        if total != self.total_size {
            return Err(crate::document_management::DocumentError::metadata_error(
                "Total size mismatch",
            ));
        }

        Ok(())
    }
}

impl Default for ProjectDocumentMetadata {
    fn default() -> Self {
        Self::new()
    }
}

/// Calculate SHA-256 checksum
fn calculate_sha256(data: &[u8]) -> String {
    use sha2::{Sha256, Digest};
    let mut hasher = Sha256::new();
    hasher.update(data);
    format!("{:x}", hasher.finalize())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_document_metadata_creation() {
        let metadata = DocumentMetadata::new(
            "proj-1",
            "requirements.md",
            "requirement",
            "text/markdown",
            1024,
            "user-1",
            "/storage/doc-1",
            "abc123",
        );

        assert_eq!(metadata.project_id, "proj-1");
        assert_eq!(metadata.name, "requirements.md");
        assert_eq!(metadata.size, 1024);
        assert!(!metadata.id.is_empty());
    }

    #[test]
    fn test_document_metadata_validation() {
        let metadata = DocumentMetadata::new(
            "proj-1",
            "requirements.md",
            "requirement",
            "text/markdown",
            1024,
            "user-1",
            "/storage/doc-1",
            "abc123",
        );

        assert!(metadata.validate().is_ok());
    }

    #[test]
    fn test_audit_event_creation() {
        let event = AuditEvent::new(
            AuditEventType::Upload,
            "doc-1",
            "proj-1",
            "user-1",
        );

        assert_eq!(event.event_type, "upload");
        assert_eq!(event.document_id, "doc-1");
        assert_eq!(event.project_id, "proj-1");
    }

    #[test]
    fn test_project_document_metadata() {
        let mut proj_meta = ProjectDocumentMetadata::new();
        assert_eq!(proj_meta.document_count, 0);

        let doc = DocumentMetadata::new(
            "proj-1",
            "requirements.md",
            "requirement",
            "text/markdown",
            1024,
            "user-1",
            "/storage/doc-1",
            "abc123",
        );

        proj_meta.add_reference(doc.clone());
        assert_eq!(proj_meta.document_count, 1);
        assert_eq!(proj_meta.total_size, 1024);

        proj_meta.remove_reference(&doc.id);
        assert_eq!(proj_meta.document_count, 0);
        assert_eq!(proj_meta.total_size, 0);
    }
}
