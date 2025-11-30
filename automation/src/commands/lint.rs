use anyhow::Result;
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::fs;

use crate::utils::*;

#[derive(Debug, Serialize, Deserialize)]
struct LintResult {
    project: String,
    project_type: String,
    command: String,
    passed: bool,
    fixed: bool,
    skipped: bool,
    output: String,
}

pub fn run(
    filter: Option<String>,
    should_fix: bool,
    is_verbose: bool,
    should_stop_on_failure: bool,
) -> Result<()> {
    header("Linting Tool");

    if should_fix {
        warning("Auto-fix mode enabled\n");
    }

    let workspace_root = get_workspace_root()?;
    let projects_dir = workspace_root.join("projects");

    if !projects_dir.exists() {
        error(&format!(
            "Projects directory not found: {}",
            projects_dir.display()
        ));
        return Ok(());
    }

    info("Discovering projects...");
    let mut projects = discover_projects(&projects_dir)?;
    projects = filter_projects(projects, filter);

    if projects.is_empty() {
        warning("No projects found");
        return Ok(());
    }

    success(&format!("Found {} project(s)\n", projects.len()));

    let mut results = Vec::new();
    let mut passed = 0;
    let mut failed = 0;
    let mut skipped = 0;
    let mut fixed_count = 0;

    for project in &projects {
        header(&format!("Linting: {}", project.name));
        info(&format!("Type: {}", project.project_type.as_str()));
        info(&format!("Path: {}\n", project.path.display()));

        let (lint_cmd, lint_args) = get_lint_command(&project.project_type, should_fix);

        if lint_cmd.is_empty() {
            warning("No linter found");
            skipped += 1;
            results.push(LintResult {
                project: project.name.to_string(),
                project_type: project.project_type.as_str().to_string(),
                command: String::new(),
                passed: false,
                fixed: false,
                skipped: true,
                output: String::new(),
            });
            continue;
        }

        let (lint_passed, was_fixed) = if is_verbose {
            let success =
                execute_command_streaming(lint_cmd, &lint_args, &project.path).unwrap_or(false);
            (success, should_fix && success)
        } else {
            let output = execute_command(lint_cmd, &lint_args, &project.path)?;
            let success = output.status.success();
            let output_str = String::from_utf8_lossy(&output.stdout).to_string()
                + String::from_utf8_lossy(&output.stderr).as_ref();

            if !success && !should_fix {
                info("\nLinter output:");
                println!("{}", output_str);
            }

            results.push(LintResult {
                project: project.name.to_string(),
                project_type: project.project_type.as_str().to_string(),
                command: format!("{} {}", lint_cmd, lint_args.join(" ")),
                passed: success,
                fixed: should_fix && success,
                skipped: false,
                output: output_str,
            });

            (success, should_fix && success)
        };

        if was_fixed {
            fixed_count += 1;
            success("✓ Fixed\n");
        } else if lint_passed {
            passed += 1;
            success("✓ Passed\n");
        } else {
            failed += 1;
            error("✗ Failed\n");

            if should_stop_on_failure {
                error("Stopping due to linting failure");
                break;
            }
        }
    }

    // Summary
    header("Linting Summary");
    info(&format!("Total projects: {}", projects.len()));
    success(&format!("Passed: {}", passed));
    if should_fix {
        success(&format!("Fixed: {}", fixed_count));
    }
    error(&format!("Failed: {}", failed));
    warning(&format!("Skipped: {}\n", skipped));

    if failed > 0 {
        info("Failed projects:");
        results
            .iter()
            .filter(|result| !result.passed && !result.skipped && !result.fixed)
            .for_each(|result| {
                error(&format!("  - {} ({})", result.project, result.project_type));
            });
        println!();
    }

    // Save report
    let timestamp = Local::now().format("%Y%m%d-%H%M%S");
    let report_path = workspace_root.join(format!("lint-results-{}.json", timestamp));
    let report_json = serde_json::to_string_pretty(&results)?;
    fs::write(&report_path, report_json)?;
    info(&format!(
        "Detailed report saved to: {}\n",
        report_path.display()
    ));

    if failed > 0 {
        error(&format!("Linting failed in {} project(s)", failed));
        std::process::exit(1);
    } else {
        success("All linting checks passed!");
    }

    Ok(())
}

fn get_lint_command(
    project_type: &ProjectType,
    should_fix: bool,
) -> (&'static str, Vec<&'static str>) {
    match project_type {
        ProjectType::Node => {
            if should_fix {
                ("npx", vec!["eslint", ".", "--fix"])
            } else {
                ("npx", vec!["eslint", "."])
            }
        },
        ProjectType::Rust => {
            if should_fix {
                ("cargo", vec!["clippy", "--fix", "--allow-dirty"])
            } else {
                ("cargo", vec!["clippy", "--", "-D", "warnings"])
            }
        },
        ProjectType::Go => {
            if command_exists("golangci-lint") {
                if should_fix {
                    ("golangci-lint", vec!["run", "--fix"])
                } else {
                    ("golangci-lint", vec!["run"])
                }
            } else {
                ("go", vec!["vet", "./..."])
            }
        },
        ProjectType::Python => {
            if command_exists("pylint") {
                ("pylint", vec!["**/*.py"])
            } else if command_exists("flake8") {
                ("flake8", vec!["."])
            } else {
                ("", vec![])
            }
        },
        ProjectType::GradleKotlin => {
            #[cfg(target_os = "windows")]
            {
                if should_fix {
                    ("gradlew.bat", vec!["ktlintFormat"])
                } else {
                    ("gradlew.bat", vec!["ktlintCheck"])
                }
            }

            #[cfg(not(target_os = "windows"))]
            {
                if should_fix {
                    return ("./gradlew", vec!["ktlintFormat"]);
                } else {
                    return ("./gradlew", vec!["ktlintCheck"]);
                }
            }
        },
        ProjectType::Gradle | ProjectType::Maven => {
            #[cfg(target_os = "windows")]
            return ("gradlew.bat", vec!["checkstyleMain"]);

            #[cfg(not(target_os = "windows"))]
            return ("./gradlew", vec!["checkstyleMain"]);
        },
        ProjectType::Php => {
            if command_exists("php-cs-fixer") {
                if should_fix {
                    ("php-cs-fixer", vec!["fix"])
                } else {
                    ("php-cs-fixer", vec!["fix", "--dry-run"])
                }
            } else if command_exists("phpcs") {
                ("phpcs", vec![])
            } else {
                ("", vec![])
            }
        },
        ProjectType::Flutter => ("dart", vec!["analyze"]),
        ProjectType::Unknown => ("", vec![]),
    }
}
