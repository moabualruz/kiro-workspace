//! Configuration verification through test compilation.
//!
//! This module provides utilities for verifying that build environment configurations
//! are correct by attempting to compile a minimal test binary for each target.

use crate::infrastructure::build::cross_platform::BuildTarget;
use crate::infrastructure::build::environment_config::BuildEnvironment;
use std::process::Command;
use thiserror::Error;

/// Errors that can occur during configuration verification.
#[derive(Debug, Error)]
pub enum VerificationError {
    /// Test compilation failed
    #[error("Test compilation failed for {target}: {reason}")]
    CompilationFailed { target: String, reason: String },

    /// Failed to execute cargo command
    #[error("Failed to execute cargo: {0}")]
    CargoExecutionError(String),

    /// Invalid environment configuration
    #[error("Invalid environment configuration: {0}")]
    InvalidEnvironment(String),
}

/// Result of configuration verification.
#[derive(Debug, Clone)]
pub struct VerificationResult {
    /// The target that was verified
    pub target: String,

    /// Whether verification succeeded
    pub success: bool,

    /// Error message if verification failed
    pub error_message: Option<String>,

    /// Duration of verification in milliseconds
    pub duration_ms: u64,
}

impl VerificationResult {
    /// Creates a successful verification result.
    pub fn success(target: String, duration_ms: u64) -> Self {
        Self {
            target,
            success: true,
            error_message: None,
            duration_ms,
        }
    }

    /// Creates a failed verification result.
    pub fn failure(target: String, error_message: String, duration_ms: u64) -> Self {
        Self {
            target,
            success: false,
            error_message: Some(error_message),
            duration_ms,
        }
    }
}

/// Trait for verifying build environment configurations.
pub trait ConfigurationVerifier {
    /// Verifies a build environment configuration by attempting test compilation.
    ///
    /// # Arguments
    ///
    /// * `env` - The build environment to verify
    ///
    /// # Returns
    ///
    /// A `VerificationResult` indicating success or failure.
    fn verify(&self, env: &BuildEnvironment) -> VerificationResult;

    /// Verifies multiple build environments.
    ///
    /// # Arguments
    ///
    /// * `envs` - The build environments to verify
    ///
    /// # Returns
    ///
    /// A vector of verification results.
    fn verify_all(&self, envs: &[BuildEnvironment]) -> Vec<VerificationResult> {
        envs.iter().map(|env| self.verify(env)).collect()
    }
}

/// Default implementation of ConfigurationVerifier using cargo.
pub struct CargoConfigurationVerifier;

impl CargoConfigurationVerifier {
    /// Creates a new cargo-based configuration verifier.
    pub fn new() -> Self {
        Self
    }

    /// Executes a test compilation for a specific target.
    fn test_compile(&self, target: &BuildTarget) -> Result<(), String> {
        let start = std::time::Instant::now();

        // Create a minimal test command that checks if the target can be compiled
        // We use `cargo check` with the target to verify the configuration without full compilation
        let output = Command::new("cargo")
            .args(["check", "--target", &target.rustup_target])
            .output()
            .map_err(|e| format!("Failed to execute cargo: {}", e))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stdout = String::from_utf8_lossy(&output.stdout);

            // Extract meaningful error message
            let error_msg = if !stderr.is_empty() {
                stderr.lines().take(5).collect::<Vec<_>>().join("\n")
            } else {
                stdout.lines().take(5).collect::<Vec<_>>().join("\n")
            };

            return Err(format!(
                "Compilation check failed (took {}ms): {}",
                start.elapsed().as_millis(),
                error_msg
            ));
        }

        Ok(())
    }
}

impl Default for CargoConfigurationVerifier {
    fn default() -> Self {
        Self::new()
    }
}

impl ConfigurationVerifier for CargoConfigurationVerifier {
    fn verify(&self, env: &BuildEnvironment) -> VerificationResult {
        let start = std::time::Instant::now();
        let target_name = env.target.name.clone();

        match self.test_compile(&env.target) {
            Ok(()) => VerificationResult::success(target_name, start.elapsed().as_millis() as u64),
            Err(e) => {
                VerificationResult::failure(target_name, e, start.elapsed().as_millis() as u64)
            },
        }
    }
}

/// Mock configuration verifier for testing.
#[cfg(test)]
pub struct MockConfigurationVerifier {
    should_succeed: bool,
}

#[cfg(test)]
impl MockConfigurationVerifier {
    /// Creates a new mock verifier that always succeeds.
    pub fn success() -> Self {
        Self {
            should_succeed: true,
        }
    }

    /// Creates a new mock verifier that always fails.
    pub fn failure() -> Self {
        Self {
            should_succeed: false,
        }
    }
}

#[cfg(test)]
impl ConfigurationVerifier for MockConfigurationVerifier {
    fn verify(&self, env: &BuildEnvironment) -> VerificationResult {
        if self.should_succeed {
            VerificationResult::success(env.target.name.clone(), 100)
        } else {
            VerificationResult::failure(
                env.target.name.clone(),
                "Mock verification failure".to_string(),
                100,
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::build::cross_platform::BuildTarget;
    use crate::infrastructure::build::environment_config::{
        BuildEnvironment, BuildEnvironmentConfigurator, DefaultBuildEnvironmentConfigurator,
    };

    #[test]
    fn test_verification_result_success() {
        let result = VerificationResult::success("linux-x86_64".to_string(), 100);

        assert!(result.success);
        assert_eq!(result.target, "linux-x86_64");
        assert_eq!(result.error_message, None);
        assert_eq!(result.duration_ms, 100);
    }

    #[test]
    fn test_verification_result_failure() {
        let result = VerificationResult::failure(
            "windows-x86_64".to_string(),
            "Compilation failed".to_string(),
            200,
        );

        assert!(!result.success);
        assert_eq!(result.target, "windows-x86_64");
        assert_eq!(result.error_message, Some("Compilation failed".to_string()));
        assert_eq!(result.duration_ms, 200);
    }

    #[test]
    fn test_mock_verifier_success() {
        let verifier = MockConfigurationVerifier::success();
        let configurator = DefaultBuildEnvironmentConfigurator::new();
        let target = BuildTarget::linux_x86_64();
        let env = configurator
            .configure(&target)
            .expect("Configuration failed");

        let result = verifier.verify(&env);

        assert!(result.success);
        assert_eq!(result.error_message, None);
    }

    #[test]
    fn test_mock_verifier_failure() {
        let verifier = MockConfigurationVerifier::failure();
        let configurator = DefaultBuildEnvironmentConfigurator::new();
        let target = BuildTarget::linux_x86_64();
        let env = configurator
            .configure(&target)
            .expect("Configuration failed");

        let result = verifier.verify(&env);

        assert!(!result.success);
        assert!(result.error_message.is_some());
    }

    #[test]
    fn test_verify_all() {
        let verifier = MockConfigurationVerifier::success();
        let configurator = DefaultBuildEnvironmentConfigurator::new();
        let targets = vec![BuildTarget::linux_x86_64(), BuildTarget::macos_x86_64()];
        let envs = configurator
            .configure_all(&targets)
            .expect("Configuration failed");

        let results = verifier.verify_all(&envs);

        assert_eq!(results.len(), 2);
        assert!(results.iter().all(|r| r.success));
    }

    #[test]
    fn test_verify_all_with_failures() {
        let verifier = MockConfigurationVerifier::failure();
        let configurator = DefaultBuildEnvironmentConfigurator::new();
        let targets = vec![BuildTarget::linux_x86_64(), BuildTarget::macos_x86_64()];
        let envs = configurator
            .configure_all(&targets)
            .expect("Configuration failed");

        let results = verifier.verify_all(&envs);

        assert_eq!(results.len(), 2);
        assert!(results.iter().all(|r| !r.success));
    }
}
