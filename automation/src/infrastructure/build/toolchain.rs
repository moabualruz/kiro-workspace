//! Toolchain verification for cross-platform builds.
//!
//! This module provides utilities for checking if required Rust toolchains
//! are installed via rustup and generating installation instructions.

use crate::infrastructure::build::cross_platform::BuildTarget;
use std::collections::HashMap;
use std::process::Command;
use thiserror::Error;

/// Errors that can occur during toolchain operations.
#[derive(Debug, Error)]
pub enum ToolchainError {
    /// Failed to execute rustup command
    #[error("Failed to execute rustup: {0}")]
    RustupExecutionError(String),

    /// Toolchain is not installed
    #[error("Toolchain '{0}' is not installed")]
    ToolchainNotInstalled(String),

    /// Failed to parse rustup output
    #[error("Failed to parse rustup output: {0}")]
    ParseError(String),

    /// Rustup is not available
    #[error("rustup is not available on this system")]
    RustupNotAvailable,
}

/// Status of a toolchain installation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ToolchainStatus {
    /// Toolchain is installed and available
    Available,
    /// Toolchain is not installed
    Missing,
}

impl std::fmt::Display for ToolchainStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ToolchainStatus::Available => write!(f, "available"),
            ToolchainStatus::Missing => write!(f, "missing"),
        }
    }
}

/// Information about a toolchain and its installation status.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ToolchainInfo {
    /// The rustup target identifier (e.g., "x86_64-unknown-linux-gnu")
    pub target: String,
    /// Current status of the toolchain
    pub status: ToolchainStatus,
    /// Installation instruction if missing
    pub installation_instruction: Option<String>,
}

impl ToolchainInfo {
    /// Creates a new toolchain info for an available toolchain.
    pub fn available(target: String) -> Self {
        Self {
            target,
            status: ToolchainStatus::Available,
            installation_instruction: None,
        }
    }

    /// Creates a new toolchain info for a missing toolchain.
    pub fn missing(target: String) -> Self {
        let instruction = format!("rustup target add {}", target);
        Self {
            target,
            status: ToolchainStatus::Missing,
            installation_instruction: Some(instruction),
        }
    }

    /// Checks if the toolchain is available.
    pub fn is_available(&self) -> bool {
        self.status == ToolchainStatus::Available
    }
}

/// Trait for checking toolchain availability.
pub trait ToolchainChecker {
    /// Checks if a specific toolchain is installed.
    ///
    /// # Arguments
    ///
    /// * `target` - The rustup target identifier to check
    ///
    /// # Returns
    ///
    /// `Ok(ToolchainInfo)` with the status and installation instruction if needed,
    /// or an error if the check fails.
    fn check_toolchain(&self, target: &str) -> Result<ToolchainInfo, ToolchainError>;

    /// Checks multiple toolchains and returns their status.
    ///
    /// # Arguments
    ///
    /// * `targets` - The build targets to check
    ///
    /// # Returns
    ///
    /// A map of target names to their toolchain info, or an error if checking fails.
    fn check_targets(
        &self,
        targets: &[BuildTarget],
    ) -> Result<HashMap<String, ToolchainInfo>, ToolchainError>;

    /// Gets installation instructions for missing toolchains.
    ///
    /// # Arguments
    ///
    /// * `targets` - The build targets to check
    ///
    /// # Returns
    ///
    /// A vector of installation instructions for missing toolchains.
    fn get_installation_instructions(
        &self,
        targets: &[BuildTarget],
    ) -> Result<Vec<String>, ToolchainError>;
}

/// Default implementation of ToolchainChecker using rustup.
pub struct RustupToolchainChecker;

impl RustupToolchainChecker {
    /// Creates a new rustup-based toolchain checker.
    pub fn new() -> Self {
        Self
    }

    /// Executes `rustup target list` and parses the output.
    fn get_installed_targets() -> Result<Vec<String>, ToolchainError> {
        let output = Command::new("rustup")
            .args(["target", "list"])
            .output()
            .map_err(|e| {
                if e.kind() == std::io::ErrorKind::NotFound {
                    ToolchainError::RustupNotAvailable
                } else {
                    ToolchainError::RustupExecutionError(e.to_string())
                }
            })?;

        if !output.status.success() {
            return Err(ToolchainError::RustupExecutionError(
                String::from_utf8_lossy(&output.stderr).to_string(),
            ));
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        let installed = stdout
            .lines()
            .filter_map(|line| {
                // Lines with installed targets end with "(installed)"
                if line.ends_with("(installed)") {
                    Some(line.split_whitespace().next().unwrap_or("").to_string())
                } else {
                    None
                }
            })
            .collect();

        Ok(installed)
    }
}

impl Default for RustupToolchainChecker {
    fn default() -> Self {
        Self::new()
    }
}

impl ToolchainChecker for RustupToolchainChecker {
    fn check_toolchain(&self, target: &str) -> Result<ToolchainInfo, ToolchainError> {
        let installed = Self::get_installed_targets()?;

        if installed.contains(&target.to_string()) {
            Ok(ToolchainInfo::available(target.to_string()))
        } else {
            Ok(ToolchainInfo::missing(target.to_string()))
        }
    }

    fn check_targets(
        &self,
        targets: &[BuildTarget],
    ) -> Result<HashMap<String, ToolchainInfo>, ToolchainError> {
        let installed = Self::get_installed_targets()?;

        let mut result = HashMap::new();
        for target in targets {
            let info = if installed.contains(&target.rustup_target) {
                ToolchainInfo::available(target.rustup_target.clone())
            } else {
                ToolchainInfo::missing(target.rustup_target.clone())
            };
            result.insert(target.name.clone(), info);
        }

        Ok(result)
    }

    fn get_installation_instructions(
        &self,
        targets: &[BuildTarget],
    ) -> Result<Vec<String>, ToolchainError> {
        let status = self.check_targets(targets)?;

        let instructions: Vec<String> = status
            .values()
            .filter_map(|info| info.installation_instruction.clone())
            .collect();

        Ok(instructions)
    }
}

/// Mock toolchain checker for testing.
#[cfg(test)]
pub struct MockToolchainChecker {
    installed_targets: Vec<String>,
}

#[cfg(test)]
impl MockToolchainChecker {
    /// Creates a new mock checker with the given installed targets.
    pub fn new(installed_targets: Vec<String>) -> Self {
        Self { installed_targets }
    }

    /// Creates a mock checker with all default targets installed.
    pub fn with_all_installed() -> Self {
        Self {
            installed_targets: vec![
                "x86_64-unknown-linux-gnu".to_string(),
                "x86_64-apple-darwin".to_string(),
                "aarch64-apple-darwin".to_string(),
                "x86_64-pc-windows-msvc".to_string(),
            ],
        }
    }

    /// Creates a mock checker with no targets installed.
    pub fn with_none_installed() -> Self {
        Self {
            installed_targets: vec![],
        }
    }
}

#[cfg(test)]
impl ToolchainChecker for MockToolchainChecker {
    fn check_toolchain(&self, target: &str) -> Result<ToolchainInfo, ToolchainError> {
        if self.installed_targets.contains(&target.to_string()) {
            Ok(ToolchainInfo::available(target.to_string()))
        } else {
            Ok(ToolchainInfo::missing(target.to_string()))
        }
    }

    fn check_targets(
        &self,
        targets: &[BuildTarget],
    ) -> Result<HashMap<String, ToolchainInfo>, ToolchainError> {
        let mut result = HashMap::new();
        for target in targets {
            let info = if self.installed_targets.contains(&target.rustup_target) {
                ToolchainInfo::available(target.rustup_target.clone())
            } else {
                ToolchainInfo::missing(target.rustup_target.clone())
            };
            result.insert(target.name.clone(), info);
        }

        Ok(result)
    }

    fn get_installation_instructions(
        &self,
        targets: &[BuildTarget],
    ) -> Result<Vec<String>, ToolchainError> {
        let status = self.check_targets(targets)?;

        let instructions: Vec<String> = status
            .values()
            .filter_map(|info| info.installation_instruction.clone())
            .collect();

        Ok(instructions)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::build::cross_platform::BuildTarget;

    #[test]
    fn test_toolchain_info_available() {
        let info = ToolchainInfo::available("x86_64-unknown-linux-gnu".to_string());
        assert_eq!(info.status, ToolchainStatus::Available);
        assert_eq!(info.target, "x86_64-unknown-linux-gnu");
        assert_eq!(info.installation_instruction, None);
    }

    #[test]
    fn test_toolchain_info_missing() {
        let info = ToolchainInfo::missing("x86_64-unknown-linux-gnu".to_string());
        assert_eq!(info.status, ToolchainStatus::Missing);
        assert_eq!(info.target, "x86_64-unknown-linux-gnu");
        assert_eq!(
            info.installation_instruction,
            Some("rustup target add x86_64-unknown-linux-gnu".to_string())
        );
    }

    #[test]
    fn test_mock_checker_all_installed() {
        let checker = MockToolchainChecker::with_all_installed();
        let targets = BuildTarget::all_defaults();

        let status = checker
            .check_targets(&targets)
            .expect("Failed to check targets");

        assert_eq!(status.len(), 4);
        for (_, info) in status {
            assert_eq!(info.status, ToolchainStatus::Available);
        }
    }

    #[test]
    fn test_mock_checker_none_installed() {
        let checker = MockToolchainChecker::with_none_installed();
        let targets = BuildTarget::all_defaults();

        let status = checker
            .check_targets(&targets)
            .expect("Failed to check targets");

        assert_eq!(status.len(), 4);
        for (_, info) in status {
            assert_eq!(info.status, ToolchainStatus::Missing);
            assert!(info.installation_instruction.is_some());
        }
    }

    #[test]
    fn test_mock_checker_mixed() {
        let checker = MockToolchainChecker::new(vec!["x86_64-unknown-linux-gnu".to_string()]);
        let targets = BuildTarget::all_defaults();

        let status = checker
            .check_targets(&targets)
            .expect("Failed to check targets");

        assert_eq!(status.len(), 4);

        let linux = status.get("linux-x86_64").expect("linux-x86_64 not found");
        assert_eq!(linux.status, ToolchainStatus::Available);

        let windows = status
            .get("windows-x86_64")
            .expect("windows-x86_64 not found");
        assert_eq!(windows.status, ToolchainStatus::Missing);
    }

    #[test]
    fn test_get_installation_instructions() {
        let checker = MockToolchainChecker::new(vec!["x86_64-unknown-linux-gnu".to_string()]);
        let targets = BuildTarget::all_defaults();

        let instructions = checker
            .get_installation_instructions(&targets)
            .expect("Failed to get instructions");

        assert_eq!(instructions.len(), 3); // 3 missing targets
        assert!(instructions.contains(&"rustup target add x86_64-apple-darwin".to_string()));
        assert!(instructions.contains(&"rustup target add aarch64-apple-darwin".to_string()));
        assert!(instructions.contains(&"rustup target add x86_64-pc-windows-msvc".to_string()));
    }

    #[test]
    fn test_check_single_toolchain() {
        let checker = MockToolchainChecker::with_all_installed();

        let info = checker
            .check_toolchain("x86_64-unknown-linux-gnu")
            .expect("Failed to check toolchain");

        assert_eq!(info.status, ToolchainStatus::Available);
        assert_eq!(info.target, "x86_64-unknown-linux-gnu");
    }

    #[test]
    fn test_check_missing_toolchain() {
        let checker = MockToolchainChecker::with_none_installed();

        let info = checker
            .check_toolchain("x86_64-unknown-linux-gnu")
            .expect("Failed to check toolchain");

        assert_eq!(info.status, ToolchainStatus::Missing);
        assert_eq!(
            info.installation_instruction,
            Some("rustup target add x86_64-unknown-linux-gnu".to_string())
        );
    }
}
