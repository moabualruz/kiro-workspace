use anyhow::Result;
use std::path::PathBuf;
use crate::standards::WorkspaceStandardsLoader;

/// Standards command handler
pub struct StandardsCommandHandler {
    workspace_root: PathBuf,
}

impl StandardsCommandHandler {
    /// Create a new standards command handler
    pub fn new(workspace_root: Option<PathBuf>) -> Self {
        let root = workspace_root.unwrap_or_else(|| std::env::current_dir().unwrap());
        Self {
            workspace_root: root,
        }
    }

    /// Reload standards from workspace files
    pub fn reload(&self) -> Result<()> {
        let loader = WorkspaceStandardsLoader::new(self.workspace_root.clone());
        loader.reload_standards()?;
        println!("✓ Standards reloaded successfully");
        Ok(())
    }

    /// Validate all standards files
    pub fn validate(&self) -> Result<()> {
        let loader = WorkspaceStandardsLoader::new(self.workspace_root.clone());
        let issues = loader.validate_standards()?;

        if issues.is_empty() {
            println!("✓ All standards files are valid");
        } else {
            println!("⚠ Standards validation issues found:");
            for issue in issues {
                println!("  - {}", issue);
            }
        }

        Ok(())
    }

    /// Show standards of a specific type
    pub fn show(&self, standards_type: &str) -> Result<()> {
        let loader = WorkspaceStandardsLoader::new(self.workspace_root.clone());

        match standards_type {
            "naming" => {
                println!("Naming Conventions Standards:\n");
                let languages = vec!["typescript", "rust", "python", "kotlin", "go", "java"];
                for language in languages {
                    match loader.load_naming_conventions(language) {
                        Ok(conventions) => {
                            println!("{}:", language);
                            println!("  Entity pattern: {}", conventions.entity_file_pattern);
                            println!("  Service pattern: {}", conventions.service_file_pattern);
                            println!("  Controller pattern: {}", conventions.controller_file_pattern);
                            println!("  Variable case: {}", conventions.variable_case);
                            println!("  Function case: {}", conventions.function_case);
                            println!("  Class case: {}", conventions.class_case);
                            println!();
                        }
                        Err(e) => {
                            println!("{}: Error loading - {}", language, e);
                        }
                    }
                }
            }
            "folders" => {
                println!("Folder Structure Standards:\n");
                let languages = vec!["typescript", "rust", "python", "kotlin", "go", "java"];
                for language in languages {
                    match loader.load_folder_structures(language, None) {
                        Ok(structures) => {
                            println!("{}:", language);
                            println!("  Entities: {}", structures.entity_folder);
                            println!("  Services: {}", structures.service_folder);
                            println!("  Controllers: {}", structures.controller_folder);
                            println!("  Repositories: {}", structures.repository_folder);
                            println!("  Tests: {}", structures.test_folder);
                            println!("  Migrations: {}", structures.migration_folder);
                            println!();
                        }
                        Err(e) => {
                            println!("{}: Error loading - {}", language, e);
                        }
                    }
                }
            }
            "coding" => {
                println!("Coding Standards:\n");
                let languages = vec!["typescript", "rust", "python", "kotlin", "go", "java"];
                for language in languages {
                    match loader.load_coding_standards(language) {
                        Ok(standards) => {
                            println!("{}:", language);
                            if !standards.quality_rules.is_empty() {
                                println!("  Quality Rules:");
                                for rule in &standards.quality_rules {
                                    println!("    - {}", rule);
                                }
                            }
                            if !standards.security_rules.is_empty() {
                                println!("  Security Rules:");
                                for rule in &standards.security_rules {
                                    println!("    - {}", rule);
                                }
                            }
                            println!();
                        }
                        Err(e) => {
                            println!("{}: Error loading - {}", language, e);
                        }
                    }
                }
            }
            _ => {
                println!("Unknown standards type: {}", standards_type);
                println!("Valid types: naming, folders, coding");
            }
        }

        Ok(())
    }

    /// Test standards against a project
    pub fn test_project(&self, project_name: &str) -> Result<()> {
        let loader = WorkspaceStandardsLoader::new(self.workspace_root.clone());

        println!("Testing standards for project: {}\n", project_name);

        // Try to load standards for common languages
        let languages = vec!["typescript", "rust", "python", "kotlin", "go", "java"];
        let mut success_count = 0;
        let mut error_count = 0;

        for language in languages {
            print!("Testing {} standards... ", language);

            match loader.load_naming_conventions(language) {
                Ok(_) => {
                    match loader.load_folder_structures(language, None) {
                        Ok(_) => {
                            match loader.load_coding_standards(language) {
                                Ok(_) => {
                                    println!("✓");
                                    success_count += 1;
                                }
                                Err(e) => {
                                    println!("✗ (coding standards: {})", e);
                                    error_count += 1;
                                }
                            }
                        }
                        Err(e) => {
                            println!("✗ (folder structures: {})", e);
                            error_count += 1;
                        }
                    }
                }
                Err(e) => {
                    println!("✗ (naming conventions: {})", e);
                    error_count += 1;
                }
            }
        }

        println!("\nResults: {} passed, {} failed", success_count, error_count);

        if error_count == 0 {
            println!("✓ All standards tests passed");
            Ok(())
        } else {
            Err(anyhow::anyhow!("Some standards tests failed"))
        }
    }
}

pub fn run(
    subcommand: &str,
    standards_type: Option<&str>,
    project: Option<&str>,
    workspace_root: Option<String>,
) -> Result<()> {
    let root = workspace_root.map(PathBuf::from);
    let handler = StandardsCommandHandler::new(root);

    match subcommand {
        "reload" => handler.reload(),
        "validate" => handler.validate(),
        "show" => {
            let type_str = standards_type.unwrap_or("naming");
            handler.show(type_str)
        }
        "test" => {
            let proj = project.unwrap_or(".");
            handler.test_project(proj)
        }
        _ => {
            println!("Unknown standards subcommand: {}", subcommand);
            println!("Valid subcommands: reload, validate, show, test");
            Ok(())
        }
    }
}
