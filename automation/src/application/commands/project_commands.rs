//! Project-related command types.

use super::Command;
use crate::application::errors::CommandError;
use crate::application::validation::CommandValidator;

/// Command to create a new project.
#[derive(Debug, Clone)]
pub struct CreateProjectCommand {
    pub name: String,
    pub architecture: String,
    pub technology_stack: String,
    pub workspace_type: String,
    pub compliance_requirements: Vec<String>,
}

impl CreateProjectCommand {
    /// Creates a new CreateProjectCommand.
    pub fn new(
        name: String,
        architecture: String,
        technology_stack: String,
        workspace_type: String,
        compliance_requirements: Vec<String>,
    ) -> Self {
        Self {
            name,
            architecture,
            technology_stack,
            workspace_type,
            compliance_requirements,
        }
    }
}

impl Command for CreateProjectCommand {
    type Output = String;
    type Error = CommandError;

    fn command_type(&self) -> &'static str {
        "CreateProject"
    }
}

/// Command to list projects.
#[derive(Debug, Clone)]
pub struct ListProjectsCommand {
    pub filter: Option<String>,
    pub limit: Option<usize>,
}

impl ListProjectsCommand {
    /// Creates a new ListProjectsCommand.
    pub fn new(filter: Option<String>, limit: Option<usize>) -> Self {
        Self { filter, limit }
    }
}

impl Command for ListProjectsCommand {
    type Output = Vec<String>;
    type Error = CommandError;

    fn command_type(&self) -> &'static str {
        "ListProjects"
    }
}

/// Command to get project information.
#[derive(Debug, Clone)]
pub struct GetProjectCommand {
    pub project_id: String,
}

impl GetProjectCommand {
    /// Creates a new GetProjectCommand.
    pub fn new(project_id: String) -> Self {
        Self { project_id }
    }
}

impl Command for GetProjectCommand {
    type Output = String;
    type Error = CommandError;

    fn command_type(&self) -> &'static str {
        "GetProject"
    }
}

/// Command to archive a project.
#[derive(Debug, Clone)]
pub struct ArchiveProjectCommand {
    pub project_id: String,
    pub reason: Option<String>,
}

impl ArchiveProjectCommand {
    /// Creates a new ArchiveProjectCommand.
    pub fn new(project_id: String, reason: Option<String>) -> Self {
        Self { project_id, reason }
    }
}

impl Command for ArchiveProjectCommand {
    type Output = ();
    type Error = CommandError;

    fn command_type(&self) -> &'static str {
        "ArchiveProject"
    }
}

// Validation implementations

impl CommandValidator for CreateProjectCommand {
    fn validate(&self) -> Result<(), CommandError> {
        if self.name.is_empty() {
            return Err(CommandError::ValidationError {
                command_type: self.command_type().to_string(),
                reason: "Project name cannot be empty".to_string(),
            });
        }

        if self.name.len() > 255 {
            return Err(CommandError::ValidationError {
                command_type: self.command_type().to_string(),
                reason: "Project name must be at most 255 characters".to_string(),
            });
        }

        if self.architecture.is_empty() {
            return Err(CommandError::ValidationError {
                command_type: self.command_type().to_string(),
                reason: "Architecture cannot be empty".to_string(),
            });
        }

        if self.technology_stack.is_empty() {
            return Err(CommandError::ValidationError {
                command_type: self.command_type().to_string(),
                reason: "Technology stack cannot be empty".to_string(),
            });
        }

        if self.workspace_type.is_empty() {
            return Err(CommandError::ValidationError {
                command_type: self.command_type().to_string(),
                reason: "Workspace type cannot be empty".to_string(),
            });
        }

        Ok(())
    }
}

impl CommandValidator for ListProjectsCommand {
    fn validate(&self) -> Result<(), CommandError> {
        if let Some(limit) = self.limit {
            if limit == 0 {
                return Err(CommandError::ValidationError {
                    command_type: self.command_type().to_string(),
                    reason: "Limit must be greater than 0".to_string(),
                });
            }
            if limit > 10000 {
                return Err(CommandError::ValidationError {
                    command_type: self.command_type().to_string(),
                    reason: "Limit must be at most 10000".to_string(),
                });
            }
        }

        Ok(())
    }
}

impl CommandValidator for GetProjectCommand {
    fn validate(&self) -> Result<(), CommandError> {
        if self.project_id.is_empty() {
            return Err(CommandError::ValidationError {
                command_type: self.command_type().to_string(),
                reason: "Project ID cannot be empty".to_string(),
            });
        }

        Ok(())
    }
}

impl CommandValidator for ArchiveProjectCommand {
    fn validate(&self) -> Result<(), CommandError> {
        if self.project_id.is_empty() {
            return Err(CommandError::ValidationError {
                command_type: self.command_type().to_string(),
                reason: "Project ID cannot be empty".to_string(),
            });
        }

        if let Some(reason) = &self.reason {
            if reason.len() > 1000 {
                return Err(CommandError::ValidationError {
                    command_type: self.command_type().to_string(),
                    reason: "Archive reason must be at most 1000 characters".to_string(),
                });
            }
        }

        Ok(())
    }
}
