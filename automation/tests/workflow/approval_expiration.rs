#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    #[test]
    fn test_expiration_event_creation() {
        let expires_at = Utc::now() + Duration::hours(24);
        let event = ApprovalExpirationEvent::new("approval-1".to_string(), expires_at);

        assert_eq!(event.approval_request_id, "approval-1");
        assert!(!event.is_expired());
        assert!(!event.notification_sent);
    }

    #[test]
    fn test_expiration_notification() {
        let expires_at = Utc::now() + Duration::hours(24);
        let notification = ExpirationNotification::new(
            "approval-1".to_string(),
            expires_at,
            vec!["Architect".to_string(), "Developer".to_string()],
        );

        assert_eq!(notification.approval_request_id, "approval-1");
        assert_eq!(notification.pending_approvers.len(), 2);
        assert!(notification.hours_until_expiration > 0);
    }

    #[test]
    fn test_approval_expiration_engine() {
        let config = ApprovalExpirationConfig::default();
        let mut engine = ApprovalExpirationEngine::new(config);

        let expires_at = Utc::now() + Duration::hours(24);
        assert!(engine
            .register_approval("approval-1".to_string(), expires_at)
            .is_ok());

        assert!(engine.get_event("approval-1").is_some());
    }

    #[test]
    fn test_check_expiring_approvals() {
        let config = ApprovalExpirationConfig::default();
        let mut engine = ApprovalExpirationEngine::new(config);

        // Register approval that will expire soon
        let expires_at = Utc::now() + Duration::hours(12);
        engine
            .register_approval("approval-1".to_string(), expires_at)
            .unwrap();

        let mut pending_approvers = HashMap::new();
        pending_approvers.insert("approval-1".to_string(), vec!["Architect".to_string()]);

        let notifications = engine.check_expiring_approvals(pending_approvers).unwrap();

        // Should generate notification since it's within notify_before_hours (24)
        assert!(!notifications.is_empty());
    }

    #[test]
    fn test_auto_rejection_of_expired() {
        let config = ApprovalExpirationConfig {
            enabled: true,
            default_expiration_hours: 72,
            notify_before_hours: 24,
            auto_reject_expired: true,
            escalate_on_expiration: false,
            escalation_role: None,
        };

        let mut engine = ApprovalExpirationEngine::new(config);

        // Register approval that is already expired
        let expires_at = Utc::now() - Duration::hours(1);
        engine
            .register_approval("approval-1".to_string(), expires_at)
            .unwrap();

        let rejections = engine.check_expired_approvals().unwrap();

        assert_eq!(rejections.len(), 1);
        assert_eq!(rejections[0], "approval-1");
    }

    #[test]
    fn test_expiring_soon_approvals() {
        let config = ApprovalExpirationConfig::default();
        let mut engine = ApprovalExpirationEngine::new(config);

        // Register approval expiring in 12 hours
        let expires_at = Utc::now() + Duration::hours(12);
        engine
            .register_approval("approval-1".to_string(), expires_at)
            .unwrap();

        // Register approval expiring in 48 hours
        let expires_at = Utc::now() + Duration::hours(48);
        engine
            .register_approval("approval-2".to_string(), expires_at)
            .unwrap();

        let expiring_soon = engine.get_expiring_soon_approvals();

        // Only approval-1 should be in expiring soon (within 24 hours)
        assert_eq!(expiring_soon.len(), 1);
        assert_eq!(expiring_soon[0].approval_request_id, "approval-1");
    }

    #[test]
    fn test_notification_sent_flag() {
        let expires_at = Utc::now() + Duration::hours(24);
        let mut event = ApprovalExpirationEvent::new("approval-1".to_string(), expires_at);

        assert!(!event.notification_sent);
        event.mark_notification_sent();
        assert!(event.notification_sent);
        assert!(event.notification_sent_at.is_some());
    }

    #[test]
    fn test_auto_rejection_flag() {
        let expires_at = Utc::now() - Duration::hours(1);
        let mut event = ApprovalExpirationEvent::new("approval-1".to_string(), expires_at);

        assert!(!event.auto_rejected);
        event.mark_auto_rejected();
        assert!(event.auto_rejected);
        assert!(event.auto_rejected_at.is_some());
    }
}

