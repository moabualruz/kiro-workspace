#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_log_entry_creation() {
        let entry = StructuredLogEntry::new("upload", "Document uploaded");
        assert_eq!(entry.operation, "upload");
        assert_eq!(entry.message, "Document uploaded");
        assert_eq!(entry.level, LogLevel::Info);
    }

    #[test]
    fn test_log_entry_builder() {
        let entry = StructuredLogEntry::new("upload", "Document uploaded")
            .with_level(LogLevel::Debug)
            .with_document_id("doc-123")
            .with_project_id("proj-456")
            .with_duration(100);

        assert_eq!(entry.level, LogLevel::Debug);
        assert_eq!(entry.document_id, Some("doc-123".to_string()));
        assert_eq!(entry.project_id, Some("proj-456".to_string()));
        assert_eq!(entry.duration_ms, Some(100));
    }

    #[test]
    fn test_log_entry_with_error() {
        let entry = StructuredLogEntry::new("upload", "Upload failed")
            .with_error("StorageError", "Disk full");

        assert_eq!(entry.level, LogLevel::Error);
        assert!(entry.error.is_some());
        let error = entry.error.unwrap();
        assert_eq!(error.error_type, "StorageError");
        assert_eq!(error.error_message, "Disk full");
    }

    #[test]
    fn test_in_memory_logger() {
        let logger = InMemoryStructuredLogger::new();
        let entry = StructuredLogEntry::new("upload", "Document uploaded");
        logger.log(entry);

        assert_eq!(logger.entries().len(), 1);
    }

    #[test]
    fn test_logger_entries_by_operation() {
        let logger = InMemoryStructuredLogger::new();
        logger.log(StructuredLogEntry::new("upload", "Upload 1"));
        logger.log(StructuredLogEntry::new("download", "Download 1"));
        logger.log(StructuredLogEntry::new("upload", "Upload 2"));

        let uploads = logger.entries_by_operation("upload");
        assert_eq!(uploads.len(), 2);
    }

    #[test]
    fn test_logger_error_entries() {
        let logger = InMemoryStructuredLogger::new();
        logger.log(StructuredLogEntry::new("upload", "Success"));
        logger.log(StructuredLogEntry::new("upload", "Failed").with_error("Error", "msg"));

        let errors = logger.error_entries();
        assert_eq!(errors.len(), 1);
    }

    #[test]
    fn test_log_entry_to_json() {
        let entry = StructuredLogEntry::new("upload", "Document uploaded")
            .with_document_id("doc-123");
        let json = entry.to_json().unwrap();
        assert!(json.contains("upload"));
        assert!(json.contains("doc-123"));
    }
}

