use anyhow::Result;
use dialoguer::{Input, Select};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::utils::*;

pub fn run(
    name: Option<String>,
    technology: Option<String>,
    location: Option<String>,
    should_skip_deps: bool,
    should_skip_tests: bool,
) -> Result<()> {
    header("Project Scaffolding Tool");

    let workspace_root = get_workspace_root()?;
    let boilerplates_dir = workspace_root.join("boilerplates");

    if !boilerplates_dir.exists() {
        error(&format!(
            "Boilerplates directory not found: {}",
            boilerplates_dir.display()
        ));
        return Ok(());
    }

    // Discover available boilerplates
    let boilerplates: Vec<_> = fs::read_dir(&boilerplates_dir)?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .filter(|e| e.file_name() != ".gitkeep")
        .collect();

    if boilerplates.is_empty() {
        error("No boilerplates found");
        return Ok(());
    }

    // Select technology
    let tech = match technology {
        Some(t) => t,
        None => {
            let items: Vec<String> = boilerplates
                .iter()
                .map(|b| b.file_name().to_string_lossy().to_string())
                .collect();

            let selection = Select::new()
                .with_prompt("Select technology")
                .items(&items)
                .interact()?;

            items[selection].clone()
        },
    };

    let boilerplate_path = boilerplates_dir.join(&tech);
    if !boilerplate_path.exists() {
        error(&format!("Boilerplate not found: {}", tech));
        return Ok(());
    }

    success(&format!("Selected technology: {}", tech));

    // Get project name
    let project_name = match name {
        Some(n) => n,
        None => Input::<String>::new()
            .with_prompt("Enter project name (kebab-case recommended)")
            .interact_text()?,
    };

    success(&format!("Project name: {}", project_name));

    // Get location
    let loc = match location {
        Some(l) => l,
        None => {
            let choices = vec![
                format!("projects/{}/", project_name),
                "projects/<product-name>/<project-name>/".to_string(),
            ];

            let selection = Select::new()
                .with_prompt("Select location")
                .items(&choices)
                .interact()?;

            if selection == 0 {
                format!("projects/{}", project_name)
            } else {
                let product_name = Input::<String>::new()
                    .with_prompt("Enter product name")
                    .interact_text()?;
                format!("projects/{}/{}", product_name, project_name)
            }
        },
    };

    let target_path = workspace_root.join(&loc);

    // Check if target exists
    if target_path.exists() {
        warning(&format!("Target directory already exists: {}", loc));
        let overwrite = dialoguer::Confirm::new()
            .with_prompt("Overwrite?")
            .interact()?;

        if !overwrite {
            info("Aborted.");
            return Ok(());
        }

        fs::remove_dir_all(&target_path)?;
    }

    info(&format!("\nCreating project at: {}", loc));

    // Create target directory
    fs::create_dir_all(&target_path)?;
    success("✓ Created directory");

    // Copy boilerplate
    info("Copying boilerplate files...");
    copy_dir_recursive(&boilerplate_path, &target_path)?;
    success("✓ Copied boilerplate files");

    // Replace placeholders
    info("Replacing placeholders...");
    let mut placeholders = HashMap::new();
    placeholders.insert("{{PROJECT_NAME}}".to_string(), project_name.clone());
    placeholders.insert("{{project-name}}".to_string(), project_name.clone());
    placeholders.insert("{{ProjectName}}".to_string(), project_name.replace('-', ""));
    placeholders.insert(
        "{{project_name}}".to_string(),
        project_name.replace('-', "_"),
    );

    let count = replace_placeholders_in_dir(&target_path, &placeholders)?;
    success(&format!("✓ Replaced placeholders in {} files", count));

    // Create .kiro/specs/<project-name>/ directory
    let specs_dir = workspace_root.join(".kiro/specs").join(&project_name);
    fs::create_dir_all(specs_dir.join("context"))?;

    fs::write(
        specs_dir.join("requirements.md"),
        format!("# {} - Requirements\n\nThis file will contain the requirements for features in this project.\n", project_name),
    )?;

    fs::write(
        specs_dir.join("design.md"),
        format!("# {} - Design\n\nThis file will contain the design documentation for features in this project.\n", project_name),
    )?;

    fs::write(
        specs_dir.join("tasks.md"),
        format!("# {} - Tasks\n\nThis file will contain the implementation tasks for features in this project.\n", project_name),
    )?;

    fs::write(
        specs_dir.join("context/overview.md"),
        format!("# {} - Overview\n\nAdd project-specific context and guidelines here for AI assistance.\n", project_name),
    )?;

    success(&format!(
        "✓ Created .kiro/specs/{}/ directory",
        project_name
    ));

    // Initialize git repository
    info("Initializing git repository...");
    if execute_command_silent("git", &["init"], &target_path).is_ok() {
        success("✓ Initialized git repository");
    } else {
        warning("Git initialization failed or git not available");
    }

    // Install dependencies
    if !should_skip_deps {
        info("\nInstalling dependencies...");
        install_dependencies(&target_path)?;
    }

    // Run initial tests
    if !should_skip_tests {
        let run_tests = dialoguer::Confirm::new()
            .with_prompt("Run initial tests?")
            .interact()?;

        if run_tests {
            info("\nRunning tests...");
            run_initial_tests(&target_path)?;
        }
    }

    // Generate README if it doesn't exist
    let readme_path = target_path.join("README.md");
    if !readme_path.exists() {
        info("Generating README...");
        fs::write(
            readme_path,
            format!(
                "# {}\n\nProject created from {} boilerplate.\n\n## Setup\n\nDependencies have been installed. See the boilerplate documentation for specific setup instructions.\n\n## Development\n\nRefer to the boilerplate README for development commands and guidelines.\n\n## Architecture\n\nThis project follows hexagonal architecture principles. See `/best-practices/architecture/` for details.\n",
                project_name, tech
            ),
        )?;
        success("✓ Generated README.md");
    }

    // Summary
    header("Project scaffolding complete!");
    info(&format!("Project: {}", project_name));
    info(&format!("Technology: {}", tech));
    info(&format!("Location: {}", loc));
    info("\nNext steps:");
    info(&format!("  1. cd {}", loc));
    info("  2. Review the README.md");
    info("  3. Start developing!");
    info(&format!(
        "\nSpecs directory: .kiro/specs/{}/\n",
        project_name
    ));

    Ok(())
}

fn install_dependencies(path: &Path) -> Result<()> {
    let project_type = detect_project_type(path);

    match project_type {
        ProjectType::Node => {
            if path.join("package.json").exists() {
                info("Detected Node.js project, installing npm dependencies...");
                if execute_command_silent("npm", &["install"], path).unwrap_or(false) {
                    success("✓ Installed npm dependencies");
                } else {
                    warning("npm install failed");
                }
            }
        },
        ProjectType::Python => {
            if path.join("requirements.txt").exists() {
                info("Detected Python project, installing pip dependencies...");
                if execute_command_silent("pip", &["install", "-r", "requirements.txt"], path)
                    .unwrap_or(false)
                {
                    success("✓ Installed pip dependencies");
                } else {
                    warning("pip install failed");
                }
            }
        },
        ProjectType::Rust => {
            info("Detected Rust project, building with cargo...");
            if execute_command_silent("cargo", &["build"], path).unwrap_or(false) {
                success("✓ Built Rust project");
            } else {
                warning("cargo build failed");
            }
        },
        ProjectType::Go => {
            info("Detected Go project, downloading dependencies...");
            if execute_command_silent("go", &["mod", "download"], path).unwrap_or(false) {
                success("✓ Downloaded Go dependencies");
            } else {
                warning("go mod download failed");
            }
        },
        _ => {
            info("No dependency manager detected, skipping installation");
        },
    }

    Ok(())
}

fn run_initial_tests(path: &Path) -> Result<()> {
    let project_type = detect_project_type(path);

    let success_status = match project_type {
        ProjectType::Node => execute_command_silent("npm", &["test"], path).unwrap_or(false),
        ProjectType::Rust => execute_command_silent("cargo", &["test"], path).unwrap_or(false),
        ProjectType::Go => execute_command_silent("go", &["test", "./..."], path).unwrap_or(false),
        ProjectType::Python => execute_command_silent("pytest", &[], path).unwrap_or(false),
        _ => false,
    };

    if success_status {
        success("✓ Tests passed");
    } else {
        warning("Tests failed or no tests found");
    }

    Ok(())
}
