use anyhow::Result;
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::fs;

use crate::utils::*;

#[derive(Debug, Serialize, Deserialize)]
struct TestResult {
    project: String,
    project_type: String,
    command: String,
    passed: bool,
    skipped: bool,
    output: String,
}

pub fn run(filter: Option<String>, is_verbose: bool, should_stop_on_failure: bool) -> Result<()> {
    header("Test Runner");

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

    for project in &projects {
        header(&format!("Testing: {}", project.name));
        info(&format!("Type: {}", project.project_type.as_str()));
        info(&format!("Path: {}\n", project.path.display()));

        let (test_cmd, test_args) = get_test_command(&project.project_type);

        if test_cmd.is_empty() {
            warning("No test framework found");
            skipped += 1;
            results.push(TestResult {
                project: project.name.to_string(),
                project_type: project.project_type.as_str().to_string(),
                command: String::new(),
                passed: false,
                skipped: true,
                output: String::new(),
            });
            continue;
        }

        let test_passed = if is_verbose {
            execute_command_streaming(test_cmd, &test_args, &project.path).unwrap_or(false)
        } else {
            let output = execute_command(test_cmd, &test_args, &project.path)?;
            let success = output.status.success();
            let output_str = String::from_utf8_lossy(&output.stdout).to_string()
                + String::from_utf8_lossy(&output.stderr).as_ref();

            if !success {
                info("\nTest output:");
                println!("{}", output_str);
            }

            results.push(TestResult {
                project: project.name.to_string(),
                project_type: project.project_type.as_str().to_string(),
                command: format!("{} {}", test_cmd, test_args.join(" ")),
                passed: success,
                skipped: false,
                output: output_str,
            });

            success
        };

        if test_passed {
            passed += 1;
            success("✓ Passed\n");
        } else {
            failed += 1;
            error("✗ Failed\n");

            if should_stop_on_failure {
                error("Stopping due to test failure");
                break;
            }
        }
    }

    // Summary
    header("Test Summary");
    info(&format!("Total projects: {}", projects.len()));
    success(&format!("Passed: {}", passed));
    error(&format!("Failed: {}", failed));
    warning(&format!("Skipped: {}\n", skipped));

    if failed > 0 {
        info("Failed projects:");
        results
            .iter()
            .filter(|result| !result.passed && !result.skipped)
            .for_each(|result| {
                error(&format!("  - {} ({})", result.project, result.project_type));
            });
        println!();
    }

    // Save report
    let timestamp = Local::now().format("%Y%m%d-%H%M%S");
    let report_path = workspace_root.join(format!("test-results-{}.json", timestamp));
    let report_json = serde_json::to_string_pretty(&results)?;
    fs::write(&report_path, report_json)?;
    info(&format!(
        "Detailed report saved to: {}\n",
        report_path.display()
    ));

    if failed > 0 {
        error(&format!("Tests failed in {} project(s)", failed));
        std::process::exit(1);
    } else {
        success("All tests passed!");
    }

    Ok(())
}

fn get_test_command(project_type: &ProjectType) -> (&'static str, Vec<&'static str>) {
    match project_type {
        ProjectType::Node => ("npm", vec!["test"]),
        ProjectType::Rust => ("cargo", vec!["test"]),
        ProjectType::Go => ("go", vec!["test", "./..."]),
        ProjectType::Python => {
            if command_exists("pytest") {
                ("pytest", vec![])
            } else {
                ("python", vec!["-m", "unittest", "discover"])
            }
        },
        ProjectType::GradleKotlin | ProjectType::Gradle => {
            #[cfg(target_os = "windows")]
            return ("gradlew.bat", vec!["test"]);

            #[cfg(not(target_os = "windows"))]
            return ("./gradlew", vec!["test"]);
        },
        ProjectType::Maven => ("mvn", vec!["test"]),
        ProjectType::Php => {
            if command_exists("phpunit") {
                ("phpunit", vec![])
            } else {
                ("", vec![])
            }
        },
        ProjectType::Flutter => ("flutter", vec!["test"]),
        ProjectType::Unknown => ("", vec![]),
    }
}
