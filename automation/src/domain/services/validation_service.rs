//! Domain validation service
//!
//! Provides validation logic for domain entities and value objects.

use crate::domain::entities::{Workspace, Project, Template, AggregateRoot};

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

    /// Validate that a project belongs to a workspace
    pub fn validate_project_workspace_relationship(
        project: &Project,
        workspace_id: &str,
    ) -> Result<(), String> {
        if project.workspace_id() != workspace_id {
            return Err(format!(
                "Project {} does not belong to workspace {}",
                project.id(),
                workspace_id
            ));
        }
        Ok(())
    }

    /// Validate that a template belongs to a project
    pub fn validate_template_project_relationship(
        template: &Template,
        project_id: &str,
    ) -> Result<(), String> {
        if template.project_id() != project_id {
            return Err(format!(
                "Template {} does not belong to project {}",
                template.id(),
                project_id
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
        let project = Project::new(
            "proj-1".to_string(),
            "ws-1".to_string(),
            "Test".to_string(),
        )
        .unwrap();
        assert!(
            ValidationService::validate_project_workspace_relationship(&project, "ws-1").is_ok()
        );
    }

    #[test]
    fn test_validate_project_workspace_relationship_fails() {
        let project = Project::new(
            "proj-1".to_string(),
            "ws-1".to_string(),
            "Test".to_string(),
        )
        .unwrap();
        assert!(
            ValidationService::validate_project_workspace_relationship(&project, "ws-2").is_err()
        );
    }
}
