//! Project domain events
//!
//! Events representing significant business occurrences related to projects.

use super::DomainEvent;
use chrono::{DateTime, Utc};

/// Event fired when a project is created
#[derive(Debug, Clone)]
pub struct ProjectCreatedEvent {
    pub project_id: String,
    pub workspace_id: String,
    pub name: String,
    pub timestamp: DateTime<Utc>,
}

impl DomainEvent for ProjectCreatedEvent {
    fn event_type(&self) -> &'static str {
        "ProjectCreated"
    }

    fn timestamp(&self) -> DateTime<Utc> {
        self.timestamp
    }

    fn aggregate_id(&self) -> &str {
        &self.project_id
    }

    fn description(&self) -> String {
        format!(
            "Project '{}' created in workspace '{}' at {}",
            self.name, self.workspace_id, self.timestamp
        )
    }
}

/// Event fired when a project is updated
#[derive(Debug, Clone)]
pub struct ProjectUpdatedEvent {
    pub project_id: String,
    pub workspace_id: String,
    pub name: String,
    pub timestamp: DateTime<Utc>,
}

impl DomainEvent for ProjectUpdatedEvent {
    fn event_type(&self) -> &'static str {
        "ProjectUpdated"
    }

    fn timestamp(&self) -> DateTime<Utc> {
        self.timestamp
    }

    fn aggregate_id(&self) -> &str {
        &self.project_id
    }

    fn description(&self) -> String {
        format!("Project '{}' updated at {}", self.name, self.timestamp)
    }
}

/// Event fired when a project is deleted
#[derive(Debug, Clone)]
pub struct ProjectDeletedEvent {
    pub project_id: String,
    pub workspace_id: String,
    pub timestamp: DateTime<Utc>,
}

impl DomainEvent for ProjectDeletedEvent {
    fn event_type(&self) -> &'static str {
        "ProjectDeleted"
    }

    fn timestamp(&self) -> DateTime<Utc> {
        self.timestamp
    }

    fn aggregate_id(&self) -> &str {
        &self.project_id
    }

    fn description(&self) -> String {
        format!(
            "Project deleted from workspace '{}' at {}",
            self.workspace_id, self.timestamp
        )
    }
}
