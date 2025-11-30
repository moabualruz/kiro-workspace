//! Artifact management for organizing and tracking build artifacts.
//!
//! This module provides functionality for organizing compiled binaries by platform,
//! applying platform-specific naming conventions, and tracking artifact metadata.

use crate::infrastructure::build::coordinator::BuildResult;
use crate::infrastructure::build::cross_platform::BuildTarget;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

/// Errors that can occur during artifact management.
#[derive(Debug, Error)]
pub enum ArtifactError {
    /// Failed to organize artifacts
    #[error("Failed to organize artifacts: {0}")]
    OrganizationError(String),

    /// Failed to generate manifest
    #[error("Failed to generate manifest: {0}")]
    ManifestError(String),

    /// IO error during artifact operations
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    /// Invalid artifact path
    #[error("Invalid artifact path: {0}")]
    InvalidPath(String),
}

/// Metadata about a build artifact.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtifactMetadata {
    /// Target platform and architecture
    pub target: String,

    /// Path to the artifact file
    pub path: PathBuf,

    /// File size in bytes
    pub size_bytes: u64,

    /// Binary name with platform-specific suffix
    pub binary_name: String,

    /// Operating system
    pub os: String,

    /// Architecture
    pub arch: String,
}

impl ArtifactMetadata {
    /// Creates new artifact metadata.
    pub fn new(
        target: String,
        path: PathBuf,
        size_bytes: u64,
        binary_name: String,
        os: String,
        arch: String,
    ) -> Self {
        Self {
            target,
            path,
            size_bytes,
            binary_name,
            os,
            arch,
        }
    }
}

/// Trait for managing build artifacts.
pub trait ArtifactManager {
    /// Organizes artifacts from build results into the output directory.
    ///
    /// # Arguments
    ///
    /// * `results` - The build results containing binary paths
    /// * `output_dir` - Directory where artifacts should be organized
    ///
    /// # Returns
    ///
    /// A vector of artifact metadata, or an error if organization fails.
    fn organize_artifacts(
        &self,
        results: &[BuildResult],
        output_dir: &Path,
    ) -> Result<Vec<ArtifactMetadata>, ArtifactError>;

    /// Gets the artifact path for a specific target.
    ///
    /// # Arguments
    ///
    /// * `target` - The build target
    /// * `output_dir` - The output directory
    ///
    /// # Returns
    ///
    /// The expected artifact path for the target.
    fn get_artifact_path(&self, target: &BuildTarget, output_dir: &Path) -> PathBuf;

    /// Generates a manifest of all artifacts.
    ///
    /// # Arguments
    ///
    /// * `artifacts` - The artifact metadata
    ///
    /// # Returns
    ///
    /// A JSON string containing the manifest, or an error if generation fails.
    fn generate_manifest(&self, artifacts: &[ArtifactMetadata]) -> Result<String, ArtifactError>;

    /// Verifies that all expected binaries exist after a successful build.
    ///
    /// # Arguments
    ///
    /// * `results` - The build results
    /// * `output_dir` - The output directory where binaries should be located
    ///
    /// # Returns
    ///
    /// A vector of missing binary names, or an empty vector if all binaries exist.
    fn verify_all_binaries_exist(
        &self,
        results: &[BuildResult],
        output_dir: &Path,
    ) -> Result<Vec<String>, ArtifactError>;
}

/// Default implementation of ArtifactManager.
pub struct DefaultArtifactManager {
    /// Base name for binaries (e.g., "automation")
    binary_name: String,
}

impl DefaultArtifactManager {
    /// Creates a new artifact manager with the given binary name.
    pub fn new(binary_name: String) -> Self {
        Self { binary_name }
    }

    /// Generates the platform-specific binary name for a target.
    fn generate_binary_name(&self, target: &BuildTarget) -> String {
        target.binary_name(&self.binary_name)
    }

    /// Copies a binary to the output directory with platform-specific naming.
    fn copy_binary_to_output(
        &self,
        source: &Path,
        target: &BuildTarget,
        output_dir: &Path,
    ) -> Result<(PathBuf, u64), ArtifactError> {
        // Ensure output directory exists
        fs::create_dir_all(output_dir).map_err(|e| {
            ArtifactError::OrganizationError(format!("Failed to create output directory: {}", e))
        })?;

        // Generate the destination path with platform-specific naming
        let binary_name = self.generate_binary_name(target);
        let dest_path = output_dir.join(&binary_name);

        // Copy the binary
        fs::copy(source, &dest_path).map_err(|e| {
            ArtifactError::OrganizationError(format!("Failed to copy binary: {}", e))
        })?;

        // Get file size
        let metadata = fs::metadata(&dest_path).map_err(|e| {
            ArtifactError::OrganizationError(format!("Failed to get file metadata: {}", e))
        })?;

        Ok((dest_path, metadata.len()))
    }
}

impl ArtifactManager for DefaultArtifactManager {
    fn organize_artifacts(
        &self,
        results: &[BuildResult],
        output_dir: &Path,
    ) -> Result<Vec<ArtifactMetadata>, ArtifactError> {
        let mut artifacts = Vec::new();

        for result in results {
            // Only process successful builds
            if !result.is_success() {
                continue;
            }

            // Get the binary path from the result
            let source_path = result.binary_path.as_ref().ok_or_else(|| {
                ArtifactError::OrganizationError(format!(
                    "No binary path for successful build of {}",
                    result.target.name
                ))
            })?;

            // Copy binary to output directory with platform-specific naming
            let (dest_path, size_bytes) =
                self.copy_binary_to_output(source_path, &result.target, output_dir)?;

            // Create artifact metadata
            let metadata = ArtifactMetadata::new(
                result.target.name.clone(),
                dest_path,
                size_bytes,
                self.generate_binary_name(&result.target),
                result.target.os.to_string(),
                result.target.arch.to_string(),
            );

            artifacts.push(metadata);
        }

        Ok(artifacts)
    }

    fn get_artifact_path(&self, target: &BuildTarget, output_dir: &Path) -> PathBuf {
        let binary_name = self.generate_binary_name(target);
        output_dir.join(binary_name)
    }

    fn generate_manifest(&self, artifacts: &[ArtifactMetadata]) -> Result<String, ArtifactError> {
        let manifest = serde_json::json!({
            "artifacts": artifacts,
            "count": artifacts.len(),
            "timestamp": chrono::Utc::now().to_rfc3339(),
        });

        serde_json::to_string_pretty(&manifest).map_err(|e| {
            ArtifactError::ManifestError(format!("Failed to serialize manifest: {}", e))
        })
    }

    fn verify_all_binaries_exist(
        &self,
        results: &[BuildResult],
        output_dir: &Path,
    ) -> Result<Vec<String>, ArtifactError> {
        let mut missing_binaries = Vec::new();

        for result in results {
            // Only check successful builds
            if !result.is_success() {
                continue;
            }

            let expected_path = self.get_artifact_path(&result.target, output_dir);

            if !expected_path.exists() {
                missing_binaries.push(self.generate_binary_name(&result.target));
            }
        }

        Ok(missing_binaries)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::build::coordinator::BuildStatus;

    #[test]
    fn test_artifact_metadata_creation() {
        let metadata = ArtifactMetadata::new(
            "linux-x86_64".to_string(),
            PathBuf::from("/tmp/automation-linux-x86_64"),
            1024000,
            "automation-linux-x86_64".to_string(),
            "linux".to_string(),
            "x86_64".to_string(),
        );

        assert_eq!(metadata.target, "linux-x86_64");
        assert_eq!(metadata.size_bytes, 1024000);
        assert_eq!(metadata.binary_name, "automation-linux-x86_64");
    }

    #[test]
    fn test_artifact_manager_creation() {
        let manager = DefaultArtifactManager::new("automation".to_string());
        assert_eq!(manager.binary_name, "automation");
    }

    #[test]
    fn test_binary_name_generation() {
        let manager = DefaultArtifactManager::new("automation".to_string());

        let linux_target = BuildTarget::linux_x86_64();
        assert_eq!(
            manager.generate_binary_name(&linux_target),
            "automation-linux-x86_64"
        );

        let windows_target = BuildTarget::windows_x86_64();
        assert_eq!(
            manager.generate_binary_name(&windows_target),
            "automation-windows-x86_64.exe"
        );

        let macos_arm_target = BuildTarget::macos_arm64();
        assert_eq!(
            manager.generate_binary_name(&macos_arm_target),
            "automation-macos-arm64"
        );
    }

    #[test]
    fn test_get_artifact_path() {
        let manager = DefaultArtifactManager::new("automation".to_string());
        let output_dir = Path::new("/tmp/artifacts");

        let target = BuildTarget::linux_x86_64();
        let path = manager.get_artifact_path(&target, output_dir);

        assert_eq!(
            path,
            PathBuf::from("/tmp/artifacts/automation-linux-x86_64")
        );
    }

    #[test]
    fn test_get_artifact_path_windows() {
        let manager = DefaultArtifactManager::new("automation".to_string());
        let output_dir = Path::new("/tmp/artifacts");

        let target = BuildTarget::windows_x86_64();
        let path = manager.get_artifact_path(&target, output_dir);

        assert_eq!(
            path,
            PathBuf::from("/tmp/artifacts/automation-windows-x86_64.exe")
        );
    }

    #[test]
    fn test_organize_artifacts_empty_results() {
        let manager = DefaultArtifactManager::new("automation".to_string());
        let output_dir = Path::new("/tmp/test_artifacts");

        let results = vec![];
        let artifacts = manager.organize_artifacts(&results, output_dir).unwrap();

        assert_eq!(artifacts.len(), 0);
    }

    #[test]
    fn test_organize_artifacts_skips_failed_builds() {
        let manager = DefaultArtifactManager::new("automation".to_string());
        let output_dir = Path::new("/tmp/test_artifacts");

        let target = BuildTarget::linux_x86_64();
        let failed_result = BuildResult::failed(target, "compilation error".to_string(), 1000);

        let results = vec![failed_result];
        let artifacts = manager.organize_artifacts(&results, output_dir).unwrap();

        // Failed builds should be skipped
        assert_eq!(artifacts.len(), 0);
    }

    #[test]
    fn test_generate_manifest() {
        let manager = DefaultArtifactManager::new("automation".to_string());

        let artifacts = vec![
            ArtifactMetadata::new(
                "linux-x86_64".to_string(),
                PathBuf::from("/tmp/automation-linux-x86_64"),
                1024000,
                "automation-linux-x86_64".to_string(),
                "linux".to_string(),
                "x86_64".to_string(),
            ),
            ArtifactMetadata::new(
                "windows-x86_64".to_string(),
                PathBuf::from("/tmp/automation-windows-x86_64.exe"),
                2048000,
                "automation-windows-x86_64.exe".to_string(),
                "windows".to_string(),
                "x86_64".to_string(),
            ),
        ];

        let manifest = manager.generate_manifest(&artifacts).unwrap();

        // Verify manifest is valid JSON
        let parsed: serde_json::Value = serde_json::from_str(&manifest).unwrap();
        assert_eq!(parsed["count"], 2);
        assert_eq!(parsed["artifacts"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn test_generate_manifest_empty() {
        let manager = DefaultArtifactManager::new("automation".to_string());
        let artifacts = vec![];

        let manifest = manager.generate_manifest(&artifacts).unwrap();

        let parsed: serde_json::Value = serde_json::from_str(&manifest).unwrap();
        assert_eq!(parsed["count"], 0);
        assert_eq!(parsed["artifacts"].as_array().unwrap().len(), 0);
    }

    #[test]
    fn test_artifact_metadata_serialization() {
        let metadata = ArtifactMetadata::new(
            "linux-x86_64".to_string(),
            PathBuf::from("/tmp/automation-linux-x86_64"),
            1024000,
            "automation-linux-x86_64".to_string(),
            "linux".to_string(),
            "x86_64".to_string(),
        );

        let json = serde_json::to_string(&metadata).unwrap();
        let deserialized: ArtifactMetadata = serde_json::from_str(&json).unwrap();

        assert_eq!(metadata.target, deserialized.target);
        assert_eq!(metadata.size_bytes, deserialized.size_bytes);
        assert_eq!(metadata.binary_name, deserialized.binary_name);
    }

    #[test]
    fn test_multiple_targets_artifact_paths() {
        let manager = DefaultArtifactManager::new("automation".to_string());
        let output_dir = Path::new("/tmp/artifacts");

        let targets = vec![
            BuildTarget::linux_x86_64(),
            BuildTarget::macos_x86_64(),
            BuildTarget::macos_arm64(),
            BuildTarget::windows_x86_64(),
        ];

        let paths: Vec<_> = targets
            .iter()
            .map(|t| manager.get_artifact_path(t, output_dir))
            .collect();

        // Verify all paths are unique
        assert_eq!(paths.len(), 4);
        assert_eq!(
            paths[0],
            PathBuf::from("/tmp/artifacts/automation-linux-x86_64")
        );
        assert_eq!(
            paths[1],
            PathBuf::from("/tmp/artifacts/automation-macos-x86_64")
        );
        assert_eq!(
            paths[2],
            PathBuf::from("/tmp/artifacts/automation-macos-arm64")
        );
        assert_eq!(
            paths[3],
            PathBuf::from("/tmp/artifacts/automation-windows-x86_64.exe")
        );
    }

    #[test]
    fn test_artifact_manager_with_different_binary_names() {
        let manager1 = DefaultArtifactManager::new("automation".to_string());
        let manager2 = DefaultArtifactManager::new("tool".to_string());

        let target = BuildTarget::linux_x86_64();

        assert_eq!(
            manager1.generate_binary_name(&target),
            "automation-linux-x86_64"
        );
        assert_eq!(manager2.generate_binary_name(&target), "tool-linux-x86_64");
    }

    #[test]
    fn test_verify_all_binaries_exist_empty_results() {
        let manager = DefaultArtifactManager::new("automation".to_string());
        let output_dir = Path::new("/tmp/test_artifacts");

        let results = vec![];
        let missing = manager
            .verify_all_binaries_exist(&results, output_dir)
            .unwrap();

        assert_eq!(missing.len(), 0);
    }

    #[test]
    fn test_verify_all_binaries_exist_skips_failed_builds() {
        let manager = DefaultArtifactManager::new("automation".to_string());
        let output_dir = Path::new("/tmp/test_artifacts");

        let target = BuildTarget::linux_x86_64();
        let failed_result = BuildResult::failed(target, "compilation error".to_string(), 1000);

        let results = vec![failed_result];
        let missing = manager
            .verify_all_binaries_exist(&results, output_dir)
            .unwrap();

        // Failed builds should be skipped
        assert_eq!(missing.len(), 0);
    }

    #[test]
    fn test_verify_all_binaries_exist_reports_missing() {
        let manager = DefaultArtifactManager::new("automation".to_string());
        let output_dir = Path::new("/tmp/nonexistent_artifacts");

        let target = BuildTarget::linux_x86_64();
        let result =
            BuildResult::success(target, PathBuf::from("/tmp/automation-linux-x86_64"), 5000);

        let results = vec![result];
        let missing = manager
            .verify_all_binaries_exist(&results, output_dir)
            .unwrap();

        // Since the output directory doesn't exist, the binary should be reported as missing
        assert_eq!(missing.len(), 1);
        assert_eq!(missing[0], "automation-linux-x86_64");
    }

    #[test]
    fn test_verify_all_binaries_exist_multiple_targets() {
        let manager = DefaultArtifactManager::new("automation".to_string());
        let output_dir = Path::new("/tmp/nonexistent_artifacts");

        let targets = vec![
            BuildTarget::linux_x86_64(),
            BuildTarget::macos_x86_64(),
            BuildTarget::windows_x86_64(),
        ];

        let results: Vec<_> = targets
            .iter()
            .map(|t| BuildResult::success(t.clone(), PathBuf::from("/tmp/binary"), 5000))
            .collect();

        let missing = manager
            .verify_all_binaries_exist(&results, output_dir)
            .unwrap();

        // All binaries should be reported as missing
        assert_eq!(missing.len(), 3);
        assert!(missing.contains(&"automation-linux-x86_64".to_string()));
        assert!(missing.contains(&"automation-macos-x86_64".to_string()));
        assert!(missing.contains(&"automation-windows-x86_64.exe".to_string()));
    }
}
