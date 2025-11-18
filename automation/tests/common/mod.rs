//! Common test utilities and helpers
//!
//! This module provides shared test infrastructure used across all test files.

use assert_cmd::Command;
use insta::assert_snapshot;
use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;
use workspace_tools::testing::normalization::Normalizer;
use std::process::Command as ProcessCommand;

/// Test workspace helper for end-to-end tests
///
/// Provides an isolated temporary workspace for testing CLI commands
/// and file generation workflows.
pub struct E2ETestWorkspace {
    pub temp_dir: TempDir,
    pub root: PathBuf,
}

impl E2ETestWorkspace {
    /// Create a new test workspace
    pub fn new() -> Self {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let root = temp_dir.path().to_path_buf();

        Self { temp_dir, root }
    }

    /// Initialize workspace structure
    pub fn init(&self) {
        // Create workspace directories
        fs::create_dir_all(self.root.join(".kiro/specs")).expect("Failed to create specs dir");
        fs::create_dir_all(self.root.join(".kiro/steering"))
            .expect("Failed to create steering dir");
        fs::create_dir_all(self.root.join("projects")).expect("Failed to create projects dir");
        fs::create_dir_all(self.root.join("templates")).expect("Failed to create templates dir");
        fs::create_dir_all(self.root.join("boilerplates"))
            .expect("Failed to create boilerplates dir");

        // Create workspace metadata
        let metadata = r#"{
  "workspace": {
    "name": "test-workspace",
    "version": "0.1.0",
    "identity": {
      "type": "personal"
    }
  }
}"#;
        fs::write(self.root.join(".kiro/workspace.json"), metadata)
            .expect("Failed to write workspace metadata");
    }

    /// Create a file with content
    pub fn create_file(&self, relative_path: &str, content: &str) {
        let full_path = self.root.join(relative_path);
        if let Some(parent) = full_path.parent() {
            fs::create_dir_all(parent).expect("Failed to create parent directories");
        }
        fs::write(&full_path, content).expect("Failed to write file");
    }

    /// Read file content
    pub fn read_file(&self, relative_path: &str) -> String {
        fs::read_to_string(self.root.join(relative_path)).expect("Failed to read file")
    }

    /// Check if file exists
    pub fn file_exists(&self, relative_path: &str) -> bool {
        self.root.join(relative_path).exists()
    }

    /// Get absolute path
    pub fn path(&self, relative_path: &str) -> PathBuf {
        self.root.join(relative_path)
    }

    /// Run command and capture output
    ///
    /// Executes the CLI binary with the given arguments in the test workspace.
    /// Captures stdout, stderr, and exit code.
    ///
    /// # Arguments
    ///
    /// * `args` - Command line arguments to pass to the CLI
    ///
    /// # Returns
    ///
    /// A `CommandOutput` struct containing stdout, stderr, and exit code
    ///
    /// # Panics
    ///
    /// Panics if the command cannot be executed
    pub fn run_command(&self, args: &[&str]) -> CommandOutput {
        // Use the binary from the target directory
        let mut cmd = Command::new(
            std::env::current_exe()
                .expect("Failed to get current exe")
                .parent()
                .expect("Failed to get parent directory")
                .join("wst"),
        );
        cmd.args(args).current_dir(&self.root);

        let output = cmd.output().expect("Failed to execute command");

        CommandOutput {
            stdout: String::from_utf8_lossy(&output.stdout).to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).to_string(),
            exit_code: output.status.code().unwrap_or(-1),
        }
    }

    /// Run command and assert output snapshot
    ///
    /// Executes the CLI binary, captures output, applies normalization,
    /// and asserts the output matches the approved snapshot.
    ///
    /// # Arguments
    ///
    /// * `name` - Snapshot name identifier
    /// * `args` - Command line arguments to pass to the CLI
    ///
    /// # Panics
    ///
    /// Panics if the command cannot be executed or if the snapshot doesn't match
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use common::E2ETestWorkspace;
    /// let workspace = E2ETestWorkspace::new();
    /// workspace.init();
    /// workspace.assert_command_snapshot(
    ///     "test_scaffold_command",
    ///     &["scaffold", "--name", "my-api"]
    /// );
    /// ```
    pub fn assert_command_snapshot(&self, name: &str, args: &[&str]) {
        let output = self.run_command(args);

        // Normalize output to remove volatile data
        let normalizer = Normalizer::new();
        let normalized_stdout = normalizer.normalize(&output.stdout);
        let normalized_stderr = normalizer.normalize(&output.stderr);

        // Create combined snapshot with clear delimiters
        let snapshot = format!(
            "Exit Code: {}\n\n--- STDOUT ---\n{}\n\n--- STDERR ---\n{}",
            output.exit_code, normalized_stdout, normalized_stderr
        );

        // Assert snapshot matches approved baseline
        assert_snapshot!(name, snapshot);
    }
}

/// Output from a CLI command execution
///
/// Contains all captured output streams and the exit code.
#[derive(Debug, Clone)]
pub struct CommandOutput {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
}
