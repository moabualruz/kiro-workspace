//! Verification report generation for cross-platform builds.
//!
//! This module provides functionality to generate comprehensive verification reports
//! documenting the status of all built binaries, including file integrity checks
//! and functionality test results.

use crate::infrastructure::build::binary_verifier::BinaryVerificationResult;
use crate::infrastructure::build::coordinator::BuildResult;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use thiserror::Error;

/// Errors that can occur during verification report generation.
#[derive(Debug, Error)]
#[allow(clippy::enum_variant_names)]
pub enum VerificationReportError {
    /// Failed to serialize report to JSON
    #[error("Failed to serialize report to JSON: {0}")]
    SerializationError(String),

    /// Failed to write report to file
    #[error("Failed to write report to file: {0}")]
    WriteError(String),

    /// Failed to create output directory
    #[error("Failed to create output directory: {0}")]
    DirectoryError(String),

    /// IO error
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

/// Summary statistics for a verification report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationSummary {
    /// Total number of targets built
    pub total_targets: usize,

    /// Number of successful builds
    pub successful_builds: usize,

    /// Number of failed builds
    pub failed_builds: usize,

    /// Number of binaries that passed verification
    pub verified_binaries: usize,

    /// Number of binaries that failed verification
    pub failed_verifications: usize,

    /// Overall success status (true if all builds and verifications passed)
    pub overall_success: bool,
}

impl VerificationSummary {
    /// Creates a new verification summary.
    pub fn new() -> Self {
        Self {
            total_targets: 0,
            successful_builds: 0,
            failed_builds: 0,
            verified_binaries: 0,
            failed_verifications: 0,
            overall_success: false,
        }
    }

    /// Calculates summary statistics from build and verification results.
    pub fn from_results(
        build_results: &[BuildResult],
        verification_results: &[BinaryVerificationResult],
    ) -> Self {
        // A target counts once whether it appears in the build results, the verification
        // results, or both; a target with no successful build counts as a failed build
        let total_targets = build_results
            .iter()
            .map(|r| r.target.name.as_str())
            .chain(verification_results.iter().map(|r| r.target_name.as_str()))
            .collect::<std::collections::HashSet<_>>()
            .len();
        let successful_builds = build_results.iter().filter(|r| r.is_success()).count();
        let failed_builds = total_targets.saturating_sub(successful_builds);

        let verified_binaries = verification_results.iter().filter(|r| r.verified).count();
        let failed_verifications = verification_results.len() - verified_binaries;

        let overall_success = failed_builds == 0 && failed_verifications == 0;

        Self {
            total_targets,
            successful_builds,
            failed_builds,
            verified_binaries,
            failed_verifications,
            overall_success,
        }
    }
}

impl Default for VerificationSummary {
    fn default() -> Self {
        Self::new()
    }
}

/// Comprehensive verification report for cross-platform builds.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationReport {
    /// Timestamp when the report was generated
    pub timestamp: DateTime<Utc>,

    /// Summary statistics
    pub summary: VerificationSummary,

    /// Build results for each target
    pub build_results: Vec<BuildResult>,

    /// Verification results for each binary
    pub verification_results: Vec<BinaryVerificationResult>,
}

impl VerificationReport {
    /// Creates a new verification report.
    pub fn new(
        build_results: Vec<BuildResult>,
        verification_results: Vec<BinaryVerificationResult>,
    ) -> Self {
        let summary = VerificationSummary::from_results(&build_results, &verification_results);

        Self {
            timestamp: Utc::now(),
            summary,
            build_results,
            verification_results,
        }
    }

    /// Generates a human-readable text representation of the report.
    pub fn to_human_readable(&self) -> String {
        let mut output = String::new();

        output.push_str(&format!(
            "Verification Report - {}\n",
            self.timestamp.format("%Y-%m-%d %H:%M:%S UTC")
        ));
        output.push_str(&"=".repeat(80));
        output.push('\n');

        // Summary section
        output.push_str("\nSummary\n");
        output.push_str(&"-".repeat(80));
        output.push('\n');
        output.push_str(&format!(
            "Overall Status: {}\n",
            if self.summary.overall_success {
                "✓ SUCCESS"
            } else {
                "✗ FAILED"
            }
        ));
        output.push_str(&format!("Total Targets: {}\n", self.summary.total_targets));
        output.push_str(&format!(
            "Successful Builds: {}/{}\n",
            self.summary.successful_builds, self.summary.total_targets
        ));
        output.push_str(&format!("Failed Builds: {}\n", self.summary.failed_builds));
        output.push_str(&format!(
            "Verified Binaries: {}/{}\n",
            self.summary.verified_binaries,
            self.verification_results.len()
        ));
        output.push_str(&format!(
            "Failed Verifications: {}\n",
            self.summary.failed_verifications
        ));

        // Build results section
        if !self.build_results.is_empty() {
            output.push_str("\nBuild Results\n");
            output.push_str(&"-".repeat(80));
            output.push('\n');

            for result in &self.build_results {
                output.push_str(&format!("Target: {}\n", result.target.name));
                output.push_str(&format!("  Status: {}\n", result.status));
                output.push_str(&format!("  Duration: {}ms\n", result.duration_ms));

                if let Some(binary_path) = &result.binary_path {
                    output.push_str(&format!("  Binary: {}\n", binary_path.display()));
                }

                if let Some(error) = &result.error_message {
                    output.push_str(&format!("  Error: {}\n", error));
                }
            }
        }

        // Verification results section
        if !self.verification_results.is_empty() {
            output.push_str("\nVerification Results\n");
            output.push_str(&"-".repeat(80));
            output.push('\n');

            for result in &self.verification_results {
                output.push_str(&format!("Target: {}\n", result.target_name));
                output.push_str(&format!(
                    "  Status: {}\n",
                    if result.verified {
                        "✓ VERIFIED"
                    } else {
                        "✗ FAILED"
                    }
                ));
                output.push_str(&format!("  Binary Exists: {}\n", result.binary_exists));
                output.push_str(&format!("  Binary Size: {} bytes\n", result.binary_size));
                output.push_str(&format!(
                    "  Version Test: {}\n",
                    if result.version_test_passed {
                        "✓ PASSED"
                    } else {
                        "✗ FAILED"
                    }
                ));
                output.push_str(&format!(
                    "  Help Test: {}\n",
                    if result.help_test_passed {
                        "✓ PASSED"
                    } else {
                        "✗ FAILED"
                    }
                ));

                if !result.errors.is_empty() {
                    output.push_str("  Errors:\n");
                    for error in &result.errors {
                        output.push_str(&format!("    - {}\n", error));
                    }
                }
            }
        }

        output.push_str(&"=".repeat(80));
        output.push('\n');

        output
    }
}

/// Trait for generating and persisting verification reports.
pub trait VerificationReportGenerator {
    /// Generates a verification report from build and verification results.
    ///
    /// # Arguments
    ///
    /// * `build_results` - Results from building for each target
    /// * `verification_results` - Results from verifying each binary
    ///
    /// # Returns
    ///
    /// A verification report, or an error if generation fails.
    fn generate(
        &self,
        build_results: Vec<BuildResult>,
        verification_results: Vec<BinaryVerificationResult>,
    ) -> Result<VerificationReport, VerificationReportError>;

    /// Saves a verification report to a JSON file.
    ///
    /// # Arguments
    ///
    /// * `report` - The report to save
    /// * `output_path` - Path where the report should be saved
    ///
    /// # Returns
    ///
    /// Ok if successful, or an error if saving fails.
    fn save_json(
        &self,
        report: &VerificationReport,
        output_path: &Path,
    ) -> Result<(), VerificationReportError>;

    /// Saves a verification report to a human-readable text file.
    ///
    /// # Arguments
    ///
    /// * `report` - The report to save
    /// * `output_path` - Path where the report should be saved
    ///
    /// # Returns
    ///
    /// Ok if successful, or an error if saving fails.
    fn save_text(
        &self,
        report: &VerificationReport,
        output_path: &Path,
    ) -> Result<(), VerificationReportError>;
}

/// Default implementation of VerificationReportGenerator.
pub struct DefaultVerificationReportGenerator;

impl DefaultVerificationReportGenerator {
    /// Creates a new verification report generator.
    pub fn new() -> Self {
        Self
    }
}

impl Default for DefaultVerificationReportGenerator {
    fn default() -> Self {
        Self::new()
    }
}

impl VerificationReportGenerator for DefaultVerificationReportGenerator {
    fn generate(
        &self,
        build_results: Vec<BuildResult>,
        verification_results: Vec<BinaryVerificationResult>,
    ) -> Result<VerificationReport, VerificationReportError> {
        Ok(VerificationReport::new(build_results, verification_results))
    }

    fn save_json(
        &self,
        report: &VerificationReport,
        output_path: &Path,
    ) -> Result<(), VerificationReportError> {
        // Ensure parent directory exists
        if let Some(parent) = output_path.parent() {
            fs::create_dir_all(parent).map_err(|e| {
                VerificationReportError::DirectoryError(format!(
                    "Failed to create directory {}: {}",
                    parent.display(),
                    e
                ))
            })?;
        }

        // Serialize to JSON
        let json = serde_json::to_string_pretty(report).map_err(|e| {
            VerificationReportError::SerializationError(format!(
                "Failed to serialize report: {}",
                e
            ))
        })?;

        // Write to file
        fs::write(output_path, json).map_err(|e| {
            VerificationReportError::WriteError(format!(
                "Failed to write report to {}: {}",
                output_path.display(),
                e
            ))
        })?;

        Ok(())
    }

    fn save_text(
        &self,
        report: &VerificationReport,
        output_path: &Path,
    ) -> Result<(), VerificationReportError> {
        // Ensure parent directory exists
        if let Some(parent) = output_path.parent() {
            fs::create_dir_all(parent).map_err(|e| {
                VerificationReportError::DirectoryError(format!(
                    "Failed to create directory {}: {}",
                    parent.display(),
                    e
                ))
            })?;
        }

        // Generate human-readable text
        let text = report.to_human_readable();

        // Write to file
        fs::write(output_path, text).map_err(|e| {
            VerificationReportError::WriteError(format!(
                "Failed to write report to {}: {}",
                output_path.display(),
                e
            ))
        })?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::build::cross_platform::{
        Architecture, BuildTarget, OperatingSystem,
    };

    fn create_test_build_result(target_name: &str, success: bool) -> BuildResult {
        let target = BuildTarget {
            name: target_name.to_string(),
            rustup_target: format!("{}-unknown-linux-gnu", target_name),
            os: OperatingSystem::Linux,
            arch: Architecture::X86_64,
            binary_suffix: String::new(),
            compiler_flags: Vec::new(),
        };

        if success {
            BuildResult::success(target, "/path/to/binary".into(), 1000)
        } else {
            BuildResult::failed(target, "Compilation failed".to_string(), 500)
        }
    }

    fn create_test_verification_result(
        target_name: &str,
        verified: bool,
    ) -> BinaryVerificationResult {
        let mut result = BinaryVerificationResult::new(target_name.to_string());
        result.binary_exists = verified;
        result.binary_size = if verified { 1024 } else { 0 };
        result.version_test_passed = verified;
        result.help_test_passed = verified;
        result.verified = verified;
        result
    }

    #[test]
    fn test_verification_summary_creation() {
        let summary = VerificationSummary::new();
        assert_eq!(summary.total_targets, 0);
        assert_eq!(summary.successful_builds, 0);
        assert_eq!(summary.failed_builds, 0);
        assert_eq!(summary.verified_binaries, 0);
        assert_eq!(summary.failed_verifications, 0);
        assert!(!summary.overall_success);
    }

    #[test]
    fn test_verification_summary_from_results_all_success() {
        let build_results = vec![
            create_test_build_result("linux-x86_64", true),
            create_test_build_result("macos-x86_64", true),
        ];
        let verification_results = vec![
            create_test_verification_result("linux-x86_64", true),
            create_test_verification_result("macos-x86_64", true),
        ];

        let summary = VerificationSummary::from_results(&build_results, &verification_results);
        assert_eq!(summary.total_targets, 2);
        assert_eq!(summary.successful_builds, 2);
        assert_eq!(summary.failed_builds, 0);
        assert_eq!(summary.verified_binaries, 2);
        assert_eq!(summary.failed_verifications, 0);
        assert!(summary.overall_success);
    }

    #[test]
    fn test_verification_summary_from_results_with_failures() {
        let build_results = vec![
            create_test_build_result("linux-x86_64", true),
            create_test_build_result("macos-x86_64", false),
        ];
        let verification_results = vec![
            create_test_verification_result("linux-x86_64", true),
            create_test_verification_result("macos-x86_64", false),
        ];

        let summary = VerificationSummary::from_results(&build_results, &verification_results);
        assert_eq!(summary.total_targets, 2);
        assert_eq!(summary.successful_builds, 1);
        assert_eq!(summary.failed_builds, 1);
        assert_eq!(summary.verified_binaries, 1);
        assert_eq!(summary.failed_verifications, 1);
        assert!(!summary.overall_success);
    }

    #[test]
    fn test_verification_report_creation() {
        let build_results = vec![create_test_build_result("linux-x86_64", true)];
        let verification_results = vec![create_test_verification_result("linux-x86_64", true)];

        let report = VerificationReport::new(build_results, verification_results);
        assert_eq!(report.summary.total_targets, 1);
        assert_eq!(report.summary.successful_builds, 1);
        assert!(report.summary.overall_success);
    }

    #[test]
    fn test_verification_report_to_human_readable() {
        let build_results = vec![create_test_build_result("linux-x86_64", true)];
        let verification_results = vec![create_test_verification_result("linux-x86_64", true)];

        let report = VerificationReport::new(build_results, verification_results);
        let text = report.to_human_readable();

        assert!(text.contains("Verification Report"));
        assert!(text.contains("Overall Status"));
        assert!(text.contains("Build Results"));
        assert!(text.contains("Verification Results"));
        assert!(text.contains("linux-x86_64"));
    }

    #[test]
    fn test_verification_report_serialization() {
        let build_results = vec![create_test_build_result("linux-x86_64", true)];
        let verification_results = vec![create_test_verification_result("linux-x86_64", true)];

        let report = VerificationReport::new(build_results, verification_results);
        let json = serde_json::to_string(&report).expect("serialization failed");
        let deserialized: VerificationReport =
            serde_json::from_str(&json).expect("deserialization failed");

        assert_eq!(deserialized.summary.total_targets, 1);
        assert_eq!(deserialized.summary.successful_builds, 1);
        assert!(deserialized.summary.overall_success);
    }

    #[test]
    fn test_default_verification_report_generator_creation() {
        let generator = DefaultVerificationReportGenerator::new();
        let _generator2 = DefaultVerificationReportGenerator;
        let _ = generator;
    }

    #[test]
    fn test_verification_report_generator_generate() {
        let generator = DefaultVerificationReportGenerator::new();
        let build_results = vec![create_test_build_result("linux-x86_64", true)];
        let verification_results = vec![create_test_verification_result("linux-x86_64", true)];

        let report = generator
            .generate(build_results, verification_results)
            .expect("generation failed");

        assert_eq!(report.summary.total_targets, 1);
        assert!(report.summary.overall_success);
    }

    #[test]
    fn test_verification_report_generator_save_json() {
        use tempfile::TempDir;

        let generator = DefaultVerificationReportGenerator::new();
        let build_results = vec![create_test_build_result("linux-x86_64", true)];
        let verification_results = vec![create_test_verification_result("linux-x86_64", true)];

        let report = generator
            .generate(build_results, verification_results)
            .expect("generation failed");

        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let output_path = temp_dir.path().join("report.json");

        generator
            .save_json(&report, &output_path)
            .expect("save failed");

        assert!(output_path.exists());
        let content = fs::read_to_string(&output_path).expect("read failed");
        assert!(content.contains("\"summary\""));
        assert!(content.contains("\"build_results\""));
    }

    #[test]
    fn test_verification_report_generator_save_text() {
        use tempfile::TempDir;

        let generator = DefaultVerificationReportGenerator::new();
        let build_results = vec![create_test_build_result("linux-x86_64", true)];
        let verification_results = vec![create_test_verification_result("linux-x86_64", true)];

        let report = generator
            .generate(build_results, verification_results)
            .expect("generation failed");

        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let output_path = temp_dir.path().join("report.txt");

        generator
            .save_text(&report, &output_path)
            .expect("save failed");

        assert!(output_path.exists());
        let content = fs::read_to_string(&output_path).expect("read failed");
        assert!(content.contains("Verification Report"));
        assert!(content.contains("Summary"));
    }
}
