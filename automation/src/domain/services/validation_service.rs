//! Domain validation service
//!
//! Provides validation logic for domain entities and value objects.

use crate::domain::entities::{AggregateRoot, Project, Template, Workspace};

/// Domain validation service
///
/// Provides stateless validation logic for domain entities.
/// This service encapsulates business rules that don't naturally belong
/// to a single entity.
pub struct ValidationService;

impl ValidationService {
    /// Validate a workspace
    pub fn validate_workspace(workspace: &Workspace) -> Result<(), String> {
        workspace.validate()
    }

    /// Validate a project
    pub fn validate_project(project: &Project) -> Result<(), String> {
        project.validate()
    }

    /// Validate a template
    pub fn validate_template(template: &Template) -> Result<(), String> {
        template.validate()
    }

    /// Validate that a project belongs to a workspace using borrowed references
    pub fn validate_project_workspace_relationship(
        project: &Project,
        workspace_id: &str,
    ) -> Result<(), String> {
        Self::validate_relationship(
            project.workspace_id(),
            workspace_id,
            "Project",
            project.id(),
            "workspace",
        )
    }

    /// Validate that a template belongs to a project using borrowed references
    pub fn validate_template_project_relationship(
        template: &Template,
        project_id: &str,
    ) -> Result<(), String> {
        Self::validate_relationship(
            template.project_id(),
            project_id,
            "Template",
            template.id(),
            "project",
        )
    }

    /// Helper method to validate relationships using borrowed references
    fn validate_relationship(
        actual_id: &str,
        expected_id: &str,
        entity_type: &str,
        entity_id: &str,
        parent_type: &str,
    ) -> Result<(), String> {
        if actual_id != expected_id {
            return Err(format!(
                "{} {} does not belong to {} {}",
                entity_type, entity_id, parent_type, expected_id
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_workspace_success() {
        let workspace = Workspace::new("ws-1".to_string(), "Test".to_string()).unwrap();
        assert!(ValidationService::validate_workspace(&workspace).is_ok());
    }

    #[test]
    fn test_validate_project_workspace_relationship() {
        let project =
            Project::new("proj-1".to_string(), "ws-1".to_string(), "Test".to_string()).unwrap();
        assert!(
            ValidationService::validate_project_workspace_relationship(&project, "ws-1").is_ok()
        );
    }

    #[test]
    fn test_validate_project_workspace_relationship_fails() {
        let project =
            Project::new("proj-1".to_string(), "ws-1".to_string(), "Test".to_string()).unwrap();
        assert!(
            ValidationService::validate_project_workspace_relationship(&project, "ws-2").is_err()
        );
    }
}
