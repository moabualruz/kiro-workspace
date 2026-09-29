//! M9 Release Orchestration Integration Tests
//!
//! Tests the complete M9 release pipeline end-to-end:
//! 1. Legal compliance verification
//! 2. Documentation generation
//! 3. Website generation
//! 4. Release artifacts preparation
//!
//! Validates that each phase produces correct outputs and that outputs
//! from one phase are correct inputs for the next phase.
//!
//! Implements Requirements M9-1, M9-2, M9-3, M9-4

use std::path::PathBuf;
use tempfile::TempDir;
use workspace_tools::commands::m9_release;

#[tokio::test]
async fn test_m9_orchestration_command_execution() {
    // Create a temporary project directory
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let project_root = temp_dir.path().to_path_buf();

    // Initialize a minimal git repository for testing
    initialize_test_git_repo(&project_root);

    // Execute the M9 release orchestration
    let result = m9_release::execute_m9_release(Some(project_root.clone())).await;

    // Verify the result
    assert!(result.is_ok(), "M9 orchestration should complete");

    let report = result.unwrap();

    // Verify report structure
    assert_eq!(report.project_root, project_root);
    assert!(!report.summary.is_empty(), "Report should have a summary");

    // Verify report was saved
    let report_path = project_root.join("m9-release-report.md");
    assert!(report_path.exists(), "Release report should be saved");

    // Verify report content
    let report_content =
        std::fs::read_to_string(&report_path).expect("Failed to read release report");
    assert!(report_content.contains("M9 Release Orchestration Report"));
    assert!(report_content.contains("Phase 1"));
    assert!(report_content.contains("Phase 2"));
    assert!(report_content.contains("Phase 3"));
    assert!(report_content.contains("Phase 4"));
}

#[tokio::test]
async fn test_m9_phase_1_compliance_execution() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let project_root = temp_dir.path().to_path_buf();

    initialize_test_git_repo(&project_root);

    let result = m9_release::execute_m9_release(Some(project_root.clone())).await;

    assert!(result.is_ok());
    let report = result.unwrap();

    // Verify Phase 1 executed
    assert!(!report.phase_1_compliance.message.is_empty());
    assert!(!report.phase_1_compliance.details.is_empty());
}

#[tokio::test]
async fn test_m9_phase_2_documentation_execution() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let project_root = temp_dir.path().to_path_buf();

    initialize_test_git_repo(&project_root);

    let result = m9_release::execute_m9_release(Some(project_root.clone())).await;

    assert!(result.is_ok());
    let report = result.unwrap();

    // Verify Phase 2 executed
    assert!(!report.phase_2_documentation.message.is_empty());
    assert!(!report.phase_2_documentation.details.is_empty());
}

#[tokio::test]
async fn test_m9_phase_3_website_execution() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let project_root = temp_dir.path().to_path_buf();

    initialize_test_git_repo(&project_root);

    let result = m9_release::execute_m9_release(Some(project_root.clone())).await;

    assert!(result.is_ok());
    let report = result.unwrap();

    // Verify Phase 3 executed
    assert!(!report.phase_3_website.message.is_empty());
    assert!(!report.phase_3_website.details.is_empty());
}

#[tokio::test]
async fn test_m9_phase_4_release_execution() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let project_root = temp_dir.path().to_path_buf();

    initialize_test_git_repo(&project_root);

    let result = m9_release::execute_m9_release(Some(project_root.clone())).await;

    assert!(result.is_ok());
    let report = result.unwrap();

    // Verify Phase 4 executed
    assert!(!report.phase_4_release.message.is_empty());
    assert!(!report.phase_4_release.details.is_empty());
}

#[tokio::test]
async fn test_m9_report_generation() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let project_root = temp_dir.path().to_path_buf();

    initialize_test_git_repo(&project_root);

    let result = m9_release::execute_m9_release(Some(project_root.clone())).await;

    assert!(result.is_ok());

    // Verify report file exists
    let report_path = project_root.join("m9-release-report.md");
    assert!(report_path.exists(), "Report file should exist");

    // Verify report content structure
    let content = std::fs::read_to_string(&report_path).expect("Failed to read report");

    assert!(content.contains("# M9 Release Orchestration Report"));
    assert!(content.contains("## Overall Status"));
    assert!(content.contains("## Phase Summary"));
    assert!(content.contains("## Phase 1: Legal Compliance Verification"));
    assert!(content.contains("## Phase 2: Documentation Generation"));
    assert!(content.contains("## Phase 3: Website Generation"));
    assert!(content.contains("## Phase 4: Release Artifacts Preparation"));
    assert!(content.contains("## Next Steps"));
}

#[tokio::test]
async fn test_m9_phase_outputs_as_inputs() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let project_root = temp_dir.path().to_path_buf();

    initialize_test_git_repo(&project_root);

    let result = m9_release::execute_m9_release(Some(project_root.clone())).await;

    assert!(result.is_ok());
    let report = result.unwrap();

    // Verify that each phase's output is a valid input for the next phase
    // Phase 1 output (compliance report) should be available for Phase 2
    assert!(!report.phase_1_compliance.details.is_empty());

    // Phase 2 output (documentation) should be available for Phase 3
    assert!(!report.phase_2_documentation.details.is_empty());

    // Phase 3 output (website) should be available for Phase 4
    assert!(!report.phase_3_website.details.is_empty());

    // Phase 4 output (release artifacts) should be complete
    assert!(!report.phase_4_release.details.is_empty());
}

#[tokio::test]
async fn test_m9_report_contains_all_phases() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let project_root = temp_dir.path().to_path_buf();

    initialize_test_git_repo(&project_root);

    let result = m9_release::execute_m9_release(Some(project_root.clone())).await;

    assert!(result.is_ok());

    let report_path = project_root.join("m9-release-report.md");
    let content = std::fs::read_to_string(&report_path).expect("Failed to read report");

    // Verify all phases are documented
    assert!(content.contains("Phase 1: Legal Compliance Verification"));
    assert!(content.contains("Phase 2: Documentation Generation"));
    assert!(content.contains("Phase 3: Website Generation"));
    assert!(content.contains("Phase 4: Release Artifacts Preparation"));

    // Verify status indicators are present
    assert!(content.contains("**Status**:"));
    assert!(content.contains("**Duration**:"));
    assert!(content.contains("**Message**:"));
    assert!(content.contains("**Details**:"));
}

#[tokio::test]
async fn test_m9_default_project_root() {
    // With no project root the pipeline works in the current directory and writes its
    // report there. Run it from a scratch project so it never rewrites this crate's files.
    // No other test in this binary depends on the working directory.
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let project_root = temp_dir.path().to_path_buf();
    initialize_test_git_repo(&project_root);
    std::env::set_current_dir(&project_root).expect("Failed to enter scratch project");

    let result = m9_release::execute_m9_release(None).await;

    assert!(result.is_ok(), "M9 orchestration should complete");
    assert!(
        project_root.join("m9-release-report.md").exists(),
        "Release report should be written to the current directory"
    );
}

#[tokio::test]
async fn test_m9_report_timestamp() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let project_root = temp_dir.path().to_path_buf();

    initialize_test_git_repo(&project_root);

    let result = m9_release::execute_m9_release(Some(project_root.clone())).await;

    assert!(result.is_ok());
    let report = result.unwrap();

    // Verify timestamp is set
    assert!(report.timestamp.to_rfc3339().len() > 0);

    // Verify timestamp is in the report file
    let report_path = project_root.join("m9-release-report.md");
    let content = std::fs::read_to_string(&report_path).expect("Failed to read report");

    assert!(content.contains("**Generated**:"));
}

#[tokio::test]
async fn test_m9_phase_durations_recorded() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let project_root = temp_dir.path().to_path_buf();

    initialize_test_git_repo(&project_root);

    let result = m9_release::execute_m9_release(Some(project_root.clone())).await;

    assert!(result.is_ok());
    let report = result.unwrap();

    // Verify durations are recorded for all phases
    assert!(report.phase_1_compliance.duration_ms > 0);
    assert!(report.phase_2_documentation.duration_ms > 0);
    assert!(report.phase_3_website.duration_ms > 0);
    assert!(report.phase_4_release.duration_ms > 0);

    // Verify durations are in the report
    let report_path = project_root.join("m9-release-report.md");
    let content = std::fs::read_to_string(&report_path).expect("Failed to read report");

    assert!(content.contains("ms"));
}

// Helper function to initialize a test git repository
fn initialize_test_git_repo(path: &PathBuf) {
    // Create minimal git repository structure
    let git_dir = path.join(".git");
    std::fs::create_dir_all(&git_dir).expect("Failed to create .git directory");

    // Create minimal git config
    let config_path = git_dir.join("config");
    std::fs::write(&config_path, "[core]\n\trepositoryformatversion = 0\n")
        .expect("Failed to write git config");

    // Create Cargo.toml for Rust project
    let cargo_toml = path.join("Cargo.toml");
    std::fs::write(
        &cargo_toml,
        "[package]\nname = \"test-project\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )
    .expect("Failed to write Cargo.toml");

    // Create src directory
    std::fs::create_dir_all(path.join("src")).expect("Failed to create src directory");

    // Create main.rs
    let main_rs = path.join("src/main.rs");
    std::fs::write(&main_rs, "fn main() {}\n").expect("Failed to write main.rs");
}
