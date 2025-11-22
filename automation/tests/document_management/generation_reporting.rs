#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_document_usage_creation() {
        let metadata = DocumentMetadata {
            id: "doc-1".to_string(),
            project_id: "proj-1".to_string(),
            name: "requirements.md".to_string(),
            document_type: "requirement".to_string(),
            mime_type: "text/markdown".to_string(),
            size: 1024,
            uploaded_at: chrono::Utc::now().to_rfc3339(),
            updated_at: chrono::Utc::now().to_rfc3339(),
            uploaded_by: "user-1".to_string(),
            storage_reference: "ref-1".to_string(),
            checksum: "abc123".to_string(),
            description: None,
        };

        let usage = DocumentUsage::new(&metadata);

        assert_eq!(usage.document_id, "doc-1");
        assert_eq!(usage.document_name, "requirements.md");
        assert!(usage.included);
        assert_eq!(usage.reference_count, 0);
    }

    #[test]
    fn test_generation_report_creation() {
        let report = GenerationReport::new("proj-1".to_string());

        assert_eq!(report.project_id, "proj-1");
        assert_eq!(report.status, GenerationStatus::Success);
        assert_eq!(report.total_files_generated, 0);
    }

    #[test]
    fn test_generation_status_description() {
        assert_eq!(
            GenerationStatus::Success.description(),
            "Generation completed successfully"
        );
        assert_eq!(
            GenerationStatus::FallbackUsed.description(),
            "Generation used fallback context"
        );
    }

    #[test]
    fn test_generation_report_statistics() {
        let mut report = GenerationReport::new("proj-1".to_string());

        let metadata = DocumentMetadata {
            id: "doc-1".to_string(),
            project_id: "proj-1".to_string(),
            name: "requirements.md".to_string(),
            document_type: "requirement".to_string(),
            mime_type: "text/markdown".to_string(),
            size: 1024,
            uploaded_at: chrono::Utc::now().to_rfc3339(),
            updated_at: chrono::Utc::now().to_rfc3339(),
            uploaded_by: "user-1".to_string(),
            storage_reference: "ref-1".to_string(),
            checksum: "abc123".to_string(),
            description: None,
        };

        let mut usage = DocumentUsage::new(&metadata);
        usage.add_reference("Section 1".to_string());
        usage.add_reference("Section 2".to_string());

        report.add_document_usage(usage);
        report.total_files_generated = 5;
        report.files_with_context = 3;

        let stats = report.get_statistics();

        assert_eq!(stats.total_documents, 1);
        assert_eq!(stats.included_documents, 1);
        assert_eq!(stats.total_references, 2);
        assert_eq!(stats.files_generated, 5);
        assert_eq!(stats.files_with_context, 3);
    }

    #[test]
    fn test_document_context_comment_generator() {
        let report = GenerationReport::new("proj-1".to_string());

        let header = DocumentContextCommentGenerator::generate_header_comment(&report);

        assert!(header.contains("Generated Code with Document Context"));
        assert!(header.contains(&report.generation_id));

        let inline = DocumentContextCommentGenerator::generate_inline_comment(
            "requirements.md",
            "Section 1",
        );

        assert!(inline.contains("requirements.md"));
        assert!(inline.contains("Section 1"));
    }
}

