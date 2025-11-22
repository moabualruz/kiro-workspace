use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Manages reproducible build verification
pub struct ReproducibleBuild {
    /// Path to rust-toolchain.toml file
    pub(crate) toolchain_path: PathBuf,
    /// Path to Cargo.lock file
    pub(crate) lock_file: PathBuf,
}

impl ReproducibleBuild {
    /// Create a new ReproducibleBuild instance
    ///
    /// # Returns
    /// - `Ok(Self)` if the instance is created successfully
    /// - `Err` if there are issues with the paths
    pub fn new() -> Result<Self> {
        let toolchain_path = PathBuf::from("automation/config/rust-toolchain.toml");
        let lock_file = PathBuf::from("automation/Cargo.lock");

        Ok(Self {
            toolchain_path,
            lock_file,
        })
    }

    /// Get the toolchain path
    pub fn toolchain_path(&self) -> &PathBuf {
        &self.toolchain_path
    }

    /// Get the lock file path
    pub fn lock_file(&self) -> &PathBuf {
        &self.lock_file
    }

    /// Verify that Cargo.lock exists
    ///
    /// # Returns
    /// - `Ok(())` if Cargo.lock exists
    /// - `Err` with descriptive error if file is missing
    pub fn verify_lock_file(&self) -> Result<()> {
        if !self.lock_file.exists() {
            anyhow::bail!(
                "Cargo.lock not found at {}. Run 'cargo generate-lockfile' to create it.",
                self.lock_file.display()
            );
        }
        Ok(())
    }

    /// Verify that rust-toolchain.toml exists (toolchain is pinned)
    ///
    /// # Returns
    /// - `Ok(())` if rust-toolchain.toml exists
    /// - `Err` with descriptive error if file is missing
    pub fn verify_toolchain_pinned(&self) -> Result<()> {
        if !self.toolchain_path.exists() {
            anyhow::bail!(
                "rust-toolchain.toml not found at {}. Rust version is not pinned.",
                self.toolchain_path.display()
            );
        }
        Ok(())
    }

    /// Compute SHA256 hash of a build artifact
    ///
    /// # Arguments
    /// - `artifact_path` - Path to the binary artifact to hash
    ///
    /// # Returns
    /// - `Ok(String)` containing hex-encoded SHA256 hash
    /// - `Err` if file cannot be read
    pub fn compute_artifact_hash(&self, artifact_path: &Path) -> Result<String> {
        let bytes = fs::read(artifact_path).context(format!(
            "Failed to read artifact at {}",
            artifact_path.display()
        ))?;

        let mut hasher = Sha256::new();
        hasher.update(&bytes);
        let hash = hasher.finalize();

        Ok(format!("{:x}", hash))
    }

    /// Verify build reproducibility by building twice and comparing hashes
    ///
    /// # Returns
    /// - `Ok(ReproducibilityReport)` with comparison results
    /// - `Err` if build fails or artifacts cannot be found
    pub async fn verify_reproducibility(&self) -> Result<ReproducibilityReport> {
        // Verify prerequisites
        self.verify_lock_file()?;
        self.verify_toolchain_pinned()?;

        // First build
        let hash1 = self.build_and_hash().await?;

        // Clean build directory
        self.clean().await?;

        // Second build
        let hash2 = self.build_and_hash().await?;

        Ok(ReproducibilityReport {
            reproducible: hash1 == hash2,
            hash1,
            hash2,
        })
    }

    /// Build the project and compute hash of the artifact
    async fn build_and_hash(&self) -> Result<String> {
        // Build the project
        let output = Command::new("cargo")
            .arg("build")
            .arg("--release")
            .current_dir("automation")
            .output()
            .context("Failed to execute cargo build")?;

        if !output.status.success() {
            anyhow::bail!("Build failed: {}", String::from_utf8_lossy(&output.stderr));
        }

        // Find the artifact (wst binary)
        #[cfg(not(windows))]
        let artifact_path = PathBuf::from("automation/target/release/wst");
        #[cfg(windows)]
        let artifact_path = PathBuf::from("automation/target/release/wst.exe");

        if !artifact_path.exists() {
            anyhow::bail!("Build artifact not found at {}", artifact_path.display());
        }

        // Compute hash
        self.compute_artifact_hash(&artifact_path)
    }

    /// Clean the build directory
    async fn clean(&self) -> Result<()> {
        let output = Command::new("cargo")
            .arg("clean")
            .current_dir("automation")
            .output()
            .context("Failed to execute cargo clean")?;

        if !output.status.success() {
            anyhow::bail!("Clean failed: {}", String::from_utf8_lossy(&output.stderr));
        }

        Ok(())
    }
}

/// Report on build reproducibility verification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReproducibilityReport {
    /// Whether the build is reproducible (hashes match)
    pub reproducible: bool,
    /// Hash from first build
    pub hash1: String,
    /// Hash from second build
    pub hash2: String,
}
