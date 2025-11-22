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

