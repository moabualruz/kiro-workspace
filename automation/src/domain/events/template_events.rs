//! Template domain events
//!
//! Events representing significant business occurrences related to templates.

use super::DomainEvent;
use chrono::{DateTime, Utc};

/// Event fired when a template is created
#[derive(Debug, Clone)]
pub struct TemplateCreatedEvent {
    pub template_id: String,
    pub project_id: String,
    pub name: String,
    pub timestamp: DateTime<Utc>,
}

impl DomainEvent for TemplateCreatedEvent {
    fn event_type(&self) -> &'static str {
        "TemplateCreated"
    }

    fn timestamp(&self) -> DateTime<Utc> {
        self.timestamp
    }

    fn aggregate_id(&self) -> &str {
        &self.template_id
    }

    fn description(&self) -> String {
        format!(
            "Template '{}' created in project '{}' at {}",
            self.name, self.project_id, self.timestamp
        )
    }
}

/// Event fired when a template is updated
#[derive(Debug, Clone)]
pub struct TemplateUpdatedEvent {
    pub template_id: String,
    pub project_id: String,
    pub name: String,
    pub timestamp: DateTime<Utc>,
}

impl DomainEvent for TemplateUpdatedEvent {
    fn event_type(&self) -> &'static str {
        "TemplateUpdated"
    }

    fn timestamp(&self) -> DateTime<Utc> {
        self.timestamp
    }

    fn aggregate_id(&self) -> &str {
        &self.template_id
    }

    fn description(&self) -> String {
        format!("Template '{}' updated at {}", self.name, self.timestamp)
    }
}

/// Event fired when a template is deleted
#[derive(Debug, Clone)]
pub struct TemplateDeletedEvent {
    pub template_id: String,
    pub project_id: String,
    pub timestamp: DateTime<Utc>,
}

impl DomainEvent for TemplateDeletedEvent {
    fn event_type(&self) -> &'static str {
        "TemplateDeleted"
    }

    fn timestamp(&self) -> DateTime<Utc> {
        self.timestamp
    }

    fn aggregate_id(&self) -> &str {
        &self.template_id
    }

    fn description(&self) -> String {
        format!(
            "Template deleted from project '{}' at {}",
            self.project_id, self.timestamp
        )
    }
}
