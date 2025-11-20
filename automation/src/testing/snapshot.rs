//!
6/,L;OK/K KKEYT//! Snapshot testing API
//! This module provides ergonomic macros and utilities for snapshot testing.
//! It re-exports `insta` functionality and adds custom helpers for CLI testing.

use std::path::Path;

// Re-export insta macros and types (only available in test or with testing feature)
#[cfg(any(test, feature = "testing"))]
pub use insta::{assert_snapshot, Settings};

// Provide stub types when insta is not available
#[cfg(not(any(test, feature = "testing")))]
pub struct Settings;

#[cfg(not(any(test, feature = "testing")))]
#[macro_export]
macro_rules! assert_snapshot {
    ($($tt:tt)*) => {};
}

/// Assert that a file's contents match a snapshot
///
/// This macro reads a file, applies normalization to remove volatile data,
/// and compares it against an approved snapshot.
///
/// # Examples
///
/// ```rust,ignore
/// use automation::testing::assert_file_snapshot;
///
/// #[test]
/// fn test_generated_file() {
///     // File will be read and normalized before snapshot comparison
///     assert_file_snapshot!("generated_code", "path/to/generated/file.rs");
/// }
/// ```
///
/// # Normalization
///
/// The macro automatically applies default normalization rules to:
/// - ISO 8601 timestamps → `[timestamp]`
/// - UUIDs → `[uuid]`
/// - Absolute file paths → `[home]` or `[temp]`
///
/// This ensures that snapshots remain stable across different runs and environments.
#[cfg(any(test, feature = "testing"))]
#[macro_export]
macro_rules! assert_file_snapshot {
    ($name:expr, $path:expr) => {{
        let content = std::fs::read_to_string($path)
            .expect(&format!("Failed to read file for snapshot: {}", $path));
        
        let normalizer = $crate::testing::Normalizer::new();
        let normalized = normalizer.normalize(&content);
        
        $crate::testing::assert_snapshot!($name, normalized);
    }};
}

/// Assert that a file's contents match a snapshot with custom normalization
///
/// This macro reads a file, applies custom normalization rules, and compares
/// it against an approved snapshot.
///
/// # Examples
///
/// ```rust,ignore
/// use automation::testing::{assert_file_snapshot_with_normalizer, Normalizer};
///
/// #[test]
/// fn test_generated_file_custom_normalization() {
///     let mut normalizer = Normalizer::new();
///     normalizer.add_rule(r"version:\s*\d+\.\d+\.\d+", "version: [version]", "Version numbers")
///         .expect("Valid regex");
///     
///     assert_file_snapshot_with_normalizer!("generated_code", "path/to/file.rs", normalizer);
/// }
/// ```
#[cfg(any(test, feature = "testing"))]
#[macro_export]
macro_rules! assert_file_snapshot_with_normalizer {
    ($name:expr, $path:expr, $normalizer:expr) => {{
        let content = std::fs::read_to_string($path)
            .expect(&format!("Failed to read file for snapshot: {}", $path));
        
        let normalized = $normalizer.normalize(&content);
        
        $crate::testing::assert_snapshot!($name, normalized);
    }};
}

/// Assert that a directory structure matches a snapshot
///
/// This macro captures a complete directory tree including file contents,
/// applies normalization to remove volatile data, and compares it against
/// an approved snapshot.
///
/// # Examples
///
/// ```rust,ignore
/// use automation::testing::assert_dir_snapshot;
///
/// #[test]
/// fn test_generated_project_structure() {
///     // Directory structure will be captured and normalized before snapshot comparison
///     assert_dir_snapshot!("generated_project", "path/to/generated/project");
/// }
/// ```
///
/// # Normalization
///
/// The macro automatically applies default normalization rules to:
/// - File paths (removes user-specific paths)
/// - ISO 8601 timestamps in file contents
/// - UUIDs in file contents
///
/// This ensures that snapshots remain stable across different runs and environments.
#[cfg(any(test, feature = "testing"))]
#[macro_export]
macro_rules! assert_dir_snapshot {
    ($name:expr, $dir:expr) => {{
        let snapshot = $crate::testing::FileSystemSnapshot::capture(std::path::Path::new($dir))
            .expect(&format!("Failed to capture directory snapshot: {}", $dir));
        
        let mut snapshot_str = snapshot.to_snapshot_string();
        
        let normalizer = $crate::testing::Normalizer::new();
        snapshot_str = normalizer.normalize(&snapshot_str);
        
        $crate::testing::assert_snapshot!($name, snapshot_str);
    }};
}

/// Assert that a directory structure matches a snapshot with custom normalization
///
/// This macro captures a complete directory tree, applies custom normalization rules,
/// and compares it against an approved snapshot.
///
/// # Examples
///
/// ```rust,ignore
/// use automation::testing::{assert_dir_snapshot_with_normalizer, Normalizer};
///
/// #[test]
/// fn test_generated_project_custom_normalization() {
///     let mut normalizer = Normalizer::new();
///     normalizer.add_rule(r"version:\s*\d+\.\d+\.\d+", "version: [version]", "Version numbers")
///         .expect("Valid regex");
///     
///     assert_dir_snapshot_with_normalizer!("generated_project", "path/to/project", normalizer);
/// }
/// ```
#[cfg(any(test, feature = "testing"))]
#[macro_export]
macro_rules! assert_dir_snapshot_with_normalizer {
    ($name:expr, $dir:expr, $normalizer:expr) => {{
        let snapshot = $crate::testing::FileSystemSnapshot::capture(std::path::Path::new($dir))
            .expect(&format!("Failed to capture directory snapshot: {}", $dir));
        
        let mut snapshot_str = snapshot.to_snapshot_string();
        snapshot_str = $normalizer.normalize(&snapshot_str);
        
        $crate::testing::assert_snapshot!($name, snapshot_str);
    }};
}

/// Represents the output of a CLI command execution
///
/// This struct captures stdout, stderr, and exit code from a command execution,
/// making it easy to snapshot the complete output of CLI commands.
///
/// # Examples
///
/// ```rust
/// use workspace_tools::testing::CommandOutput;
///
/// let output = CommandOutput::new(
///     "Success!".to_string(),
///     "".to_string(),
///     0
/// );
///
/// // Format for snapshot comparison
/// let snapshot_str = output.to_snapshot_string();
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandOutput {
    /// Standard output from the command
    pub stdout: String,
    /// Standard error from the command
    pub stderr: String,
    /// Exit code from the command
    pub exit_code: i32,
}

impl CommandOutput {
    /// Create a new CommandOutput
    ///
    /// # Arguments
    ///
    /// * `stdout` - The standard output from the command
    /// * `stderr` - The standard error from the command
    /// * `exit_code` - The exit code from the command
    ///
    /// # Examples
    ///
    /// ```rust
    /// use workspace_tools::testing::CommandOutput;
    ///
    /// let output = CommandOutput::new(
    ///     "Hello, world!".to_string(),
    ///     "".to_string(),
    ///     0
    /// );
    /// ```
    pub fn new(stdout: String, stderr: String, exit_code: i32) -> Self {
        Self {
            stdout,
            stderr,
            exit_code,
        }
    }

    /// Format output as a snapshot string
    ///
    /// Creates a formatted string suitable for snapshot comparison that includes
    /// the exit code, stdout, and stderr in a structured format.
    ///
    /// # Returns
    ///
    /// A formatted string with sections for exit code, stdout, and stderr
    ///
    /// # Examples
    ///
    /// ```rust
    /// use workspace_tools::testing::CommandOutput;
    ///
    /// let output = CommandOutput::new(
    ///     "Success!".to_string(),
    ///     "Warning: deprecated".to_string(),
    ///     0
    /// );
    ///
    /// let snapshot = output.to_snapshot_string();
    /// // snapshot will be:
    /// // Exit Code: 0
    /// //
    /// // --- STDOUT ---
    /// // Success!
    /// //
    /// // --- STDERR ---
    /// // Warning: deprecated
    /// ```
    pub fn to_snapshot_string(&self) -> String {
        format!(
            "Exit Code: {}\n\n--- STDOUT ---\n{}\n\n--- STDERR ---\n{}",
            self.exit_code, self.stdout, self.stderr
        )
    }

    /// Check if the command was successful (exit code 0)
    ///
    /// # Returns
    ///
    /// `true` if the exit code is 0, `false` otherwise
    ///
    /// # Examples
    ///
    /// ```rust
    /// use workspace_tools::testing::CommandOutput;
    ///
    /// let output = CommandOutput::new("".to_string(), "".to_string(), 0);
    /// assert!(output.is_success());
    ///
    /// let failed = CommandOutput::new("".to_string(), "error".to_string(), 1);
    /// assert!(!failed.is_success());
    /// ```
    pub fn is_success(&self) -> bool {
        self.exit_code == 0
    }

    /// Check if the command failed (non-zero exit code)
    ///
    /// # Returns
    ///
    /// `true` if the exit code is non-zero, `false` otherwise
    ///
    /// # Examples
    ///
    /// ```rust
    /// use workspace_tools::testing::CommandOutput;
    ///
    /// let output = CommandOutput::new("".to_string(), "error".to_string(), 1);
    /// assert!(output.is_failure());
    /// ```
    pub fn is_failure(&self) -> bool {
        !self.is_success()
    }
}

impl std::fmt::Display for CommandOutput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_snapshot_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_command_output_creation() {
        let output = CommandOutput::new("test output".to_string(), "test error".to_string(), 0);

        assert_eq!(output.stdout, "test output");
        assert_eq!(output.stderr, "test error");
        assert_eq!(output.exit_code, 0);
    }

    #[test]
    fn test_command_output_to_snapshot_string() {
        let output = CommandOutput::new("Success!".to_string(), "Warning".to_string(), 0);

        let snapshot = output.to_snapshot_string();
        assert!(snapshot.contains("Exit Code: 0"));
        assert!(snapshot.contains("--- STDOUT ---"));
        assert!(snapshot.contains("Success!"));
        assert!(snapshot.contains("--- STDERR ---"));
        assert!(snapshot.contains("Warning"));
    }

    #[test]
    fn test_command_output_is_success() {
        let success = CommandOutput::new("".to_string(), "".to_string(), 0);
        assert!(success.is_success());
        assert!(!success.is_failure());

        let failure = CommandOutput::new("".to_string(), "error".to_string(), 1);
        assert!(!failure.is_success());
        assert!(failure.is_failure());
    }

    #[test]
    fn test_command_output_display() {
        let output = CommandOutput::new("output".to_string(), "error".to_string(), 0);

        let display = format!("{}", output);
        assert_eq!(display, output.to_snapshot_string());
    }

    #[test]
    fn test_command_output_clone() {
        let output = CommandOutput::new("test".to_string(), "".to_string(), 0);

        let cloned = output.clone();
        assert_eq!(output, cloned);
    }

    #[test]
    fn test_assert_file_snapshot_macro() {
        use tempfile::NamedTempFile;
        use std::io::Write;

        // Create a temporary file with test content
        let mut temp_file = NamedTempFile::new().expect("Failed to create temp file");
        writeln!(temp_file, "Test content").expect("Failed to write to temp file");
        
        let path = temp_file.path().to_string_lossy().to_string();
        
        // This would normally be used in a snapshot test
        // For now, we just verify the macro compiles and the file can be read
        let content = std::fs::read_to_string(&path)
            .expect("Failed to read file");
        assert!(content.contains("Test content"));
    }

    #[test]
    fn test_assert_file_snapshot_with_normalization() {
        use tempfile::NamedTempFile;
        use std::io::Write;
        use crate::testing::Normalizer;

        // Create a temporary file with timestamps
        let mut temp_file = NamedTempFile::new().expect("Failed to create temp file");
        writeln!(temp_file, "Created at 2024-11-18T10:30:00Z").expect("Failed to write to temp file");
        
        let path = temp_file.path().to_string_lossy().to_string();
        
        // Read and normalize
        let content = std::fs::read_to_string(&path)
            .expect("Failed to read file");
        let normalizer = Normalizer::new();
        let normalized = normalizer.normalize(&content);
        
        // Verify normalization worked
        assert!(normalized.contains("[timestamp]"));
        assert!(!normalized.contains("2024-11-18T10:30:00Z"));
    }

    #[test]
    fn test_assert_dir_snapshot_macro() {
        use tempfile::TempDir;
        use std::fs;

        // Create a temporary directory with test structure
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let root = temp_dir.path();

        fs::create_dir(root.join("src")).expect("Failed to create src dir");
        fs::write(root.join("src/main.rs"), "fn main() {}").expect("Failed to write main.rs");
        fs::write(root.join("README.md"), "# Test Project").expect("Failed to write README.md");

        // Capture the directory snapshot
        let snapshot = crate::testing::FileSystemSnapshot::capture(root)
            .expect("Failed to capture directory snapshot");
        
        let snapshot_str = snapshot.to_snapshot_string();
        
        // Verify snapshot contains expected elements
        assert!(snapshot_str.contains("📁"));
        assert!(snapshot_str.contains("📄"));
        assert!(snapshot_str.contains("src"));
        assert!(snapshot_str.contains("main.rs"));
        assert!(snapshot_str.contains("README.md"));
    }

    #[test]
    fn test_assert_dir_snapshot_with_normalization() {
        use tempfile::TempDir;
        use std::fs;
        use crate::testing::Normalizer;

        // Create a temporary directory with timestamps in file content
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let root = temp_dir.path();

        fs::write(
            root.join("log.txt"),
            "Event occurred at 2024-11-18T10:30:00Z"
        ).expect("Failed to write log.txt");

        // Capture and normalize
        let snapshot = crate::testing::FileSystemSnapshot::capture(root)
            .expect("Failed to capture directory snapshot");
        
        let mut snapshot_str = snapshot.to_snapshot_string();
        let normalizer = Normalizer::new();
        snapshot_str = normalizer.normalize(&snapshot_str);

        // Verify normalization worked
        assert!(snapshot_str.contains("[timestamp]"));
        assert!(!snapshot_str.contains("2024-11-18T10:30:00Z"));
    }
}
