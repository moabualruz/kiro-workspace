// Workspace Tools Rust SDK Example: Project Creation
// This example demonstrates how to create projects using the Rust SDK

use workspace_tools::core::project::Project;
use workspace_tools::core::workspace::Workspace;
use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize the workspace
    let workspace = Workspace::new("my-workspace")?;

    // Example 1: Create a basic Rust/Axum project
    println!("Example 1: Create a basic Rust/Axum project");
    let project = workspace.create_project("my-api")?;

    println!("✓ Project created: {}", project.name());
    println!("  Project ID: {}", project.id());
    println!();

    // Example 2: Create a TypeScript/NestJS project
    println!("Example 2: Create a TypeScript/NestJS project");
    let project = workspace.create_project("web-app")?;

    println!("✓ Project created: {}", project.name());
    println!();

    // Example 3: Create a Python/FastAPI project
    println!("Example 3: Create a Python/FastAPI project");
    let project = workspace.create_project("backend")?;

    println!("✓ Project created: {}", project.name());
    println!();

    // Example 4: Create a Go/Gin project
    println!("Example 4: Create a Go/Gin project");
    let project = workspace.create_project("api-service")?;

    println!("✓ Project created: {}", project.name());
    println!();

    // Example 5: Create a Kotlin/Spring Boot project
    println!("Example 5: Create a Kotlin/Spring Boot project");
    let project = workspace.create_project("enterprise-api")?;

    println!("✓ Project created: {}", project.name());
    println!();

    // Example 6: List all projects
    println!("Example 6: List all projects");
    let projects = workspace.list_projects()?;

    println!("Projects in workspace:");
    for project in projects {
        println!("  - {}", project.name());
    }
    println!();

    // Example 7: Get project details
    println!("Example 7: Get project details");
    let project = workspace.get_project("my-api")?;

    println!("Project: {}", project.name());
    println!("  Project ID: {}", project.id());
    println!();

    Ok(())
}

// Additional helper functions for error handling

/// Create a project with error handling
fn create_project_with_error_handling(
    workspace: &Workspace,
    name: &str,
) -> Result<()> {
    match workspace.create_project(name) {
        Ok(project) => {
            println!("✓ Project created: {}", project.name());
            Ok(())
        }
        Err(e) => {
            eprintln!("✗ Failed to create project: {}", e);
            Err(e)
        }
    }
}

/// Create multiple projects
fn create_multiple_projects(workspace: &Workspace) -> Result<()> {
    let projects = vec!["my-api", "web-app", "backend"];

    for name in projects {
        match workspace.create_project(name) {
            Ok(project) => {
                println!("✓ Project created: {}", project.name());
            }
            Err(e) => {
                eprintln!("✗ Failed to create project {}: {}", name, e);
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_project() -> Result<()> {
        let workspace = Workspace::new("test-workspace")?;
        let project = workspace.create_project("test-api")?;

        assert_eq!(project.name(), "test-api");
        Ok(())
    }

    #[test]
    fn test_create_multiple_projects() -> Result<()> {
        let workspace = Workspace::new("test-workspace")?;
        let project1 = workspace.create_project("test-project-1")?;
        let project2 = workspace.create_project("test-project-2")?;

        assert_eq!(project1.name(), "test-project-1");
        assert_eq!(project2.name(), "test-project-2");
        Ok(())
    }

    #[test]
    fn test_list_projects() -> Result<()> {
        let workspace = Workspace::new("test-workspace")?;
        workspace.create_project("test-api")?;
        
        let projects = workspace.list_projects()?;
        assert!(projects.len() > 0);
        Ok(())
    }
}
