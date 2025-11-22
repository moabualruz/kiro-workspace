#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn create_test_event(event_type: AuditEventType, project_id: &str) -> AuditEvent {
        AuditEvent {
            id: "event-1".to_string(),
            timestamp: "2024-01-01T00:00:00Z".to_string(),
            event_type,
            project_id: project_id.to_string(),
            user_id: "user-1".to_string(),
            details: HashMap::new(),
            ip_address: None,
        }
    }

    #[test]
    fn test_verify_event_exists() {
        let events = vec![create_test_event(AuditEventType::DocumentUpload, "project-1")];

        assert!(AuditLogVerifier::verify_event_exists(
            &events,
            AuditEventType::DocumentUpload,
            "project-1"
        ));

        assert!(!AuditLogVerifier::verify_event_exists(
            &events,
            AuditEventType::ProjectGeneration,
            "project-1"
        ));
    }

    #[test]
    fn test_count_events_by_type() {
        let events = vec![
            create_test_event(AuditEventType::DocumentUpload, "project-1"),
            create_test_event(AuditEventType::DocumentUpload, "project-1"),
            create_test_event(AuditEventType::ProjectGeneration, "project-1"),
        ];

        assert_eq!(
            AuditLogVerifier::count_events_by_type(&events, AuditEventType::DocumentUpload),
            2
        );
        assert_eq!(
            AuditLogVerifier::count_events_by_type(&events, AuditEventType::ProjectGeneration),
            1
        );
    }

    #[test]
    fn test_verify_all_events_have_timestamps() {
        let events = vec![create_test_event(AuditEventType::DocumentUpload, "project-1")];
        assert!(AuditLogVerifier::verify_all_events_have_timestamps(&events));
    }

    #[test]
    fn test_verify_all_events_have_user_ids() {
        let events = vec![create_test_event(AuditEventType::DocumentUpload, "project-1")];
        assert!(AuditLogVerifier::verify_all_events_have_user_ids(&events));
    }
}

