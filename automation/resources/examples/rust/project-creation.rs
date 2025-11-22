// AutoHelper Rust SDK Example: Project Creation
// This example demonstrates how to create projects using the Rust SDK

use autohelper::workspace::{ProjectBuilder, WorkspaceClient};
use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize the workspace client
    let client = WorkspaceClient::new()?;

    // Example 1: Create a basic Rust/Axum project
    println!("Example 1: Create a basic Rust/Axum project");
    let project = ProjectBuilder::new("my-api")
        .technology("rust-axum")
        .build()
        .await?;

    println!("✓ Project created: {}", project.name);
    println!("  Project ID: {}", project.id);
    println!("  Location: {}", project.location);
    println!("  Status: {:?}", project.status);
    println!();

    // Example 2: Create a TypeScript/NestJS project with custom location
    println!("Example 2: Create a TypeScript/NestJS project with custom location");
    let project = ProjectBuilder::new("web-app")
        .technology("typescript-nestjs")
        .location("projects/product-1/")
        .build()
        .await?;

    println!("✓ Project created: {}", project.name);
    println!("  Location: {}", project.location);
    println!();

    // Example 3: Create a project without installing dependencies
    println!("Example 3: Create a project without installing dependencies");
    let project = ProjectBuilder::new("my-project")
        .technology("python-fastapi")
        .skip_deps(true)
        .build()
        .await?;

    println!("✓ Project created: {}", project.name);
    println!("  Dependencies skipped: true");
    println!();

    // Example 4: Create a project and skip initial tests
    println!("Example 4: Create a project and skip initial tests");
    let project = ProjectBuilder::new("my-project")
        .technology("go-gin")
        .skip_tests(true)
        .build()
        .await?;

    println!("✓ Project created: {}", project.name);
    println!("  Tests skipped: true");
    println!();

    // Example 5: Create a project with all options
    println!("Example 5: Create a project with all options");
    let project = ProjectBuilder::new("enterprise-api")
        .technology("kotlin-spring-boot")
        .location("projects/enterprise/")
        .skip_deps(true)
        .skip_tests(true)
        .build()
        .await?;

    println!("✓ Project created: {}", project.name);
    println!("  Location: {}", project.location);
    println!("  Dependencies skipped: true");
    println!("  Tests skipped: true");
    println!();

    // Example 6: List all projects
    println!("Example 6: List all projects");
    let projects = client.list_projects(None).await?;

    println!("Projects in workspace:");
    for project in projects {
        println!("  - {} ({})", project.name, project.technology);
    }
    println!();

    // Example 7: Get project details
    println!("Example 7: Get project details");
    let project = client.get_project("my-api").await?;

    println!("Project: {}", project.name);
    println!("  Technology: {}", project.technology);
    println!("  Location: {}", project.location);
    println!("  Status: {:?}", project.status);
    println!("  Entities: {:?}", project.entities);
    println!();

    Ok(())
}

// Additional helper functions for error handling

/// Create a project with error handling
async fn create_project_with_error_handling(
    name: &str,
    technology: &str,
) -> Result<()> {
    match ProjectBuilder::new(name)
        .technology(technology)
        .build()
        .await
    {
        Ok(project) => {
            println!("✓ Project created: {}", project.name);
            Ok(())
        }
        Err(e) => {
            eprintln!("✗ Failed to create project: {}", e);
            Err(e)
        }
    }
}

/// Create multiple projects
async fn create_multiple_projects() -> Result<()> {
    let projects = vec![
        ("my-api", "rust-axum"),
        ("web-app", "typescript-nestjs"),
        ("backend", "python-fastapi"),
    ];

    for (name, technology) in projects {
        match ProjectBuilder::new(name)
            .technology(technology)
            .build()
            .await
        {
            Ok(project) => {
                println!("✓ Project created: {}", project.name);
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

    #[tokio::test]
    async fn test_create_project() -> Result<()> {
        let project = ProjectBuilder::new("test-api")
            .technology("rust-axum")
            .build()
            .await?;

        assert_eq!(project.name, "test-api");
        assert_eq!(project.technology, "rust-axum");
        Ok(())
    }

    #[tokio::test]
    async fn test_create_project_with_options() -> Result<()> {
        let project = ProjectBuilder::new("test-project")
            .technology("python-fastapi")
            .skip_deps(true)
            .skip_tests(true)
            .build()
            .await?;

        assert_eq!(project.name, "test-project");
        assert_eq!(project.skip_deps, true);
        assert_eq!(project.skip_tests, true);
        Ok(())
    }
}
