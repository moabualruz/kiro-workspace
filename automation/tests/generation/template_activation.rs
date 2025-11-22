#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_activation_approval() {
        let mut approval =
            ActivationApproval::new("test-template".to_string(), "system".to_string());

        assert_eq!(approval.decision, ApprovalDecision::Pending);

        approval =
            TemplateActivationManager::approve_activation(approval, "architect", "Looks good")
                .unwrap();

        assert_eq!(approval.decision, ApprovalDecision::Approved);
        assert_eq!(approval.approved_by, "architect");
    }

    #[test]
    fn test_activation_rejection() {
        let approval = ActivationApproval::new("test-template".to_string(), "system".to_string());

        let rejected =
            TemplateActivationManager::reject_activation(approval, "architect", "Coverage too low")
                .unwrap();

        assert_eq!(rejected.decision, ApprovalDecision::Rejected);
    }

    #[test]
    fn test_audit_trail_logging() {
        let temp_dir = TempDir::new().unwrap();
        let audit_path = temp_dir.path();

        let result = ActivationAuditTrail::log_event(
            "activation_requested",
            "test-template",
            "Template activation requested",
            audit_path,
        );

        assert!(result.is_ok());
        assert!(audit_path.join("activation_audit.log").exists());
    }

    #[test]
    fn test_audit_trail_retrieval() {
        let temp_dir = TempDir::new().unwrap();
        let audit_path = temp_dir.path();

        // Log multiple events
        ActivationAuditTrail::log_event(
            "activation_requested",
            "test-template",
            "Request 1",
            audit_path,
        )
        .unwrap();

        ActivationAuditTrail::log_event(
            "activation_approved",
            "test-template",
            "Approved",
            audit_path,
        )
        .unwrap();

        // Retrieve audit trail
        let trail = ActivationAuditTrail::get_audit_trail("test-template", audit_path).unwrap();
        assert_eq!(trail.len(), 2);
    }

    #[test]
    fn test_activation_status_tracker() {
        let temp_dir = TempDir::new().unwrap();
        let audit_path = temp_dir.path();

        // Initially not activated
        let status = ActivationStatusTracker::get_status("test-template", audit_path).unwrap();
        assert!(!status.is_activated);
    }

    #[test]
    fn test_audit_trail_export() {
        let temp_dir = TempDir::new().unwrap();
        let audit_path = temp_dir.path();
        let export_path = temp_dir.path().join("export.log");

        // Log events
        ActivationAuditTrail::log_event(
            "activation_requested",
            "test-template",
            "Request",
            audit_path,
        )
        .unwrap();

        // Export
        let result = ActivationAuditTrail::export_audit_trail(audit_path, &export_path);
        assert!(result.is_ok());
        assert!(export_path.exists());
    }
}

