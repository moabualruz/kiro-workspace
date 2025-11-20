//! Tests for monitoring and observability features
//!
//! Tests for metrics collection, structured logging, and health checks.

#[cfg(test)]
mod tests {
    use crate::document_management::metrics::DocumentMetrics;
    use crate::document_management::logging::{
        StructuredLogEntry, StructuredLogger, InMemoryStructuredLogger, LogLevel,
    };
    use crate::document_management::health::{
        HealthStatus, ComponentHealth, SystemHealth, HealthCheckProvider,
        HealthAlert, AlertSeverity, HealthAlertHandler, InMemoryHealthAlertHandler,
        MockHealthCheckProvider,
    };

    // ============================================================================
    // Metrics Collection Tests
    // ============================================================================

    #[test]
    fn test_metrics_collection_upload_count() {
        let metrics = DocumentMetrics::new();
        assert_eq!(metrics.upload_count(), 0);

        metrics.record_upload(1024);
        assert_eq!(metrics.upload_count(), 1);

        metrics.record_upload(2048);
        assert_eq!(metrics.upload_count(), 2);
    }

    #[test]
    fn test_metrics_collection_upload_bytes() {
        let metrics = DocumentMetrics::new();
        assert_eq!(metrics.upload_total_bytes(), 0);

        metrics.record_upload(1024);
        assert_eq!(metrics.upload_total_bytes(), 1024);

        metrics.record_upload(2048);
        assert_eq!(metrics.upload_total_bytes(), 3072);
    }

    #[test]
    fn test_metrics_collection_download_count() {
        let metrics = DocumentMetrics::new();
        assert_eq!(metrics.download_count(), 0);

        metrics.record_download(1024);
        assert_eq!(metrics.download_count(), 1);

        metrics.record_download(2048);
        assert_eq!(metrics.download_count(), 2);
    }

    #[test]
    fn test_metrics_collection_download_bytes() {
        let metrics = DocumentMetrics::new();
        assert_eq!(metrics.download_total_bytes(), 0);

        metrics.record_download(1024);
        assert_eq!(metrics.download_total_bytes(), 1024);

        metrics.record_download(2048);
        assert_eq!(metrics.download_total_bytes(), 3072);
    }

    #[test]
    fn test_metrics_collection_storage_usage() {
        let metrics = DocumentMetrics::new();
        assert_eq!(metrics.storage_total_bytes(), 0);

        metrics.record_storage_usage(10240);
        assert_eq!(metrics.storage_total_bytes(), 10240);

        metrics.record_storage_usage(20480);
        assert_eq!(metrics.storage_total_bytes(), 20480);
    }

    #[test]
    fn test_metrics_collection_document_count() {
        let metrics = DocumentMetrics::new();
        assert_eq!(metrics.document_count(), 0);

        metrics.record_document_count(5);
        assert_eq!(metrics.document_count(), 5);

        metrics.record_document_count(10);
        assert_eq!(metrics.document_count(), 10);
    }

    #[test]
    fn test_metrics_collection_error_rates() {
        let metrics = DocumentMetrics::new();
        metrics.record_upload(1024);
        metrics.record_upload(1024);
        metrics.record_upload_error();

        assert_eq!(metrics.upload_count(), 2);
        assert_eq!(metrics.upload_errors(), 1);
        assert!((metrics.upload_error_rate() - 0.333).abs() < 0.01);
    }

    #[test]
    fn test_metrics_collection_error_types() {
        let metrics = DocumentMetrics::new();
        metrics.record_validation_error();
        metrics.record_storage_error();
        metrics.record_metadata_error();
        metrics.record_audit_error();

        assert_eq!(metrics.validation_errors(), 1);
        assert_eq!(metrics.storage_errors(), 1);
        assert_eq!(metrics.metadata_errors(), 1);
        assert_eq!(metrics.audit_errors(), 1);
        assert_eq!(metrics.total_errors(), 4);
    }

    #[test]
    fn test_metrics_collection_document_types() {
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
    fn test_metrics_collection_performance_tracking() {
        let metrics = DocumentMetrics::new();
        metrics.record_upload(1024);
        metrics.record_upload_duration(100);
        metrics.record_upload(1024);
        metrics.record_upload_duration(200);

        assert!((metrics.average_upload_duration_ms() - 150.0).abs() < 0.01);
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

    // ============================================================================
    // Structured Logging Tests
    // ============================================================================

    #[test]
    fn test_logging_entry_creation() {
        let entry = StructuredLogEntry::new("upload", "Document uploaded");
        assert_eq!(entry.operation, "upload");
        assert_eq!(entry.message, "Document uploaded");
        assert_eq!(entry.level, LogLevel::Info);
    }

    #[test]
    fn test_logging_entry_with_context() {
        let entry = StructuredLogEntry::new("upload", "Document uploaded")
            .with_document_id("doc-123")
            .with_project_id("proj-456")
            .with_user_id("user-789");

        assert_eq!(entry.document_id, Some("doc-123".to_string()));
        assert_eq!(entry.project_id, Some("proj-456".to_string()));
        assert_eq!(entry.user_id, Some("user-789".to_string()));
    }

    #[test]
    fn test_logging_entry_with_error() {
        let entry = StructuredLogEntry::new("upload", "Upload failed")
            .with_error("StorageError", "Disk full");

        assert_eq!(entry.level, LogLevel::Error);
        assert!(entry.error.is_some());
        let error = entry.error.unwrap();
        assert_eq!(error.error_type, "StorageError");
        assert_eq!(error.error_message, "Disk full");
    }

    #[test]
    fn test_logging_entry_with_duration() {
        let entry = StructuredLogEntry::new("upload", "Document uploaded")
            .with_duration(150);

        assert_eq!(entry.duration_ms, Some(150));
    }

    #[test]
    fn test_logging_entry_to_json() {
        let entry = StructuredLogEntry::new("upload", "Document uploaded")
            .with_document_id("doc-123");
        let json = entry.to_json().unwrap();
        assert!(json.contains("upload"));
        assert!(json.contains("doc-123"));
    }

    #[test]
    fn test_in_memory_logger_collection() {
        let logger = InMemoryStructuredLogger::new();
        let entry1 = StructuredLogEntry::new("upload", "Upload 1");
        let entry2 = StructuredLogEntry::new("download", "Download 1");

        logger.log(entry1);
        logger.log(entry2);

        assert_eq!(logger.entries().len(), 2);
    }

    #[test]
    fn test_in_memory_logger_by_operation() {
        let logger = InMemoryStructuredLogger::new();
        logger.log(StructuredLogEntry::new("upload", "Upload 1"));
        logger.log(StructuredLogEntry::new("download", "Download 1"));
        logger.log(StructuredLogEntry::new("upload", "Upload 2"));

        let uploads = logger.entries_by_operation("upload");
        assert_eq!(uploads.len(), 2);

        let downloads = logger.entries_by_operation("download");
        assert_eq!(downloads.len(), 1);
    }

    #[test]
    fn test_in_memory_logger_by_level() {
        let logger = InMemoryStructuredLogger::new();
        logger.log(StructuredLogEntry::new("op1", "msg1").with_level(LogLevel::Info));
        logger.log(StructuredLogEntry::new("op2", "msg2").with_level(LogLevel::Error));
        logger.log(StructuredLogEntry::new("op3", "msg3").with_level(LogLevel::Info));

        let infos = logger.entries_by_level(LogLevel::Info);
        assert_eq!(infos.len(), 2);

        let errors = logger.error_entries();
        assert_eq!(errors.len(), 1);
    }

    #[test]
    fn test_logger_operation_success() {
        let logger = InMemoryStructuredLogger::new();
        logger.log_operation_success("upload", Some("doc-123"), Some("proj-456"), 100);

        let entries = logger.entries();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].operation, "upload");
        assert_eq!(entries[0].level, LogLevel::Info);
        assert_eq!(entries[0].duration_ms, Some(100));
    }

    #[test]
    fn test_logger_operation_error() {
        let logger = InMemoryStructuredLogger::new();
        logger.log_operation_error("upload", "StorageError", "Disk full", Some("doc-123"), None);

        let entries = logger.entries();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].level, LogLevel::Error);
        assert!(entries[0].error.is_some());
    }

    #[test]
    fn test_logger_validation_error() {
        let logger = InMemoryStructuredLogger::new();
        logger.log_validation_error("File is empty", Some("doc-123"));

        let entries = logger.entries();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].operation, "validation");
        assert_eq!(entries[0].level, LogLevel::Warn);
    }

    // ============================================================================
    // Health Check Tests
    // ============================================================================

    #[test]
    fn test_component_health_creation() {
        let health = ComponentHealth::new("storage", HealthStatus::Healthy, 10, "OK");
        assert_eq!(health.name, "storage");
        assert_eq!(health.status, HealthStatus::Healthy);
        assert_eq!(health.response_time_ms, 10);
        assert_eq!(health.failure_count, 0);
    }

    #[test]
    fn test_component_health_failure_tracking() {
        let health = ComponentHealth::new("storage", HealthStatus::Healthy, 10, "OK")
            .with_failure()
            .with_failure();
        assert_eq!(health.failure_count, 2);
    }

    #[test]
    fn test_component_health_reset_failures() {
        let health = ComponentHealth::new("storage", HealthStatus::Healthy, 10, "OK")
            .with_failure()
            .with_failure()
            .reset_failures();
        assert_eq!(health.failure_count, 0);
    }

    #[test]
    fn test_system_health_all_healthy() {
        let components = vec![
            ComponentHealth::new("storage", HealthStatus::Healthy, 10, "OK"),
            ComponentHealth::new("metadata", HealthStatus::Healthy, 5, "OK"),
            ComponentHealth::new("audit", HealthStatus::Healthy, 8, "OK"),
        ];
        let health = SystemHealth::new(components);
        assert_eq!(health.status, HealthStatus::Healthy);
        assert_eq!(health.components.len(), 3);
    }

    #[test]
    fn test_system_health_degraded() {
        let components = vec![
            ComponentHealth::new("storage", HealthStatus::Healthy, 10, "OK"),
            ComponentHealth::new("metadata", HealthStatus::Degraded, 5, "Slow"),
            ComponentHealth::new("audit", HealthStatus::Healthy, 8, "OK"),
        ];
        let health = SystemHealth::new(components);
        assert_eq!(health.status, HealthStatus::Degraded);
    }

    #[test]
    fn test_system_health_unhealthy() {
        let components = vec![
            ComponentHealth::new("storage", HealthStatus::Unhealthy, 10, "Down"),
            ComponentHealth::new("metadata", HealthStatus::Healthy, 5, "OK"),
            ComponentHealth::new("audit", HealthStatus::Healthy, 8, "OK"),
        ];
        let health = SystemHealth::new(components);
        assert_eq!(health.status, HealthStatus::Unhealthy);
    }

    #[test]
    fn test_health_alert_creation() {
        let alert = HealthAlert::new("storage", AlertSeverity::High, "Storage backend down");
        assert_eq!(alert.component, "storage");
        assert_eq!(alert.severity, AlertSeverity::High);
        assert_eq!(alert.failure_count, 1);
    }

    #[test]
    fn test_health_alert_failure_tracking() {
        let alert = HealthAlert::new("storage", AlertSeverity::High, "Down")
            .increment_failures()
            .increment_failures();
        assert_eq!(alert.failure_count, 3);
    }

    #[test]
    fn test_in_memory_alert_handler() {
        let handler = InMemoryHealthAlertHandler::new();
        let alert = HealthAlert::new("storage", AlertSeverity::High, "Down");
        handler.handle_alert(alert);

        assert_eq!(handler.alerts().len(), 1);
    }

    #[test]
    fn test_in_memory_alert_handler_by_component() {
        let handler = InMemoryHealthAlertHandler::new();
        handler.handle_alert(HealthAlert::new("storage", AlertSeverity::High, "Down"));
        handler.handle_alert(HealthAlert::new("metadata", AlertSeverity::Medium, "Slow"));
        handler.handle_alert(HealthAlert::new("storage", AlertSeverity::Low, "Degraded"));

        let storage_alerts = handler.alerts_for_component("storage");
        assert_eq!(storage_alerts.len(), 2);

        let metadata_alerts = handler.alerts_for_component("metadata");
        assert_eq!(metadata_alerts.len(), 1);
    }

    #[test]
    fn test_in_memory_alert_handler_recovery() {
        let handler = InMemoryHealthAlertHandler::new();
        handler.handle_alert(HealthAlert::new("storage", AlertSeverity::High, "Down"));
        handler.handle_recovery("storage");

        assert_eq!(handler.alerts().len(), 1);
        assert_eq!(handler.recoveries().len(), 1);
    }

    #[test]
    fn test_mock_health_check_provider() {
        let provider = MockHealthCheckProvider::new();
        let health = provider.get_system_health();
        assert_eq!(health.status, HealthStatus::Healthy);
        assert_eq!(health.components.len(), 3);
    }

    #[test]
    fn test_mock_health_check_provider_status_changes() {
        let provider = MockHealthCheckProvider::new();
        assert_eq!(provider.get_system_health().status, HealthStatus::Healthy);

        provider.set_storage_status(HealthStatus::Unhealthy);
        assert_eq!(provider.get_system_health().status, HealthStatus::Unhealthy);

        provider.set_storage_status(HealthStatus::Healthy);
        provider.set_metadata_status(HealthStatus::Degraded);
        assert_eq!(provider.get_system_health().status, HealthStatus::Degraded);
    }

    #[test]
    fn test_health_check_response_times() {
        let provider = MockHealthCheckProvider::new();
        let storage = provider.check_storage();
        let metadata = provider.check_metadata();
        let audit = provider.check_audit_log();

        assert!(storage.response_time_ms > 0);
        assert!(metadata.response_time_ms > 0);
        assert!(audit.response_time_ms > 0);
    }

    // ============================================================================
    // Integration Tests
    // ============================================================================

    #[test]
    fn test_metrics_and_logging_integration() {
        let metrics = DocumentMetrics::new();
        let logger = InMemoryStructuredLogger::new();

        // Simulate upload operation
        metrics.record_upload(1024);
        logger.log_operation_success("upload", Some("doc-123"), Some("proj-456"), 100);

        // Verify metrics
        assert_eq!(metrics.upload_count(), 1);
        assert_eq!(metrics.upload_total_bytes(), 1024);

        // Verify logging
        let entries = logger.entries();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].operation, "upload");
    }

    #[test]
    fn test_health_and_alert_integration() {
        let provider = MockHealthCheckProvider::new();
        let handler = InMemoryHealthAlertHandler::new();

        // Check initial health
        let health = provider.get_system_health();
        assert_eq!(health.status, HealthStatus::Healthy);

        // Simulate failure
        provider.set_storage_status(HealthStatus::Unhealthy);
        let health = provider.get_system_health();
        assert_eq!(health.status, HealthStatus::Unhealthy);

        // Handle alert
        let alert = HealthAlert::new("storage", AlertSeverity::Critical, "Storage backend down");
        handler.handle_alert(alert);

        // Verify alert was recorded
        assert_eq!(handler.alerts().len(), 1);
    }

    #[test]
    fn test_comprehensive_monitoring_scenario() {
        let metrics = DocumentMetrics::new();
        let logger = InMemoryStructuredLogger::new();
        let provider = MockHealthCheckProvider::new();
        let handler = InMemoryHealthAlertHandler::new();

        // Simulate multiple operations
        for i in 0..5 {
            metrics.record_upload(1024 * (i + 1));
            logger.log_operation_success("upload", Some(&format!("doc-{}", i)), None, 100 + i as u64 * 10);
        }

        // Simulate errors
        metrics.record_validation_error();
        logger.log_validation_error("File too large", Some("doc-5"));

        // Check health
        let health = provider.get_system_health();
        assert_eq!(health.status, HealthStatus::Healthy);

        // Verify metrics
        assert_eq!(metrics.upload_count(), 5);
        assert_eq!(metrics.validation_errors(), 1);

        // Verify logging
        assert_eq!(logger.entries().len(), 6);

        // Simulate failure and alert
        provider.set_storage_status(HealthStatus::Unhealthy);
        let alert = HealthAlert::new("storage", AlertSeverity::Critical, "Storage down");
        handler.handle_alert(alert);

        // Verify alert
        assert_eq!(handler.alerts().len(), 1);
    }
}
