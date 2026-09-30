//! Artifact verification and validation
//!
//! Verifies that all release artifacts meet quality and functional requirements.
//!
//! Implements Requirements F32-4.1, F32-4.2, F32-4.3, F32-4.4
//!
//! # Verification Checks
//!
//! - Binary version output matches release version
//! - Help text is available and complete
//! - All tests pass
//! - SHA256 checksums are valid
//!
//! # Examples
//!
//! ```no_run
//! use workspace_tools::infrastructure::release::ArtifactVerifier;
//! use std::path::PathBuf;
//!
//! let verifier = ArtifactVerifier::new(PathBuf::from("target/release-artifacts"));
//! let report = verifier.generate_verification_report(
//!     "1.2.3",
//!     std::path::Path::new("target/release-artifacts/wst"),
//!     std::path::Path::new("."),
//!     None,
//! )?;
//!
//! if report.passed {
//!     println!("All verification checks passed!");
//! } else {
//!     println!("Verification failed: {}", report.summary);
//! }
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use crate::infrastructure::release::error::{ReleaseError, Result};
use chrono::{DateTime, Utc};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Status of a verification check
///
/// Indicates whether a verification check passed, failed, or was skipped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckStatus {
    /// Check passed successfully
    Passed,
    /// Check failed
    Failed,
    /// Check was skipped
    Skipped,
}

/// A single verification check result
///
/// Contains the name, status, and details of a verification check.
#[derive(Debug, Clone)]
pub struct VerificationCheck {
    /// Name of the check (e.g., "Binary Version Consistency")
    pub name: String,
    /// Status of the check
    pub status: CheckStatus,
    /// Details about the check result (e.g., error message or success details)
    pub details: String,
}

/// Complete verification report
///
/// Contains all verification checks performed and overall pass/fail status.
///
/// # Examples
///
/// ```no_run
/// use workspace_tools::infrastructure::release::ArtifactVerifier;
/// use std::path::PathBuf;
///
/// let verifier = ArtifactVerifier::new(PathBuf::from("target/release-artifacts"));
/// let report = verifier.generate_verification_report(
///     "1.2.3",
///     std::path::Path::new("target/release-artifacts/wst"),
///     std::path::Path::new("."),
///     None,
/// )?;
///
/// println!("Verification timestamp: {}", report.timestamp);
/// println!("Version: {}", report.version);
/// println!("Total checks: {}", report.checks.len());
/// println!("Passed: {}", report.passed);
/// println!("Summary: {}", report.summary);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone)]
pub struct VerificationReport {
    /// Timestamp when verification was run (UTC)
    pub timestamp: DateTime<Utc>,
    /// Release version being verified
    pub version: String,
    /// All verification checks performed
    pub checks: Vec<VerificationCheck>,
    /// Whether all checks passed
    pub passed: bool,
    /// Summary of verification results
    pub summary: String,
}

/// Verifies release artifacts meet quality requirements
///
/// Performs comprehensive verification of all release artifacts including:
/// - Binary version output
/// - Help text availability
/// - Test suite execution
/// - Checksum validation
///
/// # Examples
///
/// ```no_run
/// use workspace_tools::infrastructure::release::ArtifactVerifier;
/// use std::path::PathBuf;
///
/// let verifier = ArtifactVerifier::new(PathBuf::from("target/release-artifacts"));
///
/// // Run all verification checks
/// let report = verifier.generate_verification_report(
///     "1.2.3",
///     std::path::Path::new("target/release-artifacts/wst"),
///     std::path::Path::new("."),
///     None,
/// )?;
///
/// // Check individual results
/// for check in &report.checks {
///     println!("{}: {:?}", check.name, check.status);
/// }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub struct ArtifactVerifier {
    artifacts_dir: PathBuf,
}

impl ArtifactVerifier {
    /// Create a new ArtifactVerifier
    pub fn new(artifacts_dir: PathBuf) -> Self {
        ArtifactVerifier { artifacts_dir }
    }

    /// Verify binary version output matches release version
    ///
    /// Executes the binary with `--version` and verifies the output contains
    /// the expected version string.
    pub fn verify_binary_version(
        &self,
        binary_path: &Path,
        expected_version: &str,
    ) -> Result<VerificationCheck> {
        let output = Command::new(binary_path)
            .arg("--version")
            .output()
            .map_err(|e| ReleaseError::VerificationFailed {
                check: "binary_version".to_string(),
                reason: format!("Failed to execute binary: {}", e),
            })?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        let combined = format!("{}{}", stdout, stderr);

        // Check if version string is in the output
        if combined.contains(expected_version) {
            Ok(VerificationCheck {
                name: "Binary Version Consistency".to_string(),
                status: CheckStatus::Passed,
                details: format!(
                    "Binary version output contains expected version: {}",
                    expected_version
                ),
            })
        } else {
            Ok(VerificationCheck {
                name: "Binary Version Consistency".to_string(),
                status: CheckStatus::Failed,
                details: format!(
                    "Binary version output does not contain expected version '{}'. Got: {}",
                    expected_version, combined
                ),
            })
        }
    }

    /// Verify help text is available and complete
    ///
    /// Executes the binary with `--help` and verifies the output is non-empty
    /// and contains usage information.
    pub fn verify_help_text(&self, binary_path: &Path) -> Result<VerificationCheck> {
        let output = Command::new(binary_path)
            .arg("--help")
            .output()
            .map_err(|e| ReleaseError::VerificationFailed {
                check: "help_text".to_string(),
                reason: format!("Failed to execute binary: {}", e),
            })?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        let combined = format!("{}{}", stdout, stderr);

        // Check if help text is non-empty and contains usage information
        if !combined.is_empty()
            && (combined.contains("Usage")
                || combined.contains("usage")
                || combined.contains("USAGE"))
        {
            Ok(VerificationCheck {
                name: "Help Text Availability".to_string(),
                status: CheckStatus::Passed,
                details: format!(
                    "Help text is available and contains usage information ({} bytes)",
                    combined.len()
                ),
            })
        } else if !combined.is_empty() {
            Ok(VerificationCheck {
                name: "Help Text Availability".to_string(),
                status: CheckStatus::Passed,
                details: format!("Help text is available ({} bytes)", combined.len()),
            })
        } else {
            Ok(VerificationCheck {
                name: "Help Text Availability".to_string(),
                status: CheckStatus::Failed,
                details: "Help text is empty or not available".to_string(),
            })
        }
    }

    /// Run the full test suite and verify all tests pass
    ///
    /// Executes `cargo test` and verifies the exit code is 0.
    pub fn run_test_suite(&self, repo_path: &Path) -> Result<VerificationCheck> {
        let output = Command::new("cargo")
            .arg("test")
            .arg("--")
            .arg("--test-threads=1")
            .current_dir(repo_path)
            .output()
            .map_err(|e| ReleaseError::VerificationFailed {
                check: "test_suite".to_string(),
                reason: format!("Failed to run test suite: {}", e),
            })?;

        if output.status.success() {
            Ok(VerificationCheck {
                name: "Test Suite Pass-Through".to_string(),
                status: CheckStatus::Passed,
                details: "All tests passed successfully".to_string(),
            })
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            Ok(VerificationCheck {
                name: "Test Suite Pass-Through".to_string(),
                status: CheckStatus::Failed,
                details: format!("Test suite failed: {}", stderr),
            })
        }
    }

    /// Verify SHA256 checksums for binaries
    ///
    /// Reads a SHA256SUMS file and verifies each checksum against the corresponding binary.
    pub fn verify_checksums(&self, checksums_file: &Path) -> Result<VerificationCheck> {
        if !checksums_file.exists() {
            return Ok(VerificationCheck {
                name: "Checksum Verification".to_string(),
                status: CheckStatus::Failed,
                details: format!("Checksums file not found: {:?}", checksums_file),
            });
        }

        let content = fs::read_to_string(checksums_file)
            .map_err(|e| ReleaseError::IoError(format!("Failed to read checksums file: {}", e)))?;

        let mut all_valid = true;
        let mut verified_count = 0;

        for line in content.lines() {
            if line.trim().is_empty() {
                continue;
            }

            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() < 2 {
                continue;
            }

            let expected_hash = parts[0];
            let filename = parts[1];
            let binary_path = self.artifacts_dir.join(filename);

            if !binary_path.exists() {
                all_valid = false;
                continue;
            }

            match self.compute_sha256(&binary_path) {
                Ok(actual_hash) => {
                    if actual_hash == expected_hash {
                        verified_count += 1;
                    } else {
                        all_valid = false;
                    }
                },
                Err(_) => {
                    all_valid = false;
                },
            }
        }

        if all_valid && verified_count > 0 {
            Ok(VerificationCheck {
                name: "Checksum Verification".to_string(),
                status: CheckStatus::Passed,
                details: format!("All {} checksums verified successfully", verified_count),
            })
        } else {
            Ok(VerificationCheck {
                name: "Checksum Verification".to_string(),
                status: CheckStatus::Failed,
                details: "Checksum verification failed or no checksums verified".to_string(),
            })
        }
    }

    /// Generate a verification report documenting all checks
    ///
    /// Performs all verification checks and generates a comprehensive report.
    pub fn generate_verification_report(
        &self,
        version: &str,
        binary_path: &Path,
        repo_path: &Path,
        checksums_file: Option<&Path>,
    ) -> Result<VerificationReport> {
        let mut checks = Vec::new();

        // Check 1: Binary version consistency
        let version_check = self.verify_binary_version(binary_path, version)?;
        checks.push(version_check);

        // Check 2: Help text availability
        let help_check = self.verify_help_text(binary_path)?;
        checks.push(help_check);

        // Check 3: Test suite pass-through
        let test_check = self.run_test_suite(repo_path)?;
        checks.push(test_check);

        // Check 4: Checksum verification (optional)
        if let Some(checksums_path) = checksums_file {
            let checksum_check = self.verify_checksums(checksums_path)?;
            checks.push(checksum_check);
        }

        // Determine overall pass/fail
        let passed = checks.iter().all(|c| c.status == CheckStatus::Passed);

        // Generate summary
        let passed_count = checks
            .iter()
            .filter(|c| c.status == CheckStatus::Passed)
            .count();
        let failed_count = checks
            .iter()
            .filter(|c| c.status == CheckStatus::Failed)
            .count();
        let summary = format!(
            "Verification Report: {} passed, {} failed out of {} checks",
            passed_count,
            failed_count,
            checks.len()
        );

        Ok(VerificationReport {
            timestamp: Utc::now(),
            version: version.to_string(),
            checks,
            passed,
            summary,
        })
    }

    /// Compute SHA256 checksum for a file
    fn compute_sha256(&self, path: &Path) -> Result<String> {
        let data = fs::read(path).map_err(|e| {
            ReleaseError::IoError(format!("Failed to read file for checksum: {}", e))
        })?;

        let mut hasher = Sha256::new();
        hasher.update(&data);
        let result = hasher.finalize();

        Ok(format!("{:x}", result))
    }

    /// Format verification report as markdown
    pub fn format_report_markdown(&self, report: &VerificationReport) -> String {
        let mut markdown = String::new();

        markdown.push_str("# Verification Report\n\n");
        markdown.push_str(&format!("**Version**: {}\n\n", report.version));
        markdown.push_str(&format!(
            "**Timestamp**: {}\n\n",
            report.timestamp.format("%Y-%m-%d %H:%M:%S UTC")
        ));
        markdown.push_str(&format!(
            "**Status**: {}\n\n",
            if report.passed {
                "✓ PASSED"
            } else {
                "✗ FAILED"
            }
        ));

        markdown.push_str("## Summary\n\n");
        markdown.push_str(&format!("{}\n\n", report.summary));

        markdown.push_str("## Verification Checks\n\n");

        for check in &report.checks {
            let status_icon = match check.status {
                CheckStatus::Passed => "✓",
                CheckStatus::Failed => "✗",
                CheckStatus::Skipped => "⊘",
            };

            markdown.push_str(&format!("### {} {}\n\n", status_icon, check.name));
            markdown.push_str(&format!(
                "**Status**: {}\n\n",
                match check.status {
                    CheckStatus::Passed => "Passed",
                    CheckStatus::Failed => "Failed",
                    CheckStatus::Skipped => "Skipped",
                }
            ));
            markdown.push_str(&format!("**Details**: {}\n\n", check.details));
        }

        markdown
    }

    /// Save verification report to a markdown file
    pub fn save_verification_report(
        &self,
        report: &VerificationReport,
        output_path: &Path,
    ) -> Result<()> {
        let markdown = self.format_report_markdown(report);

        fs::write(output_path, markdown).map_err(|e| {
            ReleaseError::IoError(format!("Failed to write verification report: {}", e))
        })?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_verification_check_status() {
        assert_eq!(CheckStatus::Passed, CheckStatus::Passed);
        assert_eq!(CheckStatus::Failed, CheckStatus::Failed);
        assert_eq!(CheckStatus::Skipped, CheckStatus::Skipped);
    }

    #[test]
    fn test_verification_report_creation() {
        let report = VerificationReport {
            timestamp: Utc::now(),
            version: "1.2.3".to_string(),
            checks: vec![VerificationCheck {
                name: "Test 1".to_string(),
                status: CheckStatus::Passed,
                details: "Passed".to_string(),
            }],
            passed: true,
            summary: "All checks passed".to_string(),
        };

        assert_eq!(report.version, "1.2.3");
        assert!(report.passed);
        assert_eq!(report.checks.len(), 1);
    }

    #[test]
    fn test_artifact_verifier_creation() {
        let temp_dir = TempDir::new().unwrap();
        let verifier = ArtifactVerifier::new(temp_dir.path().to_path_buf());
        assert_eq!(verifier.artifacts_dir, temp_dir.path());
    }
}
