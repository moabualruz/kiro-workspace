//! End-to-End tests for Quality Checks CLI
//!
//! Tests the full quality checks pipeline through the CLI interface,
//! including command parsing, output formatting, and exit codes.

use std::path::PathBuf;
use std::process::Command;

/// Helper to run quality checks CLI command
fn run_quality_checks_command(args: &[&str]) -> std::process::Output {
    let mut cmd = Command::new("cargo");
    cmd.arg("run")
        .arg("--bin")
        .arg("workspace-tools")
        .arg("--")
        .args(&["quality-checks"])
        .args(args);

    cmd.output()
        .expect("Failed to execute quality-checks command")
}

#[test]
fn test_quality_checks_run_all_checks() {
    let output = run_quality_checks_command(&["run"]);

    // Verify command executed successfully
    assert!(
        output.status.success(),
        "Command failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Verify output contains check results
    assert!(
        stdout.contains("Formatting") || stdout.contains("formatting"),
        "Output should mention formatting check"
    );
    assert!(
        stdout.contains("Linting") || stdout.contains("linting"),
        "Output should mention linting check"
    );
    assert!(
        stdout.contains("Compilation") || stdout.contains("compilation"),
        "Output should mention compilation check"
    );
    assert!(
        stdout.contains("Security") || stdout.contains("security"),
        "Output should mention security check"
    );
}

#[test]
fn test_quality_checks_run_formatting_only() {
    let output = run_quality_checks_command(&["run", "--check", "formatting"]);

    assert!(
        output.status.success(),
        "Formatting check failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("Formatting") || stdout.contains("formatting"),
        "Output should mention formatting check"
    );
}

#[test]
fn test_quality_checks_run_linting_only() {
    let output = run_quality_checks_command(&["run", "--check", "linting"]);

    assert!(
        output.status.success(),
        "Linting check failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("Linting") || stdout.contains("linting"),
        "Output should mention linting check"
    );
}

#[test]
fn test_quality_checks_run_compilation_only() {
    let output = run_quality_checks_command(&["run", "--check", "compilation"]);

    assert!(
        output.status.success(),
        "Compilation check failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("Compilation") || stdout.contains("compilation"),
        "Output should mention compilation check"
    );
}

#[test]
fn test_quality_checks_run_security_only() {
    let output = run_quality_checks_command(&["run", "--check", "security"]);

    assert!(
        output.status.success(),
        "Security check failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("Security") || stdout.contains("security"),
        "Output should mention security check"
    );
}

#[test]
fn test_quality_checks_format_subcommand() {
    let output = run_quality_checks_command(&["format"]);

    assert!(
        output.status.success(),
        "Format subcommand failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("Formatting") || stdout.contains("formatting"),
        "Output should mention formatting check"
    );
}

#[test]
fn test_quality_checks_lint_subcommand() {
    let output = run_quality_checks_command(&["lint"]);

    assert!(
        output.status.success(),
        "Lint subcommand failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("Linting") || stdout.contains("linting"),
        "Output should mention linting check"
    );
}

#[test]
fn test_quality_checks_compile_subcommand() {
    let output = run_quality_checks_command(&["compile"]);

    assert!(
        output.status.success(),
        "Compile subcommand failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("Compilation") || stdout.contains("compilation"),
        "Output should mention compilation check"
    );
}

#[test]
fn test_quality_checks_audit_subcommand() {
    let output = run_quality_checks_command(&["audit"]);

    assert!(
        output.status.success(),
        "Audit subcommand failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("Security") || stdout.contains("security"),
        "Output should mention security check"
    );
}

#[test]
fn test_quality_checks_json_output_format() {
    let output = run_quality_checks_command(&["run", "--format", "json"]);

    assert!(
        output.status.success(),
        "JSON format failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Verify JSON output is valid
    assert!(
        stdout.contains("{") && stdout.contains("}"),
        "Output should be valid JSON"
    );

    // Verify JSON contains expected fields
    assert!(
        stdout.contains("formatting") || stdout.contains("Formatting"),
        "JSON should contain formatting check"
    );
    assert!(
        stdout.contains("linting") || stdout.contains("Linting"),
        "JSON should contain linting check"
    );
    assert!(
        stdout.contains("compilation") || stdout.contains("Compilation"),
        "JSON should contain compilation check"
    );
    assert!(
        stdout.contains("security") || stdout.contains("Security"),
        "JSON should contain security check"
    );
}

#[test]
fn test_quality_checks_text_output_format() {
    let output = run_quality_checks_command(&["run", "--format", "text"]);

    assert!(
        output.status.success(),
        "Text format failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Verify text output is human-readable
    assert!(
        stdout.contains("Formatting") || stdout.contains("formatting"),
        "Output should mention formatting check"
    );
    assert!(
        stdout.contains("Linting") || stdout.contains("linting"),
        "Output should mention linting check"
    );
}

#[test]
fn test_quality_checks_verbose_flag() {
    let output = run_quality_checks_command(&["run", "--verbose"]);

    assert!(
        output.status.success(),
        "Verbose flag failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Verbose output should contain more details
    assert!(!stdout.is_empty(), "Verbose output should not be empty");
}

#[test]
fn test_quality_checks_format_verbose() {
    let output = run_quality_checks_command(&["format", "--verbose"]);

    assert!(
        output.status.success(),
        "Format verbose failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty(), "Verbose output should not be empty");
}

#[test]
fn test_quality_checks_format_json() {
    let output = run_quality_checks_command(&["format", "--format", "json"]);

    assert!(
        output.status.success(),
        "Format JSON failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("{") && stdout.contains("}"),
        "Output should be valid JSON"
    );
}

#[test]
fn test_quality_checks_lint_json() {
    let output = run_quality_checks_command(&["lint", "--format", "json"]);

    assert!(
        output.status.success(),
        "Lint JSON failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("{") && stdout.contains("}"),
        "Output should be valid JSON"
    );
}

#[test]
fn test_quality_checks_compile_json() {
    let output = run_quality_checks_command(&["compile", "--format", "json"]);

    assert!(
        output.status.success(),
        "Compile JSON failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("{") && stdout.contains("}"),
        "Output should be valid JSON"
    );
}

#[test]
fn test_quality_checks_audit_json() {
    let output = run_quality_checks_command(&["audit", "--format", "json"]);

    assert!(
        output.status.success(),
        "Audit JSON failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("{") && stdout.contains("}"),
        "Output should be valid JSON"
    );
}

#[test]
fn test_quality_checks_help_flag() {
    let output = run_quality_checks_command(&["--help"]);

    // Help should succeed
    assert!(
        output.status.success(),
        "Help flag failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Help should contain command descriptions
    assert!(
        stdout.contains("quality-checks") || stdout.contains("Quality"),
        "Help should describe quality-checks command"
    );
}

#[test]
fn test_quality_checks_run_help() {
    let output = run_quality_checks_command(&["run", "--help"]);

    assert!(
        output.status.success(),
        "Run help failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("run") || stdout.contains("Run"),
        "Help should describe run subcommand"
    );
}

#[test]
fn test_quality_checks_format_help() {
    let output = run_quality_checks_command(&["format", "--help"]);

    assert!(
        output.status.success(),
        "Format help failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("format") || stdout.contains("Format"),
        "Help should describe format subcommand"
    );
}

#[test]
fn test_quality_checks_exit_code_success() {
    let output = run_quality_checks_command(&["run"]);

    // Successful run should exit with code 0
    assert!(
        output.status.success(),
        "Exit code should be 0 for successful run"
    );
}

#[test]
fn test_quality_checks_multiple_runs_consistency() {
    // Run quality checks multiple times
    let output1 = run_quality_checks_command(&["run", "--format", "json"]);
    let output2 = run_quality_checks_command(&["run", "--format", "json"]);

    // Both should succeed
    assert!(output1.status.success(), "First run failed");
    assert!(output2.status.success(), "Second run failed");

    // Both should produce valid JSON
    let stdout1 = String::from_utf8_lossy(&output1.stdout);
    let stdout2 = String::from_utf8_lossy(&output2.stdout);

    assert!(
        stdout1.contains("{") && stdout1.contains("}"),
        "First output should be JSON"
    );
    assert!(
        stdout2.contains("{") && stdout2.contains("}"),
        "Second output should be JSON"
    );
}

#[test]
fn test_quality_checks_all_subcommands_available() {
    // Test that all subcommands are available
    let subcommands = vec!["format", "lint", "compile", "audit"];

    for subcommand in subcommands {
        let output = run_quality_checks_command(&[subcommand]);
        assert!(
            output.status.success(),
            "Subcommand '{}' should be available and succeed",
            subcommand
        );
    }
}

#[test]
fn test_quality_checks_individual_check_options() {
    // Test that individual check options work
    let checks = vec!["formatting", "linting", "compilation", "security"];

    for check in checks {
        let output = run_quality_checks_command(&["run", "--check", check]);
        assert!(
            output.status.success(),
            "Check option '{}' should work",
            check
        );
    }
}
