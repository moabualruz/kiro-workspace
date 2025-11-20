//! Test Fixtures for Document Management

use crate::document_management::{
    DocumentMetadata, DocumentContent, AuditEvent, AuditEventType, ProjectDocumentMetadata,
};
use uuid::Uuid;

/// Test fixture for creating document metadata
pub struct DocumentMetadataFixture;

impl DocumentMetadataFixture {
    /// Create a basic document metadata
    pub fn basic() -> DocumentMetadata {
        DocumentMetadata::new(
            "test-project",
            "requirements.md",
            "requirement",
            "text/markdown",
            1024,
            "test-user",
            "storage/doc-1",
            "abc123def456",
        )
    }

    /// Create document metadata with custom project
    pub fn with_project(project_id: &str) -> DocumentMetadata {
        DocumentMetadata::new(
            project_id,
            "requirements.md",
            "requirement",
            "text/markdown",
            1024,
            "test-user",
            "storage/doc-1",
            "abc123def456",
        )
    }

    /// Create document metadata with custom name
    pub fn with_name(name: &str) -> DocumentMetadata {
        DocumentMetadata::new(
            "test-project",
            name,
            "requirement",
            "text/markdown",
            1024,
            "test-user",
            "storage/doc-1",
            "abc123def456",
        )
    }

    /// Create document metadata with custom type
    pub fn with_type(doc_type: &str) -> DocumentMetadata {
        DocumentMetadata::new(
            "test-project",
            "requirements.md",
            doc_type,
            "text/markdown",
            1024,
            "test-user",
            "storage/doc-1",
            "abc123def456",
        )
    }

    /// Create document metadata with custom MIME type
    pub fn with_mime_type(mime_type: &str) -> DocumentMetadata {
        DocumentMetadata::new(
            "test-project",
            "requirements.md",
            "requirement",
            mime_type,
            1024,
            "test-user",
            "storage/doc-1",
            "abc123def456",
        )
    }

    /// Create document metadata with custom size
    pub fn with_size(size: u64) -> DocumentMetadata {
        DocumentMetadata::new(
            "test-project",
            "requirements.md",
            "requirement",
            "text/markdown",
            size,
            "test-user",
            "storage/doc-1",
            "abc123def456",
        )
    }

    /// Create multiple documents for a project
    pub fn multiple(project_id: &str, count: usize) -> Vec<DocumentMetadata> {
        (0..count)
            .map(|i| {
                DocumentMetadata::new(
                    project_id,
                    format!("document-{}.md", i),
                    "requirement",
                    "text/markdown",
                    1024 * (i as u64 + 1),
                    "test-user",
                    format!("storage/doc-{}", i),
                    format!("checksum-{}", i),
                )
            })
            .collect()
    }
}

/// Test fixture for creating document content
pub struct DocumentContentFixture;

impl DocumentContentFixture {
    /// Create basic document content
    pub fn basic() -> DocumentContent {
        let metadata = DocumentMetadataFixture::basic();
        DocumentContent::new(metadata, b"test content".to_vec())
    }

    /// Create document content with custom metadata
    pub fn with_metadata(metadata: DocumentMetadata) -> DocumentContent {
        DocumentContent::new(metadata, b"test content".to_vec())
    }

    /// Create document content with custom content
    pub fn with_content(content: &[u8]) -> DocumentContent {
        let metadata = DocumentMetadataFixture::basic();
        DocumentContent::new(metadata, content.to_vec())
    }

    /// Create markdown document
    pub fn markdown() -> DocumentContent {
        let metadata = DocumentMetadata::new(
            "test-project",
            "requirements.md",
            "requirement",
            "text/markdown",
            100,
            "test-user",
            "storage/doc-1",
            "abc123",
        );
        let content = b"# Requirements\n\nThis is a test requirement document.".to_vec();
        DocumentContent::new(metadata, content)
    }

    /// Create JSON document
    pub fn json() -> DocumentContent {
        let metadata = DocumentMetadata::new(
            "test-project",
            "config.json",
            "specification",
            "application/json",
            100,
            "test-user",
            "storage/doc-1",
            "abc123",
        );
        let content = br#"{"version": "1.0", "name": "test"}"#.to_vec();
        DocumentContent::new(metadata, content)
    }
}

/// Test fixture for creating audit events
pub struct AuditEventFixture;

impl AuditEventFixture {
    /// Create basic audit event
    pub fn basic() -> AuditEvent {
        AuditEvent::new(
            AuditEventType::Upload,
            "doc-1",
            "proj-1",
            "user-1",
        )
    }

    /// Create upload event
    pub fn upload() -> AuditEvent {
        AuditEvent::new(
            AuditEventType::Upload,
            "doc-1",
            "proj-1",
            "user-1",
        )
    }

    /// Create access event
    pub fn access() -> AuditEvent {
        AuditEvent::new(
            AuditEventType::Access,
            "doc-1",
            "proj-1",
            "user-1",
        )
    }

    /// Create usage event
    pub fn usage() -> AuditEvent {
        AuditEvent::new(
            AuditEventType::Usage,
            "doc-1",
            "proj-1",
            "user-1",
        )
        .with_generation_id("gen-1")
    }

    /// Create deletion event
    pub fn deletion() -> AuditEvent {
        AuditEvent::new(
            AuditEventType::Deletion,
            "doc-1",
            "proj-1",
            "user-1",
        )
    }

    /// Create event with custom project
    pub fn with_project(project_id: &str) -> AuditEvent {
        AuditEvent::new(
            AuditEventType::Upload,
            "doc-1",
            project_id,
            "user-1",
        )
    }

    /// Create event with custom document
    pub fn with_document(document_id: &str) -> AuditEvent {
        AuditEvent::new(
            AuditEventType::Upload,
            document_id,
            "proj-1",
            "user-1",
        )
    }

    /// Create multiple events
    pub fn multiple(count: usize) -> Vec<AuditEvent> {
        (0..count)
            .map(|i| {
                AuditEvent::new(
                    AuditEventType::Upload,
                    format!("doc-{}", i),
                    "proj-1",
                    "user-1",
                )
            })
            .collect()
    }
}

/// Test fixture for creating project document metadata
pub struct ProjectDocumentMetadataFixture;

impl ProjectDocumentMetadataFixture {
    /// Create empty project document metadata
    pub fn empty() -> ProjectDocumentMetadata {
        ProjectDocumentMetadata::new()
    }

    /// Create with documents
    pub fn with_documents(count: usize) -> ProjectDocumentMetadata {
        let mut metadata = ProjectDocumentMetadata::new();
        for i in 0..count {
            let doc = DocumentMetadata::new(
                "proj-1",
                format!("doc-{}.md", i),
                "requirement",
                "text/markdown",
                1024,
                "user-1",
                format!("storage/doc-{}", i),
                format!("checksum-{}", i),
            );
            metadata.add_reference(doc);
        }
        metadata
    }
}

/// Test utilities
pub struct TestUtils;

impl TestUtils {
    /// Generate random document ID
    pub fn random_document_id() -> String {
        format!("doc-{}", Uuid::new_v4())
    }

    /// Generate random project ID
    pub fn random_project_id() -> String {
        format!("proj-{}", Uuid::new_v4())
    }

    /// Generate random user ID
    pub fn random_user_id() -> String {
        format!("user-{}", Uuid::new_v4())
    }

    /// Generate random generation ID
    pub fn random_generation_id() -> String {
        format!("gen-{}", Uuid::new_v4())
    }

    /// Create test content of specific size
    pub fn create_content(size: usize) -> Vec<u8> {
        vec![b'a'; size]
    }

    /// Create test content with pattern
    pub fn create_patterned_content(size: usize) -> Vec<u8> {
        let pattern = b"test pattern";
        let mut content = Vec::with_capacity(size);
        while content.len() < size {
            let remaining = size - content.len();
            let to_add = std::cmp::min(pattern.len(), remaining);
            content.extend_from_slice(&pattern[..to_add]);
        }
        content
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_document_metadata_fixture() {
        let metadata = DocumentMetadataFixture::basic();
        assert_eq!(metadata.project_id, "test-project");
        assert_eq!(metadata.name, "requirements.md");
    }

    #[test]
    fn test_document_content_fixture() {
        let content = DocumentContentFixture::basic();
        assert_eq!(content.content, b"test content");
    }

    #[test]
    fn test_audit_event_fixture() {
        let event = AuditEventFixture::basic();
        assert_eq!(event.event_type, "upload");
    }

    #[test]
    fn test_project_document_metadata_fixture() {
        let metadata = ProjectDocumentMetadataFixture::with_documents(3);
        assert_eq!(metadata.document_count, 3);
    }

    #[test]
    fn test_test_utils() {
        let doc_id = TestUtils::random_document_id();
        assert!(doc_id.starts_with("doc-"));

        let content = TestUtils::create_content(100);
        assert_eq!(content.len(), 100);
    }
}
