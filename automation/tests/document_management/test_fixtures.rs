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

