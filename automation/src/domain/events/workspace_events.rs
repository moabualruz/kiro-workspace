//! Workspace domain events
//!
//! Events representing significant business occurrences related to workspaces.

use super::DomainEvent;
use chrono::{DateTime, Utc};

/// Event fired when a workspace is created
#[derive(Debug, Clone)]
pub struct WorkspaceCreatedEvent {
    pub workspace_id: String,
    pub name: String,
    pub timestamp: DateTime<Utc>,
}

impl DomainEvent for WorkspaceCreatedEvent {
    fn event_type(&self) -> &'static str {
        "WorkspaceCreated"
    }

    fn timestamp(&self) -> DateTime<Utc> {
        self.timestamp
    }

    fn aggregate_id(&self) -> &str {
        &self.workspace_id
    }

    fn description(&self) -> String {
        format!("Workspace '{}' created at {}", self.name, self.timestamp)
    }
}

/// Event fired when a workspace is updated
#[derive(Debug, Clone)]
pub struct WorkspaceUpdatedEvent {
    pub workspace_id: String,
    pub name: String,
    pub timestamp: DateTime<Utc>,
}

impl DomainEvent for WorkspaceUpdatedEvent {
    fn event_type(&self) -> &'static str {
        "WorkspaceUpdated"
    }

    fn timestamp(&self) -> DateTime<Utc> {
        self.timestamp
    }

    fn aggregate_id(&self) -> &str {
        &self.workspace_id
    }

    fn description(&self) -> String {
        format!("Workspace '{}' updated at {}", self.name, self.timestamp)
    }
}

/// Event fired when a workspace is deleted
#[derive(Debug, Clone)]
pub struct WorkspaceDeletedEvent {
    pub workspace_id: String,
    pub timestamp: DateTime<Utc>,
}

impl DomainEvent for WorkspaceDeletedEvent {
    fn event_type(&self) -> &'static str {
        "WorkspaceDeleted"
    }

    fn timestamp(&self) -> DateTime<Utc> {
        self.timestamp
    }

    fn aggregate_id(&self) -> &str {
        &self.workspace_id
    }

    fn description(&self) -> String {
        format!("Workspace deleted at {}", self.timestamp)
    }
}
