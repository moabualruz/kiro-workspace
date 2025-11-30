//! Release orchestration and management
//!
//! Coordinates all release operations
//!
//! Implements Requirements F32-1, F32-2, F32-3, F32-4

use chrono::Utc;
use std::fs;
use std::path::{Path, PathBuf};

use crate::infrastructure::release::error::{ReleaseError, Result};
use crate::infrastructure::release::{
    ArtifactVerifier, Binary, BinaryBuilder, NotesGenerator, ReleaseNotes, TagCreator,
    VerificationReport,
};

/// Orchestrates the complete release process
pub struct ReleaseManager {
    repo_path: PathBuf,
    version: String,
    artifacts_dir: PathBuf,
}

impl ReleaseManager {
    /// Create a new ReleaseManager
    ///
    /// Extracts the version from Cargo.toml and creates the artifacts directory.
    pub fn new(repo_path: PathBuf) -> Result<Self> {
        let version = Self::extract_version_from_cargo_toml(&repo_path)?;
        let artifacts_dir = repo_path.join("target").join("release-artifacts");

        // Create artifacts directory if it doesn't exist
        fs::create_dir_all(&artifacts_dir).map_err(|e| {
            ReleaseError::IoError(format!("Failed to create artifacts directory: {}", e))
        })?;

        Ok(ReleaseManager {
            repo_path,
            version,
            artifacts_dir,
        })
    }

    /// Create a new ReleaseManager with custom artifacts directory
    pub fn with_artifacts_dir(repo_path: PathBuf, artifacts_dir: PathBuf) -> Result<Self> {
        let version = Self::extract_version_from_cargo_toml(&repo_path)?;

        // Create artifacts directory if it doesn't exist
        fs::create_dir_all(&artifacts_dir).map_err(|e| {
            ReleaseError::IoError(format!("Failed to create artifacts directory: {}", e))
        })?;

        Ok(ReleaseManager {
            repo_path,
            version,
            artifacts_dir,
        })
    }

    /// Get the release version
    pub fn version(&self) -> &str {
        &self.version
    }

    /// Get the repository path
    pub fn repo_path(&self) -> &Path {
        &self.repo_path
    }

    /// Get the artifacts directory
    pub fn artifacts_dir(&self) -> &Path {
        &self.artifacts_dir
    }

    /// Orchestrate tag creation
    ///
    /// Creates a semantic version tag and pushes it to the remote repository.
    pub fn create_release_tag(&self) -> Result<String> {
        let tag_creator = TagCreator::new(self.repo_path.clone());

        // Create the tag
        let tag_name = format!("v{}", self.version);
        tag_creator.create_tag(&tag_name)?;

        // Verify the tag
        tag_creator.verify_tag(&tag_name)?;

        // Push the tag to remote
        tag_creator.push_tag(&tag_name)?;

        Ok(tag_name)
    }

    /// Orchestrate release notes generation
    ///
    /// Generates release notes from commit history between the previous tag and current tag.
    pub fn generate_release_notes(&self) -> Result<ReleaseNotes> {
        let notes_generator = NotesGenerator::new(self.repo_path.clone());

        // Find the previous tag
        let previous_tag = self.find_previous_tag()?;
        let current_tag = format!("v{}", self.version);

        // Generate release notes
        let notes =
            notes_generator.generate(&self.version, previous_tag.as_deref(), &current_tag)?;

        // Save release notes to file
        let notes_path = self.repo_path.join("RELEASE_NOTES.md");
        notes_generator.save_release_notes(&notes, &notes_path)?;

        Ok(notes)
    }

    /// Orchestrate binary preparation
    ///
    /// Builds platform-specific binaries and generates checksums.
    pub fn prepare_binaries(&self) -> Result<Vec<Binary>> {
        let binary_builder = BinaryBuilder::new(self.repo_path.clone());

        // Build all binaries
        let binaries = binary_builder.build_all()?;

        // Generate checksums
        let _checksums = binary_builder.generate_checksums(&binaries)?;

        // Create checksums file
        binary_builder.create_checksums_file(&binaries, &self.artifacts_dir)?;

        Ok(binaries)
    }

    /// Orchestrate artifact verification
    ///
    /// Verifies all artifacts meet quality and functional requirements.
    pub fn verify_artifacts(&self) -> Result<VerificationReport> {
        let verifier = ArtifactVerifier::new(self.artifacts_dir.clone());

        // Find the main binary
        let binary_path = self.find_main_binary()?;

        // Generate verification report
        let checksums_file = self.artifacts_dir.join("SHA256SUMS");
        let checksums_path = if checksums_file.exists() {
            Some(checksums_file.as_path())
        } else {
            None
        };

        let report = verifier.generate_verification_report(
            &self.version,
            &binary_path,
            &self.repo_path,
            checksums_path,
        )?;

        // Save verification report
        let report_path = self.artifacts_dir.join("VERIFICATION_REPORT.md");
        verifier.save_verification_report(&report, &report_path)?;

        Ok(report)
    }

    /// Execute the full release process
    ///
    /// Orchestrates all release operations in sequence:
    /// 1. Create release tag
    /// 2. Generate release notes
    /// 3. Prepare binaries
    /// 4. Verify artifacts
    ///
    /// This is an alias for `run_full_pipeline()` for consistency with M9 requirements.
    pub fn execute_full_release(&self) -> Result<ReleaseInfo> {
        self.run_full_pipeline()
    }

    /// Generate a release report
    ///
    /// Creates a comprehensive report of the release process including:
    /// - Version information
    /// - Release notes summary
    /// - Binary artifacts list
    /// - Verification results
    ///
    /// Returns a ReleaseReport struct with all relevant information.
    pub fn generate_release_report(&self) -> Result<ReleaseReport> {
        // First, run the full pipeline to get all information
        let release_info = self.run_full_pipeline()?;

        // Create the report
        let report = ReleaseReport {
            version: release_info.version.clone(),
            tag_name: release_info.tag_name.clone(),
            timestamp: release_info.timestamp,
            release_notes_summary: format!(
                "Features: {}, Bug Fixes: {}, Breaking Changes: {}",
                release_info.release_notes.categories.features.len(),
                release_info.release_notes.categories.bug_fixes.len(),
                release_info.release_notes.categories.breaking_changes.len(),
            ),
            binaries_count: release_info.binaries.len(),
            verification_passed: release_info.verification_report.passed,
            verification_summary: release_info.verification_report.summary.clone(),
        };

        Ok(report)
    }

    /// Run the complete release pipeline
    ///
    /// Orchestrates all release operations in sequence:
    /// 1. Create release tag
    /// 2. Generate release notes
    /// 3. Prepare binaries
    /// 4. Verify artifacts
    ///
    /// If any step fails, attempts to rollback previous steps.
    pub fn run_full_pipeline(&self) -> Result<ReleaseInfo> {
        // Step 1: Create release tag
        let tag_name = match self.create_release_tag() {
            Ok(tag) => tag,
            Err(e) => {
                // Log error and return
                return Err(e);
            },
        };

        // Step 2: Generate release notes
        let release_notes = match self.generate_release_notes() {
            Ok(notes) => notes,
            Err(e) => {
                // Attempt to rollback tag creation
                let _ = self.rollback_tag(&tag_name);
                return Err(e);
            },
        };

        // Step 3: Prepare binaries
        let binaries = match self.prepare_binaries() {
            Ok(bins) => bins,
            Err(e) => {
                // Attempt to rollback tag creation
                let _ = self.rollback_tag(&tag_name);
                return Err(e);
            },
        };

        // Step 4: Verify artifacts
        let verification_report = match self.verify_artifacts() {
            Ok(report) => report,
            Err(e) => {
                // Attempt to rollback tag creation
                let _ = self.rollback_tag(&tag_name);
                return Err(e);
            },
        };

        Ok(ReleaseInfo {
            version: self.version.clone(),
            tag_name,
            release_notes,
            binaries,
            verification_report,
            timestamp: Utc::now(),
        })
    }

    /// Rollback a release tag
    ///
    /// Attempts to delete a tag locally and from the remote repository.
    pub fn rollback_tag(&self, tag_name: &str) -> Result<()> {
        // Delete local tag
        let output = std::process::Command::new("git")
            .arg("-C")
            .arg(&self.repo_path)
            .arg("tag")
            .arg("-d")
            .arg(tag_name)
            .output()
            .map_err(|e| {
                ReleaseError::GitOperationFailed(format!("Failed to delete local tag: {}", e))
            })?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(ReleaseError::GitOperationFailed(format!(
                "Failed to delete local tag: {}",
                stderr
            )));
        }

        // Delete remote tag
        let output = std::process::Command::new("git")
            .arg("-C")
            .arg(&self.repo_path)
            .arg("push")
            .arg("origin")
            .arg(format!(":{}", tag_name))
            .output()
            .map_err(|e| {
                ReleaseError::GitOperationFailed(format!("Failed to delete remote tag: {}", e))
            })?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            // Don't fail if remote tag deletion fails (it might not exist)
            eprintln!("Warning: Failed to delete remote tag: {}", stderr);
        }

        Ok(())
    }

    /// Create an audit log entry for a release operation
    ///
    /// Logs all significant operations for audit trail purposes.
    pub fn log_operation(&self, operation: &str, status: &str, details: &str) -> Result<()> {
        let log_dir = self.artifacts_dir.join("audit-logs");
        fs::create_dir_all(&log_dir).map_err(|e| {
            ReleaseError::IoError(format!("Failed to create audit log directory: {}", e))
        })?;

        let timestamp = Utc::now().format("%Y-%m-%d_%H-%M-%S");
        let log_file = log_dir.join(format!("release_{}.log", timestamp));

        let log_entry = format!(
            "[{}] Operation: {}\nStatus: {}\nDetails: {}\n\n",
            Utc::now().format("%Y-%m-%d %H:%M:%S UTC"),
            operation,
            status,
            details
        );

        fs::write(&log_file, log_entry)
            .map_err(|e| ReleaseError::IoError(format!("Failed to write audit log: {}", e)))?;

        Ok(())
    }

    /// Validate release preconditions
    ///
    /// Checks that all preconditions are met before starting a release.
    pub fn validate_preconditions(&self) -> Result<()> {
        // Check that we're in a git repository
        let output = std::process::Command::new("git")
            .arg("-C")
            .arg(&self.repo_path)
            .arg("rev-parse")
            .arg("--git-dir")
            .output()
            .map_err(|e| {
                ReleaseError::GitOperationFailed(format!("Not in a git repository: {}", e))
            })?;

        if !output.status.success() {
            return Err(ReleaseError::GitOperationFailed(
                "Not in a git repository".to_string(),
            ));
        }

        // Check that there are no uncommitted changes
        let output = std::process::Command::new("git")
            .arg("-C")
            .arg(&self.repo_path)
            .arg("status")
            .arg("--porcelain")
            .output()
            .map_err(|e| {
                ReleaseError::GitOperationFailed(format!("Failed to check git status: {}", e))
            })?;

        let status = String::from_utf8_lossy(&output.stdout);
        if !status.trim().is_empty() {
            return Err(ReleaseError::GitOperationFailed(
                "Working directory has uncommitted changes. Please commit or stash changes before releasing.".to_string(),
            ));
        }

        // Check that Cargo.toml exists and is valid
        let cargo_toml = self.repo_path.join("Cargo.toml");
        if !cargo_toml.exists() {
            return Err(ReleaseError::IoError(
                "Cargo.toml not found in repository".to_string(),
            ));
        }

        Ok(())
    }

    /// Extract version from Cargo.toml
    fn extract_version_from_cargo_toml(repo_path: &Path) -> Result<String> {
        let cargo_toml_path = repo_path.join("Cargo.toml");
        let content = fs::read_to_string(&cargo_toml_path)
            .map_err(|e| ReleaseError::IoError(format!("Failed to read Cargo.toml: {}", e)))?;

        // Look for version = "X.Y.Z"
        for line in content.lines() {
            if line.starts_with("version") && line.contains('=') {
                if let Some(start) = line.find('"') {
                    if let Some(end) = line[start + 1..].find('"') {
                        let version = line[start + 1..start + 1 + end].to_string();
                        return Ok(version);
                    }
                }
            }
        }

        Err(ReleaseError::InvalidVersionFormat(
            "Could not find version in Cargo.toml".to_string(),
        ))
    }

    /// Find the previous release tag
    fn find_previous_tag(&self) -> Result<Option<String>> {
        let output = std::process::Command::new("git")
            .arg("-C")
            .arg(&self.repo_path)
            .arg("tag")
            .arg("-l")
            .arg("v*")
            .arg("--sort=-version:refname")
            .output()
            .map_err(|e| ReleaseError::GitOperationFailed(format!("Failed to list tags: {}", e)))?;

        if !output.status.success() {
            return Ok(None);
        }

        let tags = String::from_utf8_lossy(&output.stdout);
        let mut tag_lines: Vec<&str> = tags.lines().collect();

        // Skip the current tag if it exists
        let current_tag = format!("v{}", self.version);
        tag_lines.retain(|t| t != &current_tag);

        // Return the first (most recent) tag
        Ok(tag_lines.first().map(|t| t.to_string()))
    }

    /// Find the main binary in the target directory
    fn find_main_binary(&self) -> Result<PathBuf> {
        let release_dir = self.repo_path.join("target").join("release");

        // Try to find the binary
        if let Ok(entries) = fs::read_dir(&release_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file() {
                    let file_name = path.file_name().unwrap_or_default().to_string_lossy();

                    // Skip common non-binary files
                    if !file_name.starts_with('.')
                        && !file_name.ends_with(".d")
                        && !file_name.ends_with(".rlib")
                        && !file_name.ends_with(".so")
                        && !file_name.ends_with(".a")
                    {
                        // Check if it's executable
                        #[cfg(unix)]
                        {
                            use std::os::unix::fs::PermissionsExt;
                            if let Ok(metadata) = fs::metadata(&path) {
                                let permissions = metadata.permissions();
                                if permissions.mode() & 0o111 != 0 {
                                    return Ok(path);
                                }
                            }
                        }

                        #[cfg(windows)]
                        {
                            if file_name.ends_with(".exe") {
                                return Ok(path);
                            }
                        }
                    }
                }
            }
        }

        Err(ReleaseError::BinaryBuildFailed {
            target: "main".to_string(),
            reason: "Could not find main binary in target/release".to_string(),
        })
    }
}

/// Information about a completed release
#[derive(Debug, Clone)]
pub struct ReleaseInfo {
    /// Release version
    pub version: String,
    /// Git tag name
    pub tag_name: String,
    /// Release notes
    pub release_notes: ReleaseNotes,
    /// Built binaries
    pub binaries: Vec<Binary>,
    /// Verification report
    pub verification_report: VerificationReport,
    /// Timestamp of release
    pub timestamp: chrono::DateTime<Utc>,
}

/// Report summarizing a release
#[derive(Debug, Clone)]
pub struct ReleaseReport {
    /// Release version
    pub version: String,
    /// Git tag name
    pub tag_name: String,
    /// Timestamp of report generation
    pub timestamp: chrono::DateTime<Utc>,
    /// Summary of release notes
    pub release_notes_summary: String,
    /// Number of binaries built
    pub binaries_count: usize,
    /// Whether verification passed
    pub verification_passed: bool,
    /// Verification summary
    pub verification_summary: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_release_manager_creation() {
        // This test would require a real git repository
        // For now, we just test that the struct can be created
        let repo_path = PathBuf::from(".");
        let result = ReleaseManager::new(repo_path);
        // Result depends on whether we're in a valid repo with Cargo.toml
        let _ = result;
    }

    #[test]
    fn test_release_info_creation() {
        let info = ReleaseInfo {
            version: "1.2.3".to_string(),
            tag_name: "v1.2.3".to_string(),
            release_notes: ReleaseNotes {
                version: "1.2.3".to_string(),
                date: Utc::now(),
                categories: Default::default(),
                markdown: "# Release 1.2.3".to_string(),
            },
            binaries: vec![],
            verification_report: VerificationReport {
                timestamp: Utc::now(),
                version: "1.2.3".to_string(),
                checks: vec![],
                passed: true,
                summary: "All checks passed".to_string(),
            },
            timestamp: Utc::now(),
        };

        assert_eq!(info.version, "1.2.3");
        assert_eq!(info.tag_name, "v1.2.3");
    }
}
