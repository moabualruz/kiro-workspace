#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audit_logging_error_display() {
        let error = AuditLoggingError::StorageError("test error".to_string());
        assert_eq!(error.to_string(), "Storage error: test error");
    }

    #[test]
    fn test_hash_calculation() {
        let logger = DefaultAuditLogger::new(
            std::sync::Arc::new(MockAuditEventRepository),
            std::sync::Arc::new(MockEnforcementAuditEventRepository),
            std::sync::Arc::new(MockReportGenerationEventRepository),
        );

        let timestamp = Utc::now();

        let hash1 = logger.calculate_event_hash(
            "event-1",
            timestamp,
            "user1",
            "enforcement",
            &serde_json::json!({"test": "data"}),
            None,
        );

        let hash2 = logger.calculate_event_hash(
            "event-1",
            timestamp,
            "user1",
            "enforcement",
            &serde_json::json!({"test": "data"}),
            None,
        );

        // Same inputs should produce same hash
        assert_eq!(hash1, hash2);
        assert_eq!(hash1.len(), 64); // SHA256 hex is 64 chars
    }

    // Mock implementations for testing
    struct MockAuditEventRepository;

    #[async_trait]
    impl crate::governance::compliance_storage::AuditEventRepository for MockAuditEventRepository {
        async fn save(&self, _event: &AuditEvent) -> crate::governance::compliance_storage::StorageResult<()> {
            Ok(())
        }

        async fn get_by_id(
            &self,
            _id: &str,
        ) -> crate::governance::compliance_storage::StorageResult<Option<AuditEvent>> {
            Ok(None)
        }

        async fn query(
            &self,
            _filters: &AuditFilters,
        ) -> crate::governance::compliance_storage::StorageResult<Vec<AuditEvent>> {
            Ok(Vec::new())
        }

        async fn verify_integrity(
            &self,
        ) -> crate::governance::compliance_storage::StorageResult<bool> {
            Ok(true)
        }

        async fn delete_older_than(
            &self,
            _date: DateTime<Utc>,
        ) -> crate::governance::compliance_storage::StorageResult<usize> {
            Ok(0)
        }

        async fn count(
            &self,
            _filters: &AuditFilters,
        ) -> crate::governance::compliance_storage::StorageResult<usize> {
            Ok(0)
        }

        async fn get_by_project(
            &self,
            _project_id: &str,
        ) -> crate::governance::compliance_storage::StorageResult<Vec<AuditEvent>> {
            Ok(Vec::new())
        }
    }

    struct MockEnforcementAuditEventRepository;

    #[async_trait]
    impl crate::governance::compliance_storage::EnforcementAuditEventRepository
        for MockEnforcementAuditEventRepository
    {
        async fn save(
            &self,
            _event: &EnforcementAuditEvent,
        ) -> crate::governance::compliance_storage::StorageResult<()> {
            Ok(())
        }

        async fn query(
            &self,
            _filters: &AuditFilters,
        ) -> crate::governance::compliance_storage::StorageResult<Vec<EnforcementAuditEvent>> {
            Ok(Vec::new())
        }

        async fn get_by_project(
            &self,
            _project_id: &str,
        ) -> crate::governance::compliance_storage::StorageResult<Vec<EnforcementAuditEvent>> {
            Ok(Vec::new())
        }

        async fn get_by_standard(
            &self,
            _standard_id: &str,
        ) -> crate::governance::compliance_storage::StorageResult<Vec<EnforcementAuditEvent>> {
            Ok(Vec::new())
        }

        async fn count(
            &self,
            _filters: &AuditFilters,
        ) -> crate::governance::compliance_storage::StorageResult<usize> {
            Ok(0)
        }
    }

    struct MockReportGenerationEventRepository;

    #[async_trait]
    impl crate::governance::compliance_storage::ReportGenerationEventRepository
        for MockReportGenerationEventRepository
    {
        async fn save(
            &self,
            _event: &ReportGenerationEvent,
        ) -> crate::governance::compliance_storage::StorageResult<()> {
            Ok(())
        }

        async fn query(
            &self,
            _filters: &AuditFilters,
        ) -> crate::governance::compliance_storage::StorageResult<Vec<ReportGenerationEvent>> {
            Ok(Vec::new())
        }

        async fn get_by_user(
            &self,
            _user: &str,
        ) -> crate::governance::compliance_storage::StorageResult<Vec<ReportGenerationEvent>> {
            Ok(Vec::new())
        }

        async fn count(
            &self,
            _filters: &AuditFilters,
        ) -> crate::governance::compliance_storage::StorageResult<usize> {
            Ok(0)
        }
    }
}

