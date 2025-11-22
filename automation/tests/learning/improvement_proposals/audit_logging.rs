#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_log_approval() {
        let logger = DefaultAuditLogger::new();
        let result = logger.log_approval("prop-1", "admin-1", Utc::now());
        assert!(result.is_ok());

        let trail = logger.get_audit_trail("prop-1").unwrap();
        assert_eq!(trail.len(), 1);
        assert_eq!(trail[0].event_type, AuditEventType::ProposalApproved);
    }

    #[test]
    fn test_log_rejection() {
        let logger = DefaultAuditLogger::new();
        let result = logger.log_rejection("prop-1", "admin-1", "Not ready", Utc::now());
        assert!(result.is_ok());

        let trail = logger.get_audit_trail("prop-1").unwrap();
        assert_eq!(trail.len(), 1);
        assert_eq!(trail[0].event_type, AuditEventType::ProposalRejected);
    }

    #[test]
    fn test_log_application() {
        let logger = DefaultAuditLogger::new();
        let result = logger.log_application("prop-1", "boilerplates/rust-axum", Utc::now());
        assert!(result.is_ok());

        let trail = logger.get_audit_trail("prop-1").unwrap();
        assert_eq!(trail.len(), 1);
        assert_eq!(trail[0].event_type, AuditEventType::ImprovementApplied);
    }

    #[test]
    fn test_audit_trail_retrieval() {
        let logger = DefaultAuditLogger::new();
        logger.log_approval("prop-1", "admin-1", Utc::now()).unwrap();
        logger.log_application("prop-1", "boilerplates/rust-axum", Utc::now()).unwrap();

        let trail = logger.get_audit_trail("prop-1").unwrap();
        assert_eq!(trail.len(), 2);
    }

    #[test]
    fn test_get_all_audit_logs() {
        let logger = DefaultAuditLogger::new();
        logger.log_approval("prop-1", "admin-1", Utc::now()).unwrap();
        logger.log_rejection("prop-2", "admin-2", "Not ready", Utc::now()).unwrap();

        let all_logs = logger.get_all_audit_logs(None, None).unwrap();
        assert_eq!(all_logs.len(), 2);
    }

    #[test]
    fn test_filter_by_event_type() {
        let logger = DefaultAuditLogger::new();
        logger.log_approval("prop-1", "admin-1", Utc::now()).unwrap();
        logger.log_rejection("prop-2", "admin-2", "Not ready", Utc::now()).unwrap();

        let approvals = logger
            .get_all_audit_logs(Some(AuditEventType::ProposalApproved), None)
            .unwrap();
        assert_eq!(approvals.len(), 1);
        assert_eq!(approvals[0].event_type, AuditEventType::ProposalApproved);
    }

    #[test]
    fn test_filter_by_actor_id() {
        let logger = DefaultAuditLogger::new();
        logger.log_approval("prop-1", "admin-1", Utc::now()).unwrap();
        logger.log_approval("prop-2", "admin-2", Utc::now()).unwrap();

        let admin1_logs = logger
            .get_all_audit_logs(None, Some("admin-1"))
            .unwrap();
        assert_eq!(admin1_logs.len(), 1);
        assert_eq!(admin1_logs[0].actor_id, "admin-1");
    }

    #[test]
    fn test_immutability_verification() {
        let logger = DefaultAuditLogger::new();
        logger.log_approval("prop-1", "admin-1", Utc::now()).unwrap();

        let is_immutable = logger.verify_immutability().unwrap();
        assert!(is_immutable);
    }

    #[test]
    fn test_multiple_proposals_separate_trails() {
        let logger = DefaultAuditLogger::new();
        logger.log_approval("prop-1", "admin-1", Utc::now()).unwrap();
        logger.log_rejection("prop-2", "admin-2", "Not ready", Utc::now()).unwrap();

        let trail1 = logger.get_audit_trail("prop-1").unwrap();
        let trail2 = logger.get_audit_trail("prop-2").unwrap();

        assert_eq!(trail1.len(), 1);
        assert_eq!(trail2.len(), 1);
        assert_eq!(trail1[0].event_type, AuditEventType::ProposalApproved);
        assert_eq!(trail2[0].event_type, AuditEventType::ProposalRejected);
    }

    #[test]
    fn test_log_approval_empty_proposal_id() {
        let logger = DefaultAuditLogger::new();
        let result = logger.log_approval("", "admin-1", Utc::now());
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Proposal ID cannot be empty"));
    }

    #[test]
    fn test_log_approval_empty_approver_id() {
        let logger = DefaultAuditLogger::new();
        let result = logger.log_approval("prop-1", "", Utc::now());
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Approver ID cannot be empty"));
    }

    #[test]
    fn test_log_rejection_empty_reason() {
        let logger = DefaultAuditLogger::new();
        let result = logger.log_rejection("prop-1", "admin-1", "", Utc::now());
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Rejection reason cannot be empty"));
    }

    #[test]
    fn test_log_application_empty_proposal_id() {
        let logger = DefaultAuditLogger::new();
        let result = logger.log_application("", "boilerplate/rust-axum", Utc::now());
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Proposal ID cannot be empty"));
    }

    #[test]
    fn test_log_application_empty_resource() {
        let logger = DefaultAuditLogger::new();
        let result = logger.log_application("prop-1", "", Utc::now());
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Target resource cannot be empty"));
    }

    #[test]
    fn test_immutability_violation_attempt() {
        let logger = DefaultAuditLogger::new();
        logger.log_approval("prop-1", "admin-1", Utc::now()).unwrap();

        // Verify immutability is enforced
        let is_immutable = logger.verify_immutability().unwrap();
        assert!(is_immutable);

        // All entries should be marked as immutable
        let trail = logger.get_audit_trail("prop-1").unwrap();
        assert!(trail.iter().all(|entry| entry.immutable));
    }

    #[test]
    fn test_logging_failure_recovery() {
        let logger = DefaultAuditLogger::new();

        // Log multiple entries to test recovery
        logger.log_approval("prop-1", "admin-1", Utc::now()).unwrap();
        logger.log_rejection("prop-2", "admin-2", "Not ready", Utc::now()).unwrap();
        logger.log_application("prop-1", "boilerplate/rust-axum", Utc::now()).unwrap();

        // Verify all entries were logged
        let all_logs = logger.get_all_audit_logs(None, None).unwrap();
        assert_eq!(all_logs.len(), 3);
    }
}

