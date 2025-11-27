//! Domain event handlers for event-driven architecture.
//!
//! This module provides handlers for domain events that are published through
//! the event bus. These handlers implement side effects such as logging,
//! notifications, and other reactive behaviors.
//!
//! # Architecture
//!
//! Domain event handlers:
//! - Process domain events from the event bus
//! - Implement side effects (logging, notifications, etc.)
//! - Are isolated from each other (failures don't cascade)
//! - Use dependency injection for external services
//! - Are registered with the event bus at startup

use crate::application::event_bus::EventHandler;
use crate::domain::events::{
    DomainEvent, ProjectCreatedEvent, ProjectDeletedEvent, ProjectUpdatedEvent,
    TemplateCreatedEvent, TemplateDeletedEvent, TemplateUpdatedEvent, WorkspaceCreatedEvent,
    WorkspaceDeletedEvent, WorkspaceUpdatedEvent,
};
use std::any::Any;

/// Handler for workspace created events.
pub struct WorkspaceCreatedHandler;

impl WorkspaceCreatedHandler {
    /// Creates a new WorkspaceCreatedHandler.
    pub fn new() -> Self {
        Self
    }
}

impl Default for WorkspaceCreatedHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl EventHandler for WorkspaceCreatedHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        if let Some(evt) = event.downcast_ref::<WorkspaceCreatedEvent>() {
            eprintln!(
                "WorkspaceCreatedHandler: Workspace '{}' created (ID: {})",
                evt.name, evt.workspace_id
            );
            // In a real implementation, this would:
            // - Send notification to workspace owner
            // - Initialize workspace metadata
            // - Create default workspace structure
            Ok(())
        } else {
            Err("Event is not a WorkspaceCreatedEvent".to_string())
        }
    }

    fn name(&self) -> &str {
        "WorkspaceCreatedHandler"
    }
}

/// Handler for workspace updated events.
pub struct WorkspaceUpdatedHandler;

impl WorkspaceUpdatedHandler {
    /// Creates a new WorkspaceUpdatedHandler.
    pub fn new() -> Self {
        Self
    }
}

impl Default for WorkspaceUpdatedHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl EventHandler for WorkspaceUpdatedHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        if let Some(evt) = event.downcast_ref::<WorkspaceUpdatedEvent>() {
            eprintln!(
                "WorkspaceUpdatedHandler: Workspace '{}' updated (ID: {})",
                evt.name, evt.workspace_id
            );
            // In a real implementation, this would:
            // - Update workspace metadata
            // - Notify workspace members of changes
            // - Update search indexes
            Ok(())
        } else {
            Err("Event is not a WorkspaceUpdatedEvent".to_string())
        }
    }

    fn name(&self) -> &str {
        "WorkspaceUpdatedHandler"
    }
}

/// Handler for workspace deleted events.
pub struct WorkspaceDeletedHandler;

impl WorkspaceDeletedHandler {
    /// Creates a new WorkspaceDeletedHandler.
    pub fn new() -> Self {
        Self
    }
}

impl Default for WorkspaceDeletedHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl EventHandler for WorkspaceDeletedHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        if let Some(evt) = event.downcast_ref::<WorkspaceDeletedEvent>() {
            eprintln!(
                "WorkspaceDeletedHandler: Workspace deleted (ID: {})",
                evt.workspace_id
            );
            // In a real implementation, this would:
            // - Archive workspace data
            // - Notify workspace members
            // - Clean up temporary files
            // - Remove from search indexes
            Ok(())
        } else {
            Err("Event is not a WorkspaceDeletedEvent".to_string())
        }
    }

    fn name(&self) -> &str {
        "WorkspaceDeletedHandler"
    }
}

/// Handler for project created events.
pub struct ProjectCreatedHandler;

impl ProjectCreatedHandler {
    /// Creates a new ProjectCreatedHandler.
    pub fn new() -> Self {
        Self
    }
}

impl Default for ProjectCreatedHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl EventHandler for ProjectCreatedHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        if let Some(evt) = event.downcast_ref::<ProjectCreatedEvent>() {
            eprintln!(
                "ProjectCreatedHandler: Project '{}' created (ID: {})",
                evt.name, evt.project_id
            );
            // In a real implementation, this would:
            // - Create default project structure
            // - Initialize project metadata
            // - Send notification to project owner
            Ok(())
        } else {
            Err("Event is not a ProjectCreatedEvent".to_string())
        }
    }

    fn name(&self) -> &str {
        "ProjectCreatedHandler"
    }
}

/// Handler for project updated events.
pub struct ProjectUpdatedHandler;

impl ProjectUpdatedHandler {
    /// Creates a new ProjectUpdatedHandler.
    pub fn new() -> Self {
        Self
    }
}

impl Default for ProjectUpdatedHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl EventHandler for ProjectUpdatedHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        if let Some(evt) = event.downcast_ref::<ProjectUpdatedEvent>() {
            eprintln!(
                "ProjectUpdatedHandler: Project '{}' updated (ID: {})",
                evt.name, evt.project_id
            );
            // In a real implementation, this would:
            // - Update project metadata
            // - Notify project members
            // - Update search indexes
            Ok(())
        } else {
            Err("Event is not a ProjectUpdatedEvent".to_string())
        }
    }

    fn name(&self) -> &str {
        "ProjectUpdatedHandler"
    }
}

/// Handler for project deleted events.
pub struct ProjectDeletedHandler;

impl ProjectDeletedHandler {
    /// Creates a new ProjectDeletedHandler.
    pub fn new() -> Self {
        Self
    }
}

impl Default for ProjectDeletedHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl EventHandler for ProjectDeletedHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        if let Some(evt) = event.downcast_ref::<ProjectDeletedEvent>() {
            eprintln!(
                "ProjectDeletedHandler: Project deleted (ID: {})",
                evt.project_id
            );
            // In a real implementation, this would:
            // - Archive project data
            // - Notify project members
            // - Clean up temporary files
            Ok(())
        } else {
            Err("Event is not a ProjectDeletedEvent".to_string())
        }
    }

    fn name(&self) -> &str {
        "ProjectDeletedHandler"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_workspace_created_handler_creation() {
        let handler = WorkspaceCreatedHandler::new();
        assert_eq!(handler.name(), "WorkspaceCreatedHandler");
    }

    #[test]
    fn test_workspace_created_handler_default() {
        let handler = WorkspaceCreatedHandler::default();
        assert_eq!(handler.name(), "WorkspaceCreatedHandler");
    }

    #[test]
    fn test_workspace_updated_handler_creation() {
        let handler = WorkspaceUpdatedHandler::new();
        assert_eq!(handler.name(), "WorkspaceUpdatedHandler");
    }

    #[test]
    fn test_workspace_deleted_handler_creation() {
        let handler = WorkspaceDeletedHandler::new();
        assert_eq!(handler.name(), "WorkspaceDeletedHandler");
    }

    #[test]
    fn test_project_created_handler_creation() {
        let handler = ProjectCreatedHandler::new();
        assert_eq!(handler.name(), "ProjectCreatedHandler");
    }

    #[test]
    fn test_project_updated_handler_creation() {
        let handler = ProjectUpdatedHandler::new();
        assert_eq!(handler.name(), "ProjectUpdatedHandler");
    }

    #[test]
    fn test_project_deleted_handler_creation() {
        let handler = ProjectDeletedHandler::new();
        assert_eq!(handler.name(), "ProjectDeletedHandler");
    }

    #[test]
    fn test_workspace_created_handler_handles_event() {
        use chrono::Utc;

        let handler = WorkspaceCreatedHandler::new();
        let event = WorkspaceCreatedEvent {
            workspace_id: "ws-123".to_string(),
            name: "Test Workspace".to_string(),
            timestamp: Utc::now(),
        };

        let result = handler.handle(&event);
        assert!(result.is_ok());
    }

    #[test]
    fn test_workspace_created_handler_rejects_wrong_event() {
        let handler = WorkspaceCreatedHandler::new();
        let wrong_event = "not an event";

        let result = handler.handle(&wrong_event);
        assert!(result.is_err());
    }

    #[test]
    fn test_project_created_handler_handles_event() {
        use chrono::Utc;

        let handler = ProjectCreatedHandler::new();
        let event = ProjectCreatedEvent {
            project_id: "proj-123".to_string(),
            workspace_id: "ws-123".to_string(),
            name: "Test Project".to_string(),
            timestamp: Utc::now(),
        };

        let result = handler.handle(&event);
        assert!(result.is_ok());
    }
}
