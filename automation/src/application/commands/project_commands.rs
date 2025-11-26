//! Project-related command types.

use super::Command;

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
    fn command_type(&self) -> &'static str {
        "ArchiveProject"
    }
}
