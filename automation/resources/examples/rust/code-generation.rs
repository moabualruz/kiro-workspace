// AutoHelper Rust SDK Example: Code Generation
// This example demonstrates how to generate code using the Rust SDK

use autohelper::workspace::{GenerationClient, WorkspaceClient};
use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize the clients
    let workspace_client = WorkspaceClient::new()?;
    let generation_client = GenerationClient::new()?;

    // Example 1: Generate code with all phases
    println!("Example 1: Generate code with all phases");
    let result = generation_client
        .generate_code("my-api", false, false)
        .await?;

    println!("✓ Code generated");
    println!("  Status: {:?}", result.status);
    println!("  Files generated: {}", result.files_generated);
    println!("  Files modified: {}", result.files_modified);
    println!("  Message: {}", result.message);
    println!();

    // Example 2: Generate code without validation
    println!("Example 2: Generate code without validation");
    let result = generation_client
        .generate_code("my-api", true, false)
        .await?;

    println!("✓ Code generated (validation skipped)");
    println!("  Status: {:?}", result.status);
    println!("  Files generated: {}", result.files_generated);
    println!();

    // Example 3: Generate code without approval
    println!("Example 3: Generate code without approval");
    let result = generation_client
        .generate_code("my-api", false, true)
        .await?;

    println!("✓ Code generated and applied (approval skipped)");
    println!("  Status: {:?}", result.status);
    println!("  Files generated: {}", result.files_generated);
    println!();

    // Example 4: Validate code
    println!("Example 4: Validate code");
    let validation = generation_client.validate_code("my-api").await?;

    println!("Validation result: {:?}", validation.status);
    println!("  Errors: {}", validation.errors.len());
    println!("  Warnings: {}", validation.warnings.len());

    if !validation.errors.is_empty() {
        println!("  Errors:");
        for error in &validation.errors {
            println!("    - {}: {}", error.file, error.message);
        }
    }

    if !validation.warnings.is_empty() {
        println!("  Warnings:");
        for warning in &validation.warnings {
            println!("    - {}: {}", warning.file, warning.message);
        }
    }
    println!();

    // Example 5: Approve changes
    println!("Example 5: Approve changes");
    let result = generation_client.approve_changes("my-api").await?;

    println!("✓ Changes approved");
    println!("  Status: {:?}", result.status);
    println!("  Message: {}", result.message);
    println!();

    Ok(())
}

// Additional helper functions

/// Generate code with error handling
async fn generate_code_with_error_handling(project: &str) -> Result<()> {
    let client = GenerationClient::new()?;

    match client.generate_code(project, false, false).await {
        Ok(result) => {
            println!("✓ Code generated for {}", project);
            println!("  Files generated: {}", result.files_generated);
            println!("  Files modified: {}", result.files_modified);

            if !result.validation_errors.is_empty() {
                println!("  Validation errors:");
                for error in &result.validation_errors {
                    println!("    - {}", error);
                }
            }

            Ok(())
        }
        Err(e) => {
            eprintln!("✗ Failed to generate code for {}: {}", project, e);
            Err(e)
        }
    }
}

/// Generate code for multiple projects
async fn generate_code_for_multiple_projects(projects: &[&str]) -> Result<()> {
    let client = GenerationClient::new()?;

    for project in projects {
        match client.generate_code(project, false, false).await {
            Ok(result) => {
                println!("✓ Code generated for {}", project);
                println!("  Files generated: {}", result.files_generated);
            }
            Err(e) => {
                eprintln!("✗ Failed to generate code for {}: {}", project, e);
            }
        }
    }

    Ok(())
}

/// Complete generation workflow
async fn complete_generation_workflow(project: &str) -> Result<()> {
    let client = GenerationClient::new()?;

    // Step 1: Generate code
    println!("Step 1: Generating code...");
    let result = client.generate_code(project, false, false).await?;
    println!("✓ Code generated");
    println!("  Files generated: {}", result.files_generated);

    // Step 2: Validate code
    println!("\nStep 2: Validating code...");
    let validation = client.validate_code(project).await?;
    println!("✓ Validation complete");
    println!("  Status: {:?}", validation.status);

    if !validation.errors.is_empty() {
        println!("  Errors found:");
        for error in &validation.errors {
            println!("    - {}: {}", error.file, error.message);
        }
        return Err(anyhow::anyhow!("Validation failed"));
    }

    // Step 3: Approve changes
    println!("\nStep 3: Approving changes...");
    let approval = client.approve_changes(project).await?;
    println!("✓ Changes approved");
    println!("  Status: {:?}", approval.status);

    println!("\n✓ Generation workflow complete!");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_generate_code() -> Result<()> {
        let client = GenerationClient::new()?;
        let result = client.generate_code("test-api", false, false).await?;

        assert!(result.files_generated >= 0);
        Ok(())
    }

    #[tokio::test]
    async fn test_validate_code() -> Result<()> {
        let client = GenerationClient::new()?;
        let validation = client.validate_code("test-api").await?;

        assert!(validation.status == "passed" || validation.status == "failed");
        Ok(())
    }

    #[tokio::test]
    async fn test_approve_changes() -> Result<()> {
        let client = GenerationClient::new()?;
        let result = client.approve_changes("test-api").await?;

        assert!(result.status == "approved" || result.status == "no_pending_changes");
        Ok(())
    }
}
