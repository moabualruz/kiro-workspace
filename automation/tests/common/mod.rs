//! Common test utilities and helpers
//!
//! This module provides shared test infrastructure used across all test files.

use assert_cmd::Command;
use insta::assert_snapshot;
use std::fs;
use std::path::PathBuf;
use std::process::Command as ProcessCommand;
use tempfile::TempDir;
use workspace_tools::testing::normalization::Normalizer;
use workspace_tools::testing::FileSystemSnapshot;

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

    /// Capture workspace state as a snapshot
    ///
    /// Captures the complete directory structure of the workspace including
    /// file contents, metadata, and structure. This is useful for verifying
    /// that file generation commands produce the expected output.
    ///
    /// # Returns
    ///
    /// A `FileSystemSnapshot` containing the captured workspace structure
    ///
    /// # Panics
    ///
    /// Panics if the workspace cannot be read
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use common::E2ETestWorkspace;
    /// let workspace = E2ETestWorkspace::new();
    /// workspace.init();
    /// let snapshot = workspace.capture_snapshot();
    /// ```
    pub fn capture_snapshot(&self) -> workspace_tools::testing::FileSystemSnapshot {
        workspace_tools::testing::FileSystemSnapshot::capture(&self.root)
            .expect("Failed to capture workspace snapshot")
    }

    /// Assert workspace structure matches a snapshot
    ///
    /// Captures the complete workspace directory structure, applies normalization
    /// to remove volatile data (paths, timestamps, UUIDs), and asserts it matches
    /// the approved snapshot.
    ///
    /// # Arguments
    ///
    /// * `name` - Snapshot name identifier
    ///
    /// # Panics
    ///
    /// Panics if the workspace cannot be read or if the snapshot doesn't match
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use common::E2ETestWorkspace;
    /// let workspace = E2ETestWorkspace::new();
    /// workspace.init();
    /// workspace.assert_workspace_snapshot("generated_project_structure");
    /// ```
    pub fn assert_workspace_snapshot(&self, name: &str) {
        let snapshot = self.capture_snapshot();
        let mut snapshot_str = snapshot.to_snapshot_string();

        // Apply normalization to remove volatile data from paths and file contents
        let normalizer = Normalizer::new();
        snapshot_str = normalizer.normalize(&snapshot_str);

        // Assert snapshot matches approved baseline
        assert_snapshot!(name, snapshot_str);
    }

    /// Assert workspace structure matches a snapshot with custom normalization
    ///
    /// Captures the complete workspace directory structure, applies custom
    /// normalization rules, and asserts it matches the approved snapshot.
    ///
    /// # Arguments
    ///
    /// * `name` - Snapshot name identifier
    /// * `normalizer` - Custom normalizer with additional rules
    ///
    /// # Panics
    ///
    /// Panics if the workspace cannot be read or if the snapshot doesn't match
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use common::E2ETestWorkspace;
    /// # use workspace_tools::testing::Normalizer;
    /// let workspace = E2ETestWorkspace::new();
    /// workspace.init();
    ///
    /// let mut normalizer = Normalizer::new();
    /// normalizer.add_rule(r"version:\s*\d+\.\d+\.\d+", "version: [version]", "Version numbers")
    ///     .expect("Valid regex");
    ///
    /// workspace.assert_workspace_snapshot_with_normalizer("generated_project", &normalizer);
    /// ```
    pub fn assert_workspace_snapshot_with_normalizer(&self, name: &str, normalizer: &Normalizer) {
        let snapshot = self.capture_snapshot();
        let mut snapshot_str = snapshot.to_snapshot_string();

        // Apply custom normalization
        snapshot_str = normalizer.normalize(&snapshot_str);

        // Assert snapshot matches approved baseline
        assert_snapshot!(name, snapshot_str);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_workspace_creation() {
        let workspace = E2ETestWorkspace::new();
        assert!(workspace.root.exists());
    }

    #[test]
    fn test_workspace_init() {
        let workspace = E2ETestWorkspace::new();
        workspace.init();

        // Verify workspace structure was created
        assert!(workspace.file_exists(".kiro/specs"));
        assert!(workspace.file_exists(".kiro/steering"));
        assert!(workspace.file_exists("projects"));
        assert!(workspace.file_exists(".kiro/workspace.json"));
    }

    #[test]
    fn test_create_and_read_file() {
        let workspace = E2ETestWorkspace::new();
        workspace.init();

        workspace.create_file("test.txt", "Hello, World!");
        let content = workspace.read_file("test.txt");

        assert_eq!(content, "Hello, World!");
    }

    #[test]
    fn test_file_exists() {
        let workspace = E2ETestWorkspace::new();
        workspace.init();

        workspace.create_file("exists.txt", "content");
        assert!(workspace.file_exists("exists.txt"));
        assert!(!workspace.file_exists("does_not_exist.txt"));
    }

    #[test]
    fn test_capture_workspace_snapshot() {
        let workspace = E2ETestWorkspace::new();
        workspace.init();

        // Create some files
        workspace.create_file("src/main.rs", "fn main() {}");
        workspace.create_file("README.md", "# Test Project");

        // Capture snapshot
        let snapshot = workspace.capture_snapshot();
        let snapshot_str = snapshot.to_snapshot_string();

        // Verify snapshot contains expected elements
        assert!(snapshot_str.contains("📁"));
        assert!(snapshot_str.contains("📄"));
        assert!(snapshot_str.contains("main.rs"));
        assert!(snapshot_str.contains("README.md"));
    }

    #[test]
    fn test_workspace_snapshot_with_normalization() {
        let workspace = E2ETestWorkspace::new();
        workspace.init();

        // Create a file with timestamps
        workspace.create_file(
            "log.txt",
            "Event occurred at 2024-11-18T10:30:00Z with ID 550e8400-e29b-41d4-a716-446655440000",
        );

        // Capture and normalize
        let snapshot = workspace.capture_snapshot();
        let mut snapshot_str = snapshot.to_snapshot_string();

        let normalizer = Normalizer::new();
        snapshot_str = normalizer.normalize(&snapshot_str);

        // Verify normalization worked
        assert!(snapshot_str.contains("[timestamp]"));
        assert!(snapshot_str.contains("[uuid]"));
        assert!(!snapshot_str.contains("2024-11-18T10:30:00Z"));
        assert!(!snapshot_str.contains("550e8400-e29b-41d4-a716-446655440000"));
    }

    #[test]
    fn test_workspace_snapshot_with_custom_normalizer() {
        let workspace = E2ETestWorkspace::new();
        workspace.init();

        // Create a file with version numbers
        workspace.create_file("version.txt", "version: 1.2.3");

        // Create custom normalizer
        let mut normalizer = Normalizer::new();
        normalizer
            .add_rule(
                r"version:\s*\d+\.\d+\.\d+",
                "version: [version]",
                "Version numbers",
            )
            .expect("Valid regex");

        // Capture and normalize
        let snapshot = workspace.capture_snapshot();
        let mut snapshot_str = snapshot.to_snapshot_string();
        snapshot_str = normalizer.normalize(&snapshot_str);

        // Verify custom normalization worked
        assert!(snapshot_str.contains("version: [version]"));
        assert!(!snapshot_str.contains("version: 1.2.3"));
    }

    #[test]
    fn test_file_snapshot_with_text_content() {
        let workspace = E2ETestWorkspace::new();
        workspace.init();

        // Create a file with multiple lines
        let content = "Line 1\nLine 2\nLine 3\nLine 4\nLine 5";
        workspace.create_file("multiline.txt", content);

        // Capture snapshot
        let snapshot = workspace.capture_snapshot();
        let snapshot_str = snapshot.to_snapshot_string();

        // Verify content is included in snapshot
        assert!(snapshot_str.contains("Line 1"));
        assert!(snapshot_str.contains("Line 2"));
        assert!(snapshot_str.contains("multiline.txt"));
    }

    #[test]
    fn test_directory_structure_snapshot() {
        let workspace = E2ETestWorkspace::new();
        workspace.init();

        // Create nested directory structure
        workspace.create_file("src/main.rs", "fn main() {}");
        workspace.create_file("src/lib.rs", "pub fn lib() {}");
        workspace.create_file("tests/integration_test.rs", "#[test]\nfn test() {}");
        workspace.create_file("Cargo.toml", "[package]\nname = \"test\"");

        // Capture snapshot
        let snapshot = workspace.capture_snapshot();
        let snapshot_str = snapshot.to_snapshot_string();

        // Verify directory structure is captured
        assert!(snapshot_str.contains("src"));
        assert!(snapshot_str.contains("tests"));
        assert!(snapshot_str.contains("main.rs"));
        assert!(snapshot_str.contains("lib.rs"));
        assert!(snapshot_str.contains("integration_test.rs"));
        assert!(snapshot_str.contains("Cargo.toml"));
    }

    #[test]
    fn test_snapshot_with_binary_files() {
        let workspace = E2ETestWorkspace::new();
        workspace.init();

        // Create a small binary file
        let binary_content = vec![0u8; 100];
        let binary_path = workspace.path("binary.bin");
        fs::write(&binary_path, binary_content).expect("Failed to write binary file");

        // Capture snapshot
        let snapshot = workspace.capture_snapshot();
        let snapshot_str = snapshot.to_snapshot_string();

        // Verify binary file is indicated
        assert!(snapshot_str.contains("binary.bin"));
        assert!(snapshot_str.contains("[binary content]"));
    }

    #[test]
    fn test_snapshot_preserves_file_sizes() {
        let workspace = E2ETestWorkspace::new();
        workspace.init();

        workspace.create_file("small.txt", "small");
        workspace.create_file("large.txt", "This is a larger file with more content");

        // Capture snapshot
        let snapshot = workspace.capture_snapshot();
        let snapshot_str = snapshot.to_snapshot_string();

        // Verify file sizes are included
        assert!(snapshot_str.contains("bytes"));
        assert!(snapshot_str.contains("small.txt"));
        assert!(snapshot_str.contains("large.txt"));
    }
}
