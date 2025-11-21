//! Test utilities for audit log verification

use crate::governance::enterprise_models::{AuditEvent, AuditEventType};

/// Audit log verification utilities
pub struct AuditLogVerifier;

impl AuditLogVerifier {
    /// Verify that an event exists in the audit log
    pub fn verify_event_exists(
        events: &[AuditEvent],
        event_type: AuditEventType,
        project_id: &str,
    ) -> bool {
        events.iter().any(|e| {
            e.event_type == event_type && e.project_id == project_id
        })
    }

    /// Verify that an event exists with specific details
    pub fn verify_event_with_details(
        events: &[AuditEvent],
        event_type: AuditEventType,
        project_id: &str,
        detail_key: &str,
        detail_value: &str,
    ) -> bool {
        events.iter().any(|e| {
            e.event_type == event_type
                && e.project_id == project_id
                && e.details.get(detail_key).map_or(false, |v| v == detail_value)
        })
    }

    /// Count events of a specific type
    pub fn count_events_by_type(events: &[AuditEvent], event_type: AuditEventType) -> usize {
        events.iter().filter(|e| e.event_type == event_type).count()
    }

    /// Count events for a specific project
    pub fn count_events_by_project(events: &[AuditEvent], project_id: &str) -> usize {
        events.iter().filter(|e| e.project_id == project_id).count()
    }

    /// Get events for a specific project
    pub fn get_events_by_project(events: &[AuditEvent], project_id: &str) -> Vec<AuditEvent> {
        events
            .iter()
            .filter(|e| e.project_id == project_id)
            .cloned()
            .collect()
    }

    /// Get events of a specific type
    pub fn get_events_by_type(events: &[AuditEvent], event_type: AuditEventType) -> Vec<AuditEvent> {
        events
            .iter()
            .filter(|e| e.event_type == event_type)
            .cloned()
            .collect()
    }

    /// Verify event order (first event should come before second)
    pub fn verify_event_order(
        events: &[AuditEvent],
        first_event_type: AuditEventType,
        second_event_type: AuditEventType,
    ) -> bool {
        let first_index = events
            .iter()
            .position(|e| e.event_type == first_event_type);
        let second_index = events
            .iter()
            .position(|e| e.event_type == second_event_type);

        match (first_index, second_index) {
            (Some(first), Some(second)) => first < second,
            _ => false,
        }
    }

    /// Verify that all events have timestamps
    pub fn verify_all_events_have_timestamps(events: &[AuditEvent]) -> bool {
        events.iter().all(|e| !e.timestamp.is_empty())
    }

    /// Verify that all events have user IDs
    pub fn verify_all_events_have_user_ids(events: &[AuditEvent]) -> bool {
        events.iter().all(|e| !e.user_id.is_empty())
    }

    /// Verify that all events have project IDs
    pub fn verify_all_events_have_project_ids(events: &[AuditEvent]) -> bool {
        events.iter().all(|e| !e.project_id.is_empty())
    }
}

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
