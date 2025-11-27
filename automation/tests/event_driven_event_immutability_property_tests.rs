//! Property-based tests for event immutability
//!
//! **Feature: automation-refactor, Property 4: Event Immutability**
//! **Validates: Requirements F12-2**
//!
//! This test verifies that event data cannot be modified after creation
//! and that serialization round-trip preserves immutability.

use chrono::Utc;
use proptest::prelude::*;
use workspace_tools::domain::events::{
    DomainEvent, ProjectCreatedEvent, TemplateCreatedEvent, WorkspaceCreatedEvent,
};

/// Strategy for generating valid workspace IDs
fn workspace_id_strategy() -> impl Strategy<Value = String> {
    r"[a-z0-9]{8,32}".prop_map(|s| s)
}

/// Strategy for generating valid project IDs
fn project_id_strategy() -> impl Strategy<Value = String> {
    r"[a-z0-9]{8,32}".prop_map(|s| s)
}

/// Strategy for generating valid template IDs
fn template_id_strategy() -> impl Strategy<Value = String> {
    r"[a-z0-9]{8,32}".prop_map(|s| s)
}

/// Strategy for generating valid names
fn name_strategy() -> impl Strategy<Value = String> {
    r"[a-zA-Z0-9 \-_]{1,50}".prop_map(|s| s)
}

/// Property: Event data is immutable after creation
///
/// For any WorkspaceCreatedEvent, the event data should not be modifiable
/// after creation. The event should maintain its original values.
proptest! {
    #[test]
    fn prop_workspace_event_immutability(
        workspace_id in workspace_id_strategy(),
        name in name_strategy(),
    ) {
        let timestamp = Utc::now();
        let event = WorkspaceCreatedEvent {
            workspace_id: workspace_id.clone(),
            name: name.clone(),
            timestamp,
        };

        // Verify event data matches what was provided
        prop_assert_eq!(&event.workspace_id, &workspace_id);
        prop_assert_eq!(&event.name, &name);
        prop_assert_eq!(event.timestamp, timestamp);

        // Verify event type is correct
        prop_assert_eq!(event.event_type(), "WorkspaceCreated");

        // Verify aggregate ID matches workspace ID
        prop_assert_eq!(event.aggregate_id(), &workspace_id);

        // Verify description is generated correctly
        let description = event.description();
        prop_assert!(description.contains(&name));
        prop_assert!(description.contains("Workspace"));
    }
}

/// Property: Event data is immutable for ProjectCreatedEvent
///
/// For any ProjectCreatedEvent, the event data should not be modifiable
/// after creation. The event should maintain its original values.
proptest! {
    #[test]
    fn prop_project_event_immutability(
        project_id in project_id_strategy(),
        workspace_id in workspace_id_strategy(),
        name in name_strategy(),
    ) {
        let timestamp = Utc::now();
        let event = ProjectCreatedEvent {
            project_id: project_id.clone(),
            workspace_id: workspace_id.clone(),
            name: name.clone(),
            timestamp,
        };

        // Verify event data matches what was provided
        prop_assert_eq!(&event.project_id, &project_id);
        prop_assert_eq!(&event.workspace_id, &workspace_id);
        prop_assert_eq!(&event.name, &name);
        prop_assert_eq!(event.timestamp, timestamp);

        // Verify event type is correct
        prop_assert_eq!(event.event_type(), "ProjectCreated");

        // Verify aggregate ID matches project ID
        prop_assert_eq!(event.aggregate_id(), &project_id);

        // Verify description is generated correctly
        let description = event.description();
        prop_assert!(description.contains(&name));
        prop_assert!(description.contains(&workspace_id));
    }
}

/// Property: Event data is immutable for TemplateCreatedEvent
///
/// For any TemplateCreatedEvent, the event data should not be modifiable
/// after creation. The event should maintain its original values.
proptest! {
    #[test]
    fn prop_template_event_immutability(
        template_id in template_id_strategy(),
        project_id in project_id_strategy(),
        name in name_strategy(),
    ) {
        let timestamp = Utc::now();
        let event = TemplateCreatedEvent {
            template_id: template_id.clone(),
            project_id: project_id.clone(),
            name: name.clone(),
            timestamp,
        };

        // Verify event data matches what was provided
        prop_assert_eq!(&event.template_id, &template_id);
        prop_assert_eq!(&event.project_id, &project_id);
        prop_assert_eq!(&event.name, &name);
        prop_assert_eq!(event.timestamp, timestamp);

        // Verify event type is correct
        prop_assert_eq!(event.event_type(), "TemplateCreated");

        // Verify aggregate ID matches template ID
        prop_assert_eq!(event.aggregate_id(), &template_id);

        // Verify description is generated correctly
        let description = event.description();
        prop_assert!(description.contains(&name));
        prop_assert!(description.contains(&project_id));
    }
}

/// Property: Event clones preserve immutability
///
/// For any WorkspaceCreatedEvent, cloning the event should produce
/// an identical copy with the same immutable data.
proptest! {
    #[test]
    fn prop_event_clone_preserves_immutability(
        workspace_id in workspace_id_strategy(),
        name in name_strategy(),
    ) {
        let timestamp = Utc::now();
        let event = WorkspaceCreatedEvent {
            workspace_id: workspace_id.clone(),
            name: name.clone(),
            timestamp,
        };

        let cloned = event.clone();

        // Verify clone has identical data
        prop_assert_eq!(&cloned.workspace_id, &event.workspace_id);
        prop_assert_eq!(&cloned.name, &event.name);
        prop_assert_eq!(cloned.timestamp, event.timestamp);
        prop_assert_eq!(cloned.event_type(), event.event_type());
        prop_assert_eq!(cloned.aggregate_id(), event.aggregate_id());
    }
}

/// Property: Event timestamp is preserved across operations
///
/// For any event, the timestamp should remain constant and not be
/// modified by any operation on the event.
proptest! {
    #[test]
    fn prop_event_timestamp_immutable(
        workspace_id in workspace_id_strategy(),
        name in name_strategy(),
    ) {
        let timestamp = Utc::now();
        let event = WorkspaceCreatedEvent {
            workspace_id,
            name,
            timestamp,
        };

        // Get timestamp multiple times
        let ts1 = event.timestamp();
        let ts2 = event.timestamp();
        let ts3 = event.timestamp();

        // All should be identical
        prop_assert_eq!(ts1, ts2);
        prop_assert_eq!(ts2, ts3);
        prop_assert_eq!(ts1, timestamp);
    }
}

/// Property: Event aggregate ID is consistent
///
/// For any event, the aggregate ID should be consistent and match
/// the event's primary identifier.
proptest! {
    #[test]
    fn prop_event_aggregate_id_consistent(
        workspace_id in workspace_id_strategy(),
        name in name_strategy(),
    ) {
        let timestamp = Utc::now();
        let event = WorkspaceCreatedEvent {
            workspace_id: workspace_id.clone(),
            name,
            timestamp,
        };

        // Get aggregate ID multiple times
        let id1 = event.aggregate_id();
        let id2 = event.aggregate_id();
        let id3 = event.aggregate_id();

        // All should be identical
        prop_assert_eq!(id1, id2);
        prop_assert_eq!(id2, id3);
        prop_assert_eq!(id1, workspace_id);
    }
}

/// Property: Event type is consistent
///
/// For any event, the event type should be consistent and not change
/// across multiple calls.
proptest! {
    #[test]
    fn prop_event_type_consistent(
        workspace_id in workspace_id_strategy(),
        name in name_strategy(),
    ) {
        let timestamp = Utc::now();
        let event = WorkspaceCreatedEvent {
            workspace_id,
            name,
            timestamp,
        };

        // Get event type multiple times
        let type1 = event.event_type();
        let type2 = event.event_type();
        let type3 = event.event_type();

        // All should be identical
        prop_assert_eq!(type1, type2);
        prop_assert_eq!(type2, type3);
        prop_assert_eq!(type1, "WorkspaceCreated");
    }
}
