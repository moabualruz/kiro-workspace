// Workspace Tools Rust SDK Example: Error Handling
// This example demonstrates how to handle errors using the Rust SDK

use workspace_tools::core::workspace::Workspace;
use workspace_tools::core::error::CoreError;
use anyhow::Result;
use std::time::Duration;
use tokio::time::sleep;

#[tokio::main]
async fn main() -> Result<()> {
    // Example 1: Handle not found errors
    println!("Example 1: Handle not found errors");
    handle_not_found_errors()?;
    println!();

    // Example 2: Handle conflict errors
    println!("Example 2: Handle conflict errors");
    handle_conflict_errors()?;
    println!();

    // Example 3: Implement retry logic
    println!("Example 3: Implement retry logic");
    implement_retry_logic().await?;
    println!();

    // Example 4: Handle multiple errors
    println!("Example 4: Handle multiple errors");
    handle_multiple_errors()?;
    println!();

    // Example 5: Graceful degradation
    println!("Example 5: Graceful degradation");
    graceful_degradation()?;
    println!();

    Ok(())
}

/// Handle not found errors
fn handle_not_found_errors() -> Result<()> {
    let workspace = Workspace::new("my-workspace")?;

    match workspace.get_project("non-existent") {
        Ok(project) => {
            println!("✓ Project found: {}", project.name());
        }
        Err(e) => {
            match e.downcast_ref::<CoreError>() {
                Some(CoreError::ProjectNotFound(name)) => {
                    eprintln!("✗ Project not found: {}", name);
                }
                _ => {
                    eprintln!("✗ Unexpected error: {}", e);
                }
            }
        }
    }

    Ok(())
}

/// Handle conflict errors
fn handle_conflict_errors() -> Result<()> {
    let workspace = Workspace::new("my-workspace")?;

    // First, create a project
    let _project = workspace.create_project("my-api")?;

    // Try to create the same project again
    match workspace.create_project("my-api") {
        Ok(project) => {
            println!("✓ Project created: {}", project.name());
        }
        Err(e) => {
            match e.downcast_ref::<CoreError>() {
                Some(CoreError::ProjectAlreadyExists(name)) => {
                    eprintln!("✗ Project already exists: {}", name);
                }
                _ => {
                    eprintln!("✗ Unexpected error: {}", e);
                }
            }
        }
    }

    Ok(())
}

/// Implement retry logic
async fn implement_retry_logic() -> Result<()> {
    let max_retries = 3;
    let mut retry_count = 0;

    loop {
        match Workspace::new("my-workspace") {
            Ok(workspace) => {
                println!("✓ Workspace initialized");
                break;
            }
            Err(e) => {
                retry_count += 1;

                if retry_count >= max_retries {
                    eprintln!("✗ Failed after {} retries: {}", max_retries, e);
                    return Err(e);
                }

                eprintln!("⚠ Attempt {} failed: {}", retry_count, e);
                eprintln!("  Retrying in 2 seconds...");

                sleep(Duration::from_secs(2)).await;
            }
        }
    }

    Ok(())
}

/// Handle multiple errors
fn handle_multiple_errors() -> Result<()> {
    let workspace = Workspace::new("my-workspace")?;
    let projects = vec!["my-api", "web-app", "backend"];
    let mut errors = Vec::new();

    for project_name in projects {
        match workspace.create_project(project_name) {
            Ok(project) => {
                println!("✓ Project created: {}", project.name());
            }
            Err(e) => {
                eprintln!("✗ Failed to create project {}: {}", project_name, e);
                errors.push((project_name, e));
            }
        }
    }

    if !errors.is_empty() {
        println!("\nSummary of errors:");
        for (project_name, error) in errors {
            println!("  - {}: {}", project_name, error);
        }
    }

    Ok(())
}

/// Graceful degradation
fn graceful_degradation() -> Result<()> {
    let workspace = match Workspace::new("my-workspace") {
        Ok(ws) => ws,
        Err(_) => {
            // If workspace initialization fails, use defaults
            println!("⚠ Workspace not found, using defaults");
            return Ok(());
        }
    };

    // Try to get project details
    let project = match workspace.get_project("my-api") {
        Ok(project) => project,
        Err(_) => {
            // If project not found, continue without it
            println!("⚠ Project not found, using defaults");
            return Ok(());
        }
    };

    println!("✓ Project: {}", project.name());

    // Try to list entities
    let entities = match project.list_entities() {
        Ok(entities) => entities,
        Err(_) => {
            // If listing fails, continue without entities
            println!("⚠ Could not list entities");
            Vec::new()
        }
    };

    println!("  Entities: {}", entities.len());

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_not_found_error_handling() -> Result<()> {
        // This test should handle not found errors gracefully
        let workspace = Workspace::new("test-workspace")?;
        let result = workspace.get_project("non-existent");

        assert!(result.is_err());
        Ok(())
    }

    #[test]
    fn test_conflict_error_handling() -> Result<()> {
        // This test demonstrates conflict error handling
        let workspace = Workspace::new("test-workspace")?;
        workspace.create_project("test-api")?;
        
        let result = workspace.create_project("test-api");
        assert!(result.is_err());
        Ok(())
    }

    #[tokio::test]
    async fn test_retry_logic() -> Result<()> {
        // This test demonstrates retry logic
        let mut attempts = 0;
        let max_attempts = 3;

        loop {
            attempts += 1;

            match Workspace::new("test-workspace") {
                Ok(_) => break,
                Err(_) if attempts < max_attempts => continue,
                Err(e) => return Err(e),
            }
        }

        assert!(attempts <= max_attempts);
        Ok(())
    }

    #[test]
    fn test_error_downcast() -> Result<()> {
        // This test demonstrates error downcasting
        let workspace = Workspace::new("test-workspace")?;
        let result = workspace.get_project("non-existent");

        match result {
            Err(e) => {
                if let Some(_error) = e.downcast_ref::<CoreError>() {
                    // Successfully downcast to CoreError
                    Ok(())
                } else {
                    Err(anyhow::anyhow!("Failed to downcast error"))
                }
            }
            Ok(_) => Err(anyhow::anyhow!("Expected error but got success")),
        }
    }
}
