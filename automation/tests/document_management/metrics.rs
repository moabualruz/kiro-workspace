#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metrics_creation() {
        let metrics = DocumentMetrics::new();
        assert_eq!(metrics.upload_count(), 0);
        assert_eq!(metrics.document_count(), 0);
        assert_eq!(metrics.total_errors(), 0);
    }

    #[test]
    fn test_record_upload() {
        let metrics = DocumentMetrics::new();
        metrics.record_upload(1024);
        assert_eq!(metrics.upload_count(), 1);
        assert_eq!(metrics.upload_total_bytes(), 1024);
        assert_eq!(metrics.storage_total_bytes(), 1024);
        assert_eq!(metrics.document_count(), 1);
    }

    #[test]
    fn test_record_download() {
        let metrics = DocumentMetrics::new();
        metrics.record_download(2048);
        assert_eq!(metrics.download_count(), 1);
        assert_eq!(metrics.download_total_bytes(), 2048);
    }

    #[test]
    fn test_error_rates() {
        let metrics = DocumentMetrics::new();
        metrics.record_upload(1024);
        metrics.record_upload(1024);
        metrics.record_upload_error();
        assert_eq!(metrics.upload_count(), 2);
        assert_eq!(metrics.upload_errors(), 1);
        assert!((metrics.upload_error_rate() - 0.333).abs() < 0.01);
    }

    #[test]
    fn test_document_type_metrics() {
        let metrics = DocumentMetrics::new();
        metrics.record_document_type("requirement", 1024);
        metrics.record_document_type("diagram", 2048);
        metrics.record_document_type("requirement", 512);

        let counts = metrics.document_type_counts();
        assert_eq!(counts.get("requirement"), Some(&2));
        assert_eq!(counts.get("diagram"), Some(&1));

        let bytes = metrics.document_type_bytes();
        assert_eq!(bytes.get("requirement"), Some(&1536));
        assert_eq!(bytes.get("diagram"), Some(&2048));
    }

    #[test]
    fn test_metrics_reset() {
        let metrics = DocumentMetrics::new();
        metrics.record_upload(1024);
        metrics.record_upload_error();
        assert_eq!(metrics.upload_count(), 1);
        assert_eq!(metrics.upload_errors(), 1);

        metrics.reset();
        assert_eq!(metrics.upload_count(), 0);
        assert_eq!(metrics.upload_errors(), 0);
        assert_eq!(metrics.total_errors(), 0);
    }

    #[test]
    fn test_metrics_snapshot() {
        let metrics = DocumentMetrics::new();
        metrics.record_upload(1024);
        metrics.record_download(2048);
        metrics.record_validation_error();

        let snapshot = metrics.snapshot();
        assert_eq!(snapshot.upload_count, 1);
        assert_eq!(snapshot.download_count, 1);
        assert_eq!(snapshot.validation_errors, 1);
        assert_eq!(snapshot.total_errors, 1);
    }

    #[test]
    fn test_average_durations() {
        let metrics = DocumentMetrics::new();
        metrics.record_upload(1024);
        metrics.record_upload_duration(100);
        metrics.record_upload(1024);
        metrics.record_upload_duration(200);

        assert!((metrics.average_upload_duration_ms() - 150.0).abs() < 0.01);
    }
}

