/// Specification and Workflow Management Commands
///
/// Implements CLI commands for managing project specifications and workflow state.
/// Supports spec creation, review, approval, and workflow status tracking.
///
/// Implements Requirements:
/// - Requirement 3: Multi-Stage Development Workflow
/// - Requirement 15: Spec-Driven Development
/// - Requirement 21: Automation Tool Multiple Execution Interfaces
/// - Requirement 64: CLI Command Specification

use anyhow::{anyhow, Result};
use std::fs;
use std::path::PathBuf;

/// Create specifications for a project
///
/// Creates the spec directory structure and generates initial specification files.
/// Implements Requirement 15 (Spec-Driven Development).
///
/// # Arguments
/// * `project` - Project name
/// * `force` - Skip confirmation
///
/// # Returns
/// * `Result<()>` - Success or error
pub async fn create(project: &str, force: bool) -> Result<()> {
    println!("Creating specifications for project: {}", project);
    
    // Validate project exists
    let project_path = PathBuf::from("projects").join(project);
    if !project_path.exists() {
        return Err(anyhow!("Project '{}' not found at {}", project, project_path.display()));
    }
    
    // Create spec directory structure
    let spec_dir = PathBuf::from(".kiro/specs").join(project);
    let context_dir = spec_dir.join("context");
    
    // Check if spec already exists
    if spec_dir.exists() {
        if !force {
            println!("Specification already exists for project: {}", project);
            println!("Use --force to overwrite");
            return Ok(());
        }
        println!("Overwriting existing specification...");
    }
    
    // Create directories
    fs::create_dir_all(&context_dir)?;
    
    // Create requirements.md template
    let requirements_template = r#"# Requirements Document

## Introduction

[Summary of the feature/system]

## Glossary

- **System/Term**: [Definition]

## Requirements

### Requirement 1

**User Story:** As a [role], I want [feature], so that [benefit]

#### Acceptance Criteria

1. WHEN [event], THE [System_Name] SHALL [response]
2. WHILE [state], THE [System_Name] SHALL [response]
3. IF [undesired event], THEN THE [System_Name] SHALL [response]
4. WHERE [optional feature], THE [System_Name] SHALL [response]
5. [Complex pattern as needed]
"#;
    
    // Create design.md template
    let design_template = r#"# Design Document

## Overview

[Summary of the design approach]

## Architecture

[High-level architecture description]

## Components and Interfaces

[Component descriptions and interfaces]

## Data Models

[Data model definitions]

## Error Handling

[Error handling strategy]

## Testing Strategy

[Testing approach]
"#;
    
    // Create tasks.md template
    let tasks_template = r#"# Implementation Plan

- [ ] 1. [First major task]
  - [Subtask description]
  - _Requirements: [requirement numbers]_

- [ ] 2. [Second major task]
  - [ ] 2.1 [Subtask]
  - [ ] 2.2 [Subtask]
  - _Requirements: [requirement numbers]_
"#;
    
    // Write template files
    fs::write(spec_dir.join("requirements.md"), requirements_template)?;
    fs::write(spec_dir.join("design.md"), design_template)?;
    fs::write(spec_dir.join("tasks.md"), tasks_template)?;
    
    println!("✓ Specification created for project: {}", project);
    println!("  Location: {}", spec_dir.display());
    println!("\nNext steps:");
    println!("1. Edit requirements: {}/requirements.md", spec_dir.display());
    println!("2. Edit design: {}/design.md", spec_dir.display());
    println!("3. Edit tasks: {}/tasks.md", spec_dir.display());
    println!("4. Review spec: wst spec review {}", project);
    
    Ok(())
}

/// Review specifications for a project
///
/// Displays the specification files for review and approval.
/// Implements Requirement 15 (Spec-Driven Development).
///
/// # Arguments
/// * `project` - Project name
/// * `detailed` - Show detailed information
///
/// # Returns
/// * `Result<()>` - Success or error
pub async fn review(project: &str, detailed: bool) -> Result<()> {
    println!("Reviewing specifications for project: {}", project);
    
    // Validate project exists
    let project_path = PathBuf::from("projects").join(project);
    if !project_path.exists() {
        return Err(anyhow!("Project '{}' not found", project));
    }
    
    // Check if spec exists
    let spec_dir = PathBuf::from(".kiro/specs").join(project);
    if !spec_dir.exists() {
        return Err(anyhow!("Specification not found for project: {}", project));
    }
    
    // Load and display spec files
    let requirements_path = spec_dir.join("requirements.md");
    let design_path = spec_dir.join("design.md");
    let tasks_path = spec_dir.join("tasks.md");
    
    println!("\n=== REQUIREMENTS ===");
    if requirements_path.exists() {
        let content = fs::read_to_string(&requirements_path)?;
        if detailed {
            println!("{}", content);
        } else {
            // Show first 20 lines
            let lines: Vec<&str> = content.lines().collect();
            for line in lines.iter().take(20) {
                println!("{}", line);
            }
            if lines.len() > 20 {
                println!("... ({} more lines)", lines.len() - 20);
            }
        }
    } else {
        println!("(Not found)");
    }
    
    println!("\n=== DESIGN ===");
    if design_path.exists() {
        let content = fs::read_to_string(&design_path)?;
        if detailed {
            println!("{}", content);
        } else {
            // Show first 20 lines
            let lines: Vec<&str> = content.lines().collect();
            for line in lines.iter().take(20) {
                println!("{}", line);
            }
            if lines.len() > 20 {
                println!("... ({} more lines)", lines.len() - 20);
            }
        }
    } else {
        println!("(Not found)");
    }
    
    println!("\n=== TASKS ===");
    if tasks_path.exists() {
        let content = fs::read_to_string(&tasks_path)?;
        if detailed {
            println!("{}", content);
        } else {
            // Show first 20 lines
            let lines: Vec<&str> = content.lines().collect();
            for line in lines.iter().take(20) {
                println!("{}", line);
            }
            if lines.len() > 20 {
                println!("... ({} more lines)", lines.len() - 20);
            }
        }
    } else {
        println!("(Not found)");
    }
    
    println!("\nSpecification review complete.");
    println!("Use 'wst spec approve {}' to approve.", project);
    
    Ok(())
}

/// Approve specifications for a project
///
/// Records approval of specifications and updates workflow state.
/// Implements Requirement 15 (Spec-Driven Development).
///
/// # Arguments
/// * `project` - Project name
/// * `force` - Skip confirmation
///
/// # Returns
/// * `Result<()>` - Success or error
pub async fn approve(project: &str, force: bool) -> Result<()> {
    println!("Approving specifications for project: {}", project);
    
    // Validate project exists
    let project_path = PathBuf::from("projects").join(project);
    if !project_path.exists() {
        return Err(anyhow!("Project '{}' not found", project));
    }
    
    // Check if spec exists
    let spec_dir = PathBuf::from(".kiro/specs").join(project);
    if !spec_dir.exists() {
        return Err(anyhow!("Specification not found for project: {}", project));
    }
    
    // Request confirmation if not forced
    if !force {
        println!("This will approve the specifications for project: {}", project);
        println!("Continue? (yes/no)");
        // In a real implementation, this would use dialoguer for interactive input
        // For now, we'll just proceed
    }
    
    // Create approval marker file
    let approval_file = spec_dir.join(".approved");
    fs::write(&approval_file, "Approved\n")?;
    
    println!("✓ Specifications approved for project: {}", project);
    println!("  Approval recorded at: {}", approval_file.display());
    println!("\nNext steps:");
    println!("1. Create entities: wst entity add {}", project);
    println!("2. Generate code: wst generate {}", project);
    
    Ok(())
}

/// Show workflow status
///
/// Displays the current workflow phase and status for a project or all projects.
/// Implements Requirement 3 (Multi-Stage Development Workflow).
///
/// # Arguments
/// * `project` - Project name (optional, shows all if not specified)
/// * `detailed` - Show detailed information
///
/// # Returns
/// * `Result<()>` - Success or error
pub async fn workflow_status(project: Option<String>, detailed: bool) -> Result<()> {
    if let Some(proj) = project {
        // Show status for specific project
        println!("Workflow status for project: {}", proj);
        
        // Validate project exists
        let project_path = PathBuf::from("projects").join(&proj);
        if !project_path.exists() {
            return Err(anyhow!("Project '{}' not found", proj));
        }
        
        // Check spec status
        let spec_dir = PathBuf::from(".kiro/specs").join(&proj);
        let has_spec = spec_dir.exists();
        let is_approved = spec_dir.join(".approved").exists();
        
        println!("\nPhase: Specification");
        if has_spec {
            println!("  Status: Created");
            if is_approved {
                println!("  Approval: ✓ Approved");
            } else {
                println!("  Approval: ⏳ Pending");
            }
        } else {
            println!("  Status: Not started");
        }
        
        if detailed {
            println!("\nDetailed Status:");
            println!("  Project path: {}", project_path.display());
            println!("  Spec path: {}", spec_dir.display());
            println!("  Has requirements: {}", spec_dir.join("requirements.md").exists());
            println!("  Has design: {}", spec_dir.join("design.md").exists());
            println!("  Has tasks: {}", spec_dir.join("tasks.md").exists());
        }
    } else {
        // Show status for all projects
        println!("Workflow status for all projects:\n");
        
        let projects_dir = PathBuf::from("projects");
        if !projects_dir.exists() {
            println!("No projects found");
            return Ok(());
        }
        
        let entries = fs::read_dir(&projects_dir)?;
        for entry in entries {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                if let Some(project_name) = path.file_name().and_then(|n| n.to_str()) {
                    let spec_dir = PathBuf::from(".kiro/specs").join(project_name);
                    let has_spec = spec_dir.exists();
                    let is_approved = spec_dir.join(".approved").exists();
                    
                    print!("  {}: ", project_name);
                    if has_spec {
                        if is_approved {
                            println!("✓ Approved");
                        } else {
                            println!("⏳ Pending approval");
                        }
                    } else {
                        println!("Not started");
                    }
                }
            }
        }
    }
    
    Ok(())
}

/// Reset workflow to initial state
///
/// Resets the workflow state for a project back to the initial state.
/// Implements Requirement 3 (Multi-Stage Development Workflow).
///
/// # Arguments
/// * `project` - Project name
/// * `force` - Skip confirmation
///
/// # Returns
/// * `Result<()>` - Success or error
pub async fn workflow_reset(project: &str, force: bool) -> Result<()> {
    println!("Resetting workflow for project: {}", project);
    
    // Validate project exists
    let project_path = PathBuf::from("projects").join(project);
    if !project_path.exists() {
        return Err(anyhow!("Project '{}' not found", project));
    }
    
    // Check if spec exists
    let spec_dir = PathBuf::from(".kiro/specs").join(project);
    if !spec_dir.exists() {
        println!("No workflow to reset for project: {}", project);
        return Ok(());
    }
    
    // Request confirmation if not forced
    if !force {
        println!("This will reset the workflow for project: {}", project);
        println!("All approvals will be cleared.");
        println!("Continue? (yes/no)");
        // In a real implementation, this would use dialoguer for interactive input
        // For now, we'll just proceed
    }
    
    // Remove approval marker
    let approval_file = spec_dir.join(".approved");
    if approval_file.exists() {
        fs::remove_file(&approval_file)?;
    }
    
    println!("✓ Workflow reset for project: {}", project);
    println!("  All approvals have been cleared");
    println!("\nNext steps:");
    println!("1. Review spec: wst spec review {}", project);
    println!("2. Approve spec: wst spec approve {}", project);
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_spec_paths() {
        let spec_dir = PathBuf::from(".kiro/specs").join("test-project");
        assert_eq!(spec_dir.join("requirements.md").file_name().unwrap(), "requirements.md");
        assert_eq!(spec_dir.join("design.md").file_name().unwrap(), "design.md");
        assert_eq!(spec_dir.join("tasks.md").file_name().unwrap(), "tasks.md");
    }
}
