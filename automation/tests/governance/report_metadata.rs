#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_immutable_metadata_creation() {
        let metadata = ImmutableReportMetadata::new(
            "report-001".to_string(),
            "admin".to_string(),
            "1.0.0".to_string(),
        );

        assert_eq!(metadata.report_id, "report-001");
        assert_eq!(metadata.generated_by, "admin");
        assert_eq!(metadata.standards_version, "1.0.0");
        assert!(!metadata.is_locked);
    }

    #[test]
    fn test_calculate_content_hash() {
        let mut metadata = ImmutableReportMetadata::new(
            "report-001".to_string(),
            "admin".to_string(),
            "1.0.0".to_string(),
        );

        let result = metadata.calculate_content_hash("test content");
        assert!(result.is_ok());
        assert!(!metadata.content_hash.is_empty());
        assert_eq!(metadata.content_hash.len(), 64); // SHA256 hex is 64 chars
    }

    #[test]
    fn test_calculate_metadata_hash() {
        let mut metadata = ImmutableReportMetadata::new(
            "report-001".to_string(),
            "admin".to_string(),
            "1.0.0".to_string(),
        );

        metadata.calculate_content_hash("test").unwrap();
        let result = metadata.calculate_metadata_hash();

        assert!(result.is_ok());
        assert!(!metadata.metadata_hash.is_empty());
        assert_eq!(metadata.metadata_hash.len(), 64);
    }

    #[test]
    fn test_lock_metadata() {
        let mut metadata = ImmutableReportMetadata::new(
            "report-001".to_string(),
            "admin".to_string(),
            "1.0.0".to_string(),
        );

        // Should fail without hashes
        assert!(metadata.lock().is_err());

        // Calculate hashes
        metadata.calculate_content_hash("test").unwrap();
        metadata.calculate_metadata_hash().unwrap();

        // Should succeed now
        assert!(metadata.lock().is_ok());
        assert!(metadata.is_locked);
    }

    #[test]
    fn test_immutable_after_lock() {
        let mut metadata = ImmutableReportMetadata::new(
            "report-001".to_string(),
            "admin".to_string(),
            "1.0.0".to_string(),
        );

        metadata.calculate_content_hash("test").unwrap();
        metadata.calculate_metadata_hash().unwrap();
        metadata.lock().unwrap();

        // Should not be able to calculate hash after lock
        let result = metadata.calculate_content_hash("new content");
        assert!(result.is_err());
    }

    #[test]
    fn test_verify_integrity_success() {
        let mut metadata = ImmutableReportMetadata::new(
            "report-001".to_string(),
            "admin".to_string(),
            "1.0.0".to_string(),
        );

        metadata.calculate_content_hash("test").unwrap();
        metadata.calculate_metadata_hash().unwrap();
        metadata.lock().unwrap();

        let result = metadata.verify_integrity();
        assert!(result.is_ok());
        assert!(result.unwrap());
    }

    #[test]
    fn test_verify_integrity_not_locked() {
        let metadata = ImmutableReportMetadata::new(
            "report-001".to_string(),
            "admin".to_string(),
            "1.0.0".to_string(),
        );

        let result = metadata.verify_integrity();
        assert!(result.is_err());
    }

    #[test]
    fn test_metadata_manager_create() {
        let metadata = ReportMetadataManager::create_metadata(
            "report-001".to_string(),
            "admin".to_string(),
            "1.0.0".to_string(),
        );

        assert_eq!(metadata.report_id, "report-001");
        assert_eq!(metadata.generated_by, "admin");
    }

    #[test]
    fn test_metadata_manager_prepare() {
        let report = ComplianceReport::new("report-001".to_string(), "admin".to_string());

        let result = ReportMetadataManager::prepare_metadata(&report, "1.0.0".to_string());

        assert!(result.is_ok());
        let metadata = result.unwrap();
        assert!(metadata.is_locked);
        assert!(!metadata.content_hash.is_empty());
        assert!(!metadata.metadata_hash.is_empty());
    }

    #[test]
    fn test_metadata_manager_verify() {
        let report = ComplianceReport::new("report-001".to_string(), "admin".to_string());
        let metadata = ReportMetadataManager::prepare_metadata(&report, "1.0.0".to_string())
            .unwrap();

        let result = ReportMetadataManager::verify_metadata(&metadata);
        assert!(result.is_ok());
        assert!(result.unwrap());
    }

    #[test]
    fn test_metadata_summary() {
        let mut metadata = ImmutableReportMetadata::new(
            "report-001".to_string(),
            "admin".to_string(),
            "1.0.0".to_string(),
        );

        metadata.calculate_content_hash("test").unwrap();
        metadata.calculate_metadata_hash().unwrap();
        metadata.lock().unwrap();

        let summary = ReportMetadataManager::get_summary(&metadata);

        assert_eq!(summary.report_id, "report-001");
        assert_eq!(summary.generated_by, "admin");
        assert!(summary.is_locked);
    }

    #[test]
    fn test_metadata_serialization() {
        let mut metadata = ImmutableReportMetadata::new(
            "report-001".to_string(),
            "admin".to_string(),
            "1.0.0".to_string(),
        );

        metadata.calculate_content_hash("test").unwrap();
        metadata.calculate_metadata_hash().unwrap();
        metadata.lock().unwrap();

        let json = serde_json::to_string(&metadata).unwrap();
        let deserialized: ImmutableReportMetadata = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.report_id, metadata.report_id);
        assert_eq!(deserialized.metadata_hash, metadata.metadata_hash);
    }
}

