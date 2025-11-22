// AutoHelper Rust SDK Example: Error Handling
// This example demonstrates how to handle errors using the Rust SDK

use autohelper::workspace::{ProjectBuilder, EntityBuilder, GenerationClient, WorkspaceClient};
use autohelper::error::{AutoHelperError, ErrorCode};
use anyhow::Result;
use std::time::Duration;
use tokio::time::sleep;

#[tokio::main]
async fn main() -> Result<()> {
    // Example 1: Handle validation errors
    println!("Example 1: Handle validation errors");
    handle_validation_errors().await?;
    println!();

    // Example 2: Handle not found errors
    println!("Example 2: Handle not found errors");
    handle_not_found_errors().await?;
    println!();

    // Example 3: Handle conflict errors
    println!("Example 3: Handle conflict errors");
    handle_conflict_errors().await?;
    println!();

    // Example 4: Implement retry logic
    println!("Example 4: Implement retry logic");
    implement_retry_logic().await?;
    println!();

    // Example 5: Handle multiple errors
    println!("Example 5: Handle multiple errors");
    handle_multiple_errors().await?;
    println!();

    Ok(())
}

/// Handle validation errors
async fn handle_validation_errors() -> Result<()> {
    match ProjectBuilder::new("My API")  // Invalid name (contains space)
        .technology("rust-axum")
        .build()
        .await
    {
        Ok(project) => {
            println!("✓ Project created: {}", project.name);
        }
        Err(e) => {
            match e.downcast_ref::<AutoHelperError>() {
                Some(AutoHelperError::ValidationError { code, message, suggestion }) => {
                    eprintln!("✗ Validation error: {}", message);
                    eprintln!("  Code: {}", code);
                    eprintln!("  Suggestion: {}", suggestion);
                }
                _ => {
                    eprintln!("✗ Unexpected error: {}", e);
                }
            }
        }
    }

    Ok(())
}

/// Handle not found errors
async fn handle_not_found_errors() -> Result<()> {
    let client = WorkspaceClient::new()?;

    match client.get_project("non-existent").await {
        Ok(project) => {
            println!("✓ Project found: {}", project.name);
        }
        Err(e) => {
            match e.downcast_ref::<AutoHelperError>() {
                Some(AutoHelperError::NotFoundError { code, message, suggestion }) => {
                    eprintln!("✗ Not found error: {}", message);
                    eprintln!("  Code: {}", code);
                    eprintln!("  Suggestion: {}", suggestion);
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
async fn handle_conflict_errors() -> Result<()> {
    // First, create a project
    let _project = ProjectBuilder::new("my-api")
        .technology("rust-axum")
        .build()
        .await?;

    // Try to create the same project again
    match ProjectBuilder::new("my-api")
        .technology("rust-axum")
        .build()
        .await
    {
        Ok(project) => {
            println!("✓ Project created: {}", project.name);
        }
        Err(e) => {
            match e.downcast_ref::<AutoHelperError>() {
                Some(AutoHelperError::ConflictError { code, message, suggestion }) => {
                    eprintln!("✗ Conflict error: {}", message);
                    eprintln!("  Code: {}", code);
                    eprintln!("  Suggestion: {}", suggestion);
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
        match ProjectBuilder::new("my-api")
            .technology("rust-axum")
            .build()
            .await
        {
            Ok(project) => {
                println!("✓ Project created: {}", project.name);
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
async fn handle_multiple_errors() -> Result<()> {
    let projects = vec!["my-api", "web-app", "backend"];
    let mut errors = Vec::new();

    for project_name in projects {
        match ProjectBuilder::new(project_name)
            .technology("rust-axum")
            .build()
            .await
        {
            Ok(project) => {
                println!("✓ Project created: {}", project.name);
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

/// Error handling with custom logic
async fn error_handling_with_custom_logic() -> Result<()> {
    let client = GenerationClient::new()?;

    match client.generate_code("my-api", false, false).await {
        Ok(result) => {
            println!("✓ Code generated");
            println!("  Files generated: {}", result.files_generated);

            // Check if there are validation errors
            if !result.validation_errors.is_empty() {
                println!("⚠ Validation errors found:");
                for error in &result.validation_errors {
                    println!("  - {}", error);
                }

                // Decide whether to proceed or fail
                if result.validation_errors.len() > 5 {
                    return Err(anyhow::anyhow!("Too many validation errors"));
                }
            }
        }
        Err(e) => {
            eprintln!("✗ Code generation failed: {}", e);

            // Handle specific error types
            if let Some(AutoHelperError::ValidationError { suggestion, .. }) =
                e.downcast_ref::<AutoHelperError>()
            {
                eprintln!("  Suggestion: {}", suggestion);
            }

            return Err(e);
        }
    }

    Ok(())
}

/// Graceful degradation
async fn graceful_degradation() -> Result<()> {
    let client = WorkspaceClient::new()?;

    // Try to get project details
    let project = match client.get_project("my-api").await {
        Ok(project) => project,
        Err(_) => {
            // If project not found, use default values
            println!("⚠ Project not found, using defaults");
            return Ok(());
        }
    };

    println!("✓ Project: {}", project.name);

    // Try to list entities
    let entities = match client.list_entities(&project.name, false).await {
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

    #[tokio::test]
    async fn test_validation_error_handling() -> Result<()> {
        // This test should handle validation errors gracefully
        let result = ProjectBuilder::new("Invalid Name")
            .technology("rust-axum")
            .build()
            .await;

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

            match ProjectBuilder::new("test-api")
                .technology("rust-axum")
                .build()
                .await
            {
                Ok(_) => break,
                Err(_) if attempts < max_attempts => continue,
                Err(e) => return Err(e),
            }
        }

        assert!(attempts <= max_attempts);
        Ok(())
    }

    #[tokio::test]
    async fn test_error_downcast() -> Result<()> {
        // This test demonstrates error downcasting
        let result = ProjectBuilder::new("Invalid Name")
            .technology("rust-axum")
            .build()
            .await;

        match result {
            Err(e) => {
                if let Some(_error) = e.downcast_ref::<AutoHelperError>() {
                    // Successfully downcast to AutoHelperError
                    Ok(())
                } else {
                    Err(anyhow::anyhow!("Failed to downcast error"))
                }
            }
            Ok(_) => Err(anyhow::anyhow!("Expected error but got success")),
        }
    }
}
