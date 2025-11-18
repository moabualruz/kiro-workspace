//! Snapshot testing API
//!
//! This module provides ergonomic macros and utilities for snapshot testing.
//! It re-exports `insta` functionality and adds custom helpers for CLI testing.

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
}
