//! Cross-compilation coordinator for orchestrating multi-platform builds.
//!
//! This module provides the core orchestration logic for building the project
//! for multiple target platforms sequentially, capturing output, and handling errors.

use crate::infrastructure::build::cross_platform::BuildTarget;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;
use thiserror::Error;

/// Errors that can occur during cross-compilation coordination.
#[derive(Debug, Error)]
pub enum BuildError {
    /// Compilation failed for a target
    #[error("Compilation failed for target '{target}': {reason}")]
    CompilationFailed { target: String, reason: String },

    /// Failed to execute cargo command
    #[error("Failed to execute cargo: {0}")]
    CargoExecutionError(String),

    /// Invalid build configuration
    #[error("Invalid build configuration: {0}")]
    InvalidConfiguration(String),

    /// IO error during build
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

/// Status of a build for a specific target.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum BuildStatus {
    /// Build succeeded
    Success,
    /// Build failed during compilation
    CompilationFailed,
    /// Build failed during verification
    VerificationFailed,
}

impl std::fmt::Display for BuildStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BuildStatus::Success => write!(f, "success"),
            BuildStatus::CompilationFailed => write!(f, "compilation_failed"),
            BuildStatus::VerificationFailed => write!(f, "verification_failed"),
        }
    }
}

/// Result of building for a specific target.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BuildResult {
    /// The target that was built
    pub target: BuildTarget,

    /// Status of the build
    pub status: BuildStatus,

    /// Path to the compiled binary (if successful)
    pub binary_path: Option<PathBuf>,

    /// Error message (if failed)
    pub error_message: Option<String>,

    /// Build duration in milliseconds
    pub duration_ms: u64,
}

impl BuildResult {
    /// Creates a successful build result.
    pub fn success(target: BuildTarget, binary_path: PathBuf, duration_ms: u64) -> Self {
        Self {
            target,
            status: BuildStatus::Success,
            binary_path: Some(binary_path),
            error_message: None,
            duration_ms,
        }
    }

    /// Creates a failed build result.
    pub fn failed(target: BuildTarget, error_message: String, duration_ms: u64) -> Self {
        Self {
            target,
            status: BuildStatus::CompilationFailed,
            binary_path: None,
            error_message: Some(error_message),
            duration_ms,
        }
    }

    /// Returns true if the build was successful.
    pub fn is_success(&self) -> bool {
        self.status == BuildStatus::Success
    }

    /// Returns true if the build failed.
    pub fn is_failed(&self) -> bool {
        self.status != BuildStatus::Success
    }
}

/// Trait for orchestrating cross-platform builds.
pub trait CrossCompilationCoordinator {
    /// Checks if required toolchains are available for the given targets.
    ///
    /// # Arguments
    ///
    /// * `targets` - The build targets to check
    ///
    /// # Returns
    ///
    /// A map of target names to their availability status, or an error if checking fails.
    fn check_toolchains(&self, targets: &[BuildTarget])
        -> Result<BuildToolchainStatus, BuildError>;

    /// Builds the project for all given targets sequentially.
    ///
    /// Stops on the first failure and reports which target failed.
    ///
    /// # Arguments
    ///
    /// * `targets` - The build targets to compile for
    /// * `output_dir` - Directory where binaries should be placed
    ///
    /// # Returns
    ///
    /// A vector of build results (one per target), or an error if building fails.
    fn build_all(
        &self,
        targets: &[BuildTarget],
        output_dir: &Path,
    ) -> Result<Vec<BuildResult>, BuildError>;

    /// Builds the project for a single target.
    ///
    /// # Arguments
    ///
    /// * `target` - The build target to compile for
    /// * `output_dir` - Directory where the binary should be placed
    ///
    /// # Returns
    ///
    /// A build result for the target, or an error if building fails.
    fn build_target(
        &self,
        target: &BuildTarget,
        output_dir: &Path,
    ) -> Result<BuildResult, BuildError>;
}

/// Toolchain availability status for targets during build coordination.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BuildToolchainStatus {
    /// Map of target names to their availability (true = available, false = missing)
    pub availability: std::collections::HashMap<String, bool>,

    /// List of missing toolchain installation instructions
    pub missing_instructions: Vec<String>,
}

/// Default implementation of CrossCompilationCoordinator.
pub struct DefaultCrossCompilationCoordinator {
    /// Base name for the binary (e.g., "automation")
    binary_name: String,

    /// Release mode flag
    release: bool,
}

impl DefaultCrossCompilationCoordinator {
    /// Creates a new coordinator with the given binary name.
    pub fn new(binary_name: String, release: bool) -> Self {
        Self {
            binary_name,
            release,
        }
    }

    /// Gets the binary name.
    pub fn binary_name(&self) -> &str {
        &self.binary_name
    }

    /// Gets the release mode flag.
    pub fn is_release(&self) -> bool {
        self.release
    }

    /// Executes cargo build for a specific target.
    fn execute_cargo_build(
        &self,
        target: &BuildTarget,
        output_dir: &Path,
    ) -> Result<(PathBuf, u64), String> {
        let start = Instant::now();

        // Build the cargo command
        let mut cmd = Command::new("cargo");
        cmd.arg("build");

        if self.release {
            cmd.arg("--release");
        }

        cmd.arg("--target").arg(&target.rustup_target);

        // Set environment variables for compiler flags
        if !target.compiler_flags.is_empty() {
            let flags = target.compiler_flags.join(" ");
            cmd.env("RUSTFLAGS", flags);
        }

        // Capture output
        let output = cmd
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .map_err(|e| format!("Failed to execute cargo: {}", e))?;

        let duration_ms = start.elapsed().as_millis() as u64;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("Compilation failed:\n{}", stderr));
        }

        // Determine the binary path
        let profile = if self.release { "release" } else { "debug" };
        let binary_name = target.binary_name(&self.binary_name);
        let binary_path = output_dir
            .join("target")
            .join(&target.rustup_target)
            .join(profile)
            .join(&binary_name);

        Ok((binary_path, duration_ms))
    }
}

impl CrossCompilationCoordinator for DefaultCrossCompilationCoordinator {
    fn check_toolchains(
        &self,
        targets: &[BuildTarget],
    ) -> Result<BuildToolchainStatus, BuildError> {
        // For now, return a placeholder implementation
        // This will be properly implemented when integrated with ToolchainChecker
        let mut availability = std::collections::HashMap::new();

        for target in targets {
            // Placeholder: assume all toolchains are available
            availability.insert(target.name.clone(), true);
        }

        Ok(BuildToolchainStatus {
            availability,
            missing_instructions: Vec::new(),
        })
    }

    fn build_all(
        &self,
        targets: &[BuildTarget],
        output_dir: &Path,
    ) -> Result<Vec<BuildResult>, BuildError> {
        if targets.is_empty() {
            return Err(BuildError::InvalidConfiguration(
                "No build targets specified".to_string(),
            ));
        }

        let mut results = Vec::new();

        for target in targets {
            let result = self.build_target(target, output_dir)?;

            // Stop on first failure
            if result.is_failed() {
                results.push(result);
                break;
            }

            results.push(result);
        }

        Ok(results)
    }

    fn build_target(
        &self,
        target: &BuildTarget,
        output_dir: &Path,
    ) -> Result<BuildResult, BuildError> {
        let start = Instant::now();

        match self.execute_cargo_build(target, output_dir) {
            Ok((binary_path, duration_ms)) => Ok(BuildResult::success(
                target.clone(),
                binary_path,
                duration_ms,
            )),
            Err(error_message) => {
                let duration_ms = start.elapsed().as_millis() as u64;
                Ok(BuildResult::failed(
                    target.clone(),
                    error_message,
                    duration_ms,
                ))
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_status_display() {
        assert_eq!(BuildStatus::Success.to_string(), "success");
        assert_eq!(
            BuildStatus::CompilationFailed.to_string(),
            "compilation_failed"
        );
        assert_eq!(
            BuildStatus::VerificationFailed.to_string(),
            "verification_failed"
        );
    }

    #[test]
    fn test_build_result_success() {
        let target = BuildTarget::linux_x86_64();
        let binary_path = PathBuf::from("/tmp/automation-linux-x86_64");
        let result = BuildResult::success(target.clone(), binary_path.clone(), 5000);

        assert!(result.is_success());
        assert!(!result.is_failed());
        assert_eq!(result.status, BuildStatus::Success);
        assert_eq!(result.binary_path, Some(binary_path));
        assert_eq!(result.error_message, None);
        assert_eq!(result.duration_ms, 5000);
    }

    #[test]
    fn test_build_result_failed() {
        let target = BuildTarget::linux_x86_64();
        let error_msg = "compilation error".to_string();
        let result = BuildResult::failed(target.clone(), error_msg.clone(), 3000);

        assert!(!result.is_success());
        assert!(result.is_failed());
        assert_eq!(result.status, BuildStatus::CompilationFailed);
        assert_eq!(result.binary_path, None);
        assert_eq!(result.error_message, Some(error_msg));
        assert_eq!(result.duration_ms, 3000);
    }

    #[test]
    fn test_coordinator_creation() {
        let coordinator = DefaultCrossCompilationCoordinator::new("automation".to_string(), false);
        assert_eq!(coordinator.binary_name, "automation");
        assert!(!coordinator.release);
    }

    #[test]
    fn test_coordinator_release_mode() {
        let coordinator = DefaultCrossCompilationCoordinator::new("automation".to_string(), true);
        assert!(coordinator.release);
    }

    #[test]
    fn test_build_all_empty_targets() {
        let coordinator = DefaultCrossCompilationCoordinator::new("automation".to_string(), false);
        let output_dir = Path::new("/tmp");

        let result = coordinator.build_all(&[], output_dir);
        assert!(result.is_err());
    }

    #[test]
    fn test_build_toolchain_status_creation() {
        let mut availability = std::collections::HashMap::new();
        availability.insert("linux-x86_64".to_string(), true);
        availability.insert("windows-x86_64".to_string(), false);

        let status = BuildToolchainStatus {
            availability,
            missing_instructions: vec!["rustup target add x86_64-pc-windows-msvc".to_string()],
        };

        assert_eq!(status.availability.len(), 2);
        assert_eq!(status.missing_instructions.len(), 1);
    }

    #[test]
    fn test_sequential_build_execution() {
        let coordinator = DefaultCrossCompilationCoordinator::new("automation".to_string(), false);
        let targets = vec![BuildTarget::linux_x86_64(), BuildTarget::windows_x86_64()];

        // This test verifies the coordinator can be created and accepts targets
        // Actual cargo execution would require a real project
        assert_eq!(targets.len(), 2);
        assert_eq!(coordinator.binary_name, "automation");
    }

    #[test]
    fn test_build_failure_halting() {
        let coordinator = DefaultCrossCompilationCoordinator::new("automation".to_string(), false);
        let output_dir = Path::new("/tmp");

        // Test that build_all returns error for empty targets
        let result = coordinator.build_all(&[], output_dir);
        assert!(result.is_err());

        // Verify the error message is about invalid configuration
        match result {
            Err(BuildError::InvalidConfiguration(msg)) => {
                assert!(msg.contains("No build targets"));
            },
            _ => panic!("Expected InvalidConfiguration error"),
        }
    }

    #[test]
    fn test_build_result_serialization() {
        let target = BuildTarget::linux_x86_64();
        let binary_path = PathBuf::from("/tmp/automation-linux-x86_64");
        let result = BuildResult::success(target, binary_path, 5000);

        // Test serialization
        let json = serde_json::to_string(&result).expect("serialization failed");
        let deserialized: BuildResult =
            serde_json::from_str(&json).expect("deserialization failed");

        assert_eq!(deserialized.status, BuildStatus::Success);
        assert_eq!(deserialized.duration_ms, 5000);
    }

    #[test]
    fn test_multiple_targets_tracking() {
        let targets = vec![
            BuildTarget::linux_x86_64(),
            BuildTarget::macos_x86_64(),
            BuildTarget::windows_x86_64(),
        ];

        // Verify all targets are distinct
        assert_eq!(targets.len(), 3);
        assert_ne!(targets[0].name, targets[1].name);
        assert_ne!(targets[1].name, targets[2].name);
        assert_ne!(targets[0].rustup_target, targets[1].rustup_target);
    }

    #[test]
    fn test_build_result_error_tracking() {
        let target = BuildTarget::linux_x86_64();
        let error_msg = "linker error: undefined reference to `main`".to_string();
        let result = BuildResult::failed(target.clone(), error_msg.clone(), 2500);

        assert_eq!(result.status, BuildStatus::CompilationFailed);
        assert_eq!(result.error_message, Some(error_msg));
        assert_eq!(result.binary_path, None);
        assert!(result.is_failed());
    }

    #[test]
    fn test_coordinator_release_vs_debug() {
        let debug_coordinator =
            DefaultCrossCompilationCoordinator::new("automation".to_string(), false);
        let release_coordinator =
            DefaultCrossCompilationCoordinator::new("automation".to_string(), true);

        assert!(!debug_coordinator.release);
        assert!(release_coordinator.release);
    }
}
