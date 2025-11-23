//! Snapshot testing API
//! This module provides ergonomic macros and utilities for snapshot testing.
//! It re-exports `insta` functionality and adds custom helpers for CLI testing.

// Re-export insta macros and types (only available in test or with testing feature)
#[cfg(any(test, feature = "testing"))]
#[allow(unused_imports)]
pub use insta::Settings;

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
            .unwrap_or_else(|e| panic!("Failed to read file for snapshot: {}: {}", $path, e));

        let normalizer = $crate::infrastructure::testing::Normalizer::new();
        let normalized = normalizer.normalize(&content);

        $crate::infrastructure::testing::assert_snapshot!($name, normalized);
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
            .unwrap_or_else(|e| panic!("Failed to read file for snapshot: {}: {}", $path, e));

        let normalized = $normalizer.normalize(&content);

        $crate::infrastructure::testing::assert_snapshot!($name, normalized);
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
        let snapshot = $crate::infrastructure::testing::FileSystemSnapshot::capture(
            std::path::Path::new($dir),
        )
        .unwrap_or_else(|e| panic!("Failed to capture directory snapshot: {}: {}", $dir, e));

        let mut snapshot_str = snapshot.to_snapshot_string();

        let normalizer = $crate::infrastructure::testing::Normalizer::new();
        snapshot_str = normalizer.normalize(&snapshot_str);

        $crate::infrastructure::testing::assert_snapshot!($name, snapshot_str);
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
        let snapshot = $crate::infrastructure::testing::FileSystemSnapshot::capture(
            std::path::Path::new($dir),
        )
        .unwrap_or_else(|e| panic!("Failed to capture directory snapshot: {}: {}", $dir, e));

        let mut snapshot_str = snapshot.to_snapshot_string();
        snapshot_str = $normalizer.normalize(&snapshot_str);

        $crate::infrastructure::testing::assert_snapshot!($name, snapshot_str);
    }};
}

/// Represents the output of a CLI command execution
///
/// This struct captures stdout, stderr, and exit code from a command execution,
/// making it easy to snapshot the complete output of CLI commands.
///
/// # Examples
///
/// ```ignore
/// use workspace_tools::infrastructure::testing::snapshot::CommandOutput;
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
    /// ```ignore
    /// use workspace_tools::infrastructure::testing::snapshot::CommandOutput;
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
    /// ```ignore
    /// use workspace_tools::infrastructure::testing::snapshot::CommandOutput;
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
    /// ```ignore
    /// use workspace_tools::infrastructure::testing::snapshot::CommandOutput;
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
    /// ```ignore
    /// use workspace_tools::infrastructure::testing::snapshot::CommandOutput;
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
