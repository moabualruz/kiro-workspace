//! Build commands for cross-platform compilation
//!
//! This module provides CLI commands for managing cross-platform builds:
//! - `automation build --cross-platform` - Execute cross-platform builds
//! - `automation verify-builds` - Verify build artifacts
//! - `automation toolchain-status` - Check toolchain availability

use anyhow::{Context, Result};
use std::path::PathBuf;
use std::sync::Arc;

use crate::infrastructure::build::{
    artifact_manager::{ArtifactManager, DefaultArtifactManager},
    binary_verifier::{BinaryVerifier, DefaultBinaryVerifier},
    config_loader::{BuildConfigLoader, FileConfigLoader, MemoryConfigLoader},
    coordinator::{CrossCompilationCoordinator, DefaultCrossCompilationCoordinator},
    toolchain::{RustupToolchainChecker, ToolchainChecker},
    toolchain_status::{DefaultToolchainStatusReporter, ToolchainStatusReporter},
    verification_report::{DefaultVerificationReportGenerator, VerificationReportGenerator},
};
use crate::infrastructure::di::ServiceContainer;

/// Build command handler
pub struct BuildCommandHandler {
    container: Arc<ServiceContainer>,
}

impl BuildCommandHandler {
    /// Create a new build command handler
    pub fn new(container: Arc<ServiceContainer>) -> Self {
        Self { container }
    }

    /// Handle `automation build --cross-platform` command
    ///
    /// Executes cross-platform builds for all configured targets.
    /// Supports configuration file specification and provides progress output.
    ///
    /// # Arguments
    ///
    /// * `config_file` - Optional path to build configuration file
    /// * `output_dir` - Optional output directory for binaries
    /// * `verbose` - Enable verbose output
    ///
    /// # Returns
    ///
    /// Result indicating success or failure
    pub async fn handle_cross_platform_build(
        &self,
        config_file: Option<PathBuf>,
        output_dir: Option<PathBuf>,
        verbose: bool,
    ) -> Result<()> {
        if verbose {
            println!("Starting cross-platform build...");
        }

        // Load build configuration
        let config_loader: Box<dyn BuildConfigLoader> = if let Some(config_path) = config_file {
            Box::new(FileConfigLoader::new(config_path))
        } else {
            Box::new(MemoryConfigLoader::with_defaults())
        };
        let targets = config_loader
            .load_targets()
            .context("Failed to load build targets")?;

        if verbose {
            println!("Loaded {} build targets", targets.len());
            for target in &targets {
                println!("  - {}: {}", target.name, target.rustup_target);
            }
        }

        // Validate targets
        config_loader
            .validate_targets(&targets)
            .context("Failed to validate build targets")?;

        if verbose {
            println!("Build targets validated successfully");
        }

        // Check toolchains
        let toolchain_checker = RustupToolchainChecker::new();
        let toolchain_status = toolchain_checker
            .check_targets(&targets)
            .context("Failed to check toolchains")?;

        if verbose {
            println!("Toolchain status:");
            for (target_name, info) in &toolchain_status {
                let status = match info.status {
                    crate::infrastructure::build::toolchain::ToolchainStatus::Available => {
                        "✓ Available"
                    },
                    crate::infrastructure::build::toolchain::ToolchainStatus::Missing => {
                        "✗ Missing"
                    },
                };
                println!("  - {}: {}", target_name, status);
            }
        }

        // Report missing toolchains
        let missing_toolchains: Vec<_> = toolchain_status
            .iter()
            .filter(|(_, info)| {
                info.status == crate::infrastructure::build::toolchain::ToolchainStatus::Missing
            })
            .collect();

        if !missing_toolchains.is_empty() {
            eprintln!("Error: Some required toolchains are missing");
            for (_, info) in missing_toolchains {
                if let Some(instruction) = &info.installation_instruction {
                    eprintln!("  To install: {}", instruction);
                }
            }
            anyhow::bail!("Missing required toolchains");
        }

        // Execute builds
        let coordinator = DefaultCrossCompilationCoordinator::new("automation".to_string(), false);
        let output_path = output_dir
            .as_deref()
            .unwrap_or_else(|| std::path::Path::new("target/debug"));
        let build_results = coordinator
            .build_all(&targets, output_path)
            .context("Failed to execute builds")?;

        if verbose {
            println!("Build results:");
            for result in &build_results {
                let status = match result.status {
                    crate::infrastructure::build::coordinator::BuildStatus::Success => "✓ Success",
                    crate::infrastructure::build::coordinator::BuildStatus::CompilationFailed => {
                        "✗ Compilation Failed"
                    },
                    crate::infrastructure::build::coordinator::BuildStatus::VerificationFailed => {
                        "✗ Verification Failed"
                    },
                };
                println!(
                    "  - {}: {} ({} ms)",
                    result.target.name, status, result.duration_ms
                );
                if let Some(error) = &result.error_message {
                    println!("    Error: {}", error);
                }
            }
        }

        // Check for failures
        let failed_builds: Vec<_> = build_results
            .iter()
            .filter(|r| r.status != crate::infrastructure::build::coordinator::BuildStatus::Success)
            .collect();

        if !failed_builds.is_empty() {
            eprintln!("Error: {} build(s) failed", failed_builds.len());
            for result in failed_builds {
                eprintln!(
                    "  - {}: {}",
                    result.target.name,
                    result.error_message.as_deref().unwrap_or("Unknown error")
                );
            }
            anyhow::bail!("Build failed");
        }

        // Organize artifacts
        let artifact_manager = DefaultArtifactManager::new("automation".to_string());
        let output_path = output_dir
            .as_deref()
            .unwrap_or_else(|| std::path::Path::new("target/release"));
        artifact_manager
            .organize_artifacts(&build_results, output_path)
            .context("Failed to organize artifacts")?;

        if verbose {
            println!("Artifacts organized successfully");
        }

        println!("✓ Cross-platform build completed successfully");
        Ok(())
    }

    /// Handle `automation verify-builds` command
    ///
    /// Verifies that all produced binaries are correct and functional.
    /// Displays verification report with status for each binary.
    ///
    /// # Arguments
    ///
    /// * `output_dir` - Directory containing binaries to verify
    /// * `verbose` - Enable verbose output
    ///
    /// # Returns
    ///
    /// Result indicating success or failure
    pub async fn handle_verify_builds(
        &self,
        output_dir: Option<PathBuf>,
        verbose: bool,
    ) -> Result<()> {
        if verbose {
            println!("Starting binary verification...");
        }

        let output_dir = output_dir.unwrap_or_else(|| PathBuf::from("target/release"));

        // Load build configuration to get targets
        let config_loader: Box<dyn BuildConfigLoader> =
            Box::new(MemoryConfigLoader::with_defaults());
        let targets = config_loader
            .load_targets()
            .context("Failed to load build targets")?;

        // Verify binaries
        let verifier = DefaultBinaryVerifier::new();
        let mut verification_results = Vec::new();

        for target in &targets {
            let binary_path = output_dir.join(format!(
                "automation-{}{}",
                target.name, target.binary_suffix
            ));

            if verbose {
                println!("Verifying: {}", binary_path.display());
            }

            match verifier.verify_binary(&binary_path, target) {
                Ok(result) => {
                    if verbose {
                        println!("  ✓ Verification passed");
                    }
                    verification_results.push(result);
                },
                Err(e) => {
                    if verbose {
                        println!("  ✗ Verification failed: {}", e);
                    }
                    eprintln!("Error verifying {}: {}", target.name, e);
                },
            }
        }

        // Generate and display report
        let report_generator = DefaultVerificationReportGenerator::new();
        let report = report_generator
            .generate(Vec::new(), verification_results)
            .context("Failed to generate verification report")?;

        println!("\n=== Verification Report ===");
        println!("Timestamp: {}", report.timestamp);
        println!("Total targets: {}", report.summary.total_targets);
        println!("Successful: {}", report.summary.successful_builds);
        println!("Failed: {}", report.summary.failed_builds);

        if report.summary.failed_builds > 0 {
            println!("\nFailed verifications:");
            for result in &report.verification_results {
                if !result.errors.is_empty() {
                    println!("  - {}", result.target_name);
                    for error in &result.errors {
                        println!("    • {}", error);
                    }
                }
            }
            anyhow::bail!("Verification failed");
        }

        println!("\n✓ All binaries verified successfully");
        Ok(())
    }

    /// Handle `automation toolchain-status` command
    ///
    /// Displays the status of required toolchains.
    /// Shows which toolchains are available and which are missing.
    ///
    /// # Arguments
    ///
    /// * `verbose` - Enable verbose output
    ///
    /// # Returns
    ///
    /// Result indicating success or failure
    pub async fn handle_toolchain_status(&self, verbose: bool) -> Result<()> {
        if verbose {
            println!("Checking toolchain status...");
        }

        // Load build configuration
        let config_loader: Box<dyn BuildConfigLoader> =
            Box::new(MemoryConfigLoader::with_defaults());
        let targets = config_loader
            .load_targets()
            .context("Failed to load build targets")?;

        // Check toolchains
        let toolchain_checker = RustupToolchainChecker::new();

        // Generate status report
        let status_reporter = DefaultToolchainStatusReporter::new(toolchain_checker);
        let report = status_reporter
            .generate_report(&targets)
            .map_err(|e| anyhow::anyhow!("Failed to generate toolchain status report: {}", e))?;

        println!("{}", report.detailed_report());

        if report.missing_count > 0 {
            println!("\nTo install missing toolchains, run:");
            for instruction in &report.installation_instructions {
                println!("  {}", instruction);
            }
            anyhow::bail!("Some toolchains are missing");
        }

        println!("\n✓ All required toolchains are available");
        Ok(())
    }
}
