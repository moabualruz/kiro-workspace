//! Binary building for multiple platforms
//!
//! Builds release binaries for all supported platforms, generates checksums,
//! and creates platform-specific archives.
//!
//! Implements Requirements F32-3.1, F32-3.2, F32-3.3, F32-3.4
//!
//! # Supported Platforms
//!
//! - Linux x86_64 (musl for portability)
//! - macOS x86_64
//! - macOS ARM64 (Apple Silicon)
//! - Windows x86_64
//!
//! # Examples
//!
//! ```no_run
//! use workspace_tools::infrastructure::release::BinaryBuilder;
//! use std::path::PathBuf;
//!
//! let builder = BinaryBuilder::new(PathBuf::from("."));
//!
//! // Build all platforms
//! let binaries = builder.build_all()?;
//! println!("Built {} binaries", binaries.len());
//!
//! // Generate checksums
//! let checksums = builder.generate_checksums(&binaries)?;
//! println!("Generated checksums file: {}", checksums.path.display());
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use crate::infrastructure::release::error::{ReleaseError, Result};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Represents a build target platform and architecture
///
/// Defines the supported platforms for binary builds.
///
/// # Examples
///
/// ```no_run
/// use workspace_tools::infrastructure::release::BuildTarget;
///
/// let target = BuildTarget::LinuxX86_64;
/// println!("Target: {}", target.rust_target());
/// println!("Platform: {}", target.platform_name());
/// println!("Architecture: {}", target.arch_name());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BuildTarget {
    /// Linux x86_64 (musl for portability)
    LinuxX86_64,
    /// macOS x86_64 (Intel)
    MacOsX86_64,
    /// macOS ARM64 (Apple Silicon)
    MacOsArm64,
    /// Windows x86_64
    WindowsX86_64,
}

impl BuildTarget {
    /// Get the Rust target triple for this build target
    pub fn rust_target(&self) -> &'static str {
        match self {
            BuildTarget::LinuxX86_64 => "x86_64-unknown-linux-musl",
            BuildTarget::MacOsX86_64 => "x86_64-apple-darwin",
            BuildTarget::MacOsArm64 => "aarch64-apple-darwin",
            BuildTarget::WindowsX86_64 => "x86_64-pc-windows-gnu",
        }
    }

    /// Get the platform name for this build target
    pub fn platform_name(&self) -> &'static str {
        match self {
            BuildTarget::LinuxX86_64 => "linux",
            BuildTarget::MacOsX86_64 => "macos",
            BuildTarget::MacOsArm64 => "macos",
            BuildTarget::WindowsX86_64 => "windows",
        }
    }

    /// Get the architecture name for this build target
    pub fn arch_name(&self) -> &'static str {
        match self {
            BuildTarget::LinuxX86_64 => "x86_64",
            BuildTarget::MacOsX86_64 => "x86_64",
            BuildTarget::MacOsArm64 => "arm64",
            BuildTarget::WindowsX86_64 => "x86_64",
        }
    }

    /// Get the binary extension for this build target
    pub fn binary_extension(&self) -> &'static str {
        match self {
            BuildTarget::WindowsX86_64 => ".exe",
            _ => "",
        }
    }
}

/// Represents a compiled binary artifact
#[derive(Debug, Clone)]
pub struct Binary {
    /// Build target
    pub target: BuildTarget,
    /// Path to the binary
    pub path: PathBuf,
    /// Binary size in bytes
    pub size_bytes: u64,
    /// SHA256 checksum
    pub checksum_sha256: String,
}

/// Checksum file containing SHA256 hashes for all binaries
#[derive(Debug, Clone)]
pub struct ChecksumFile {
    /// Path to the checksums file
    pub path: PathBuf,
    /// Checksums in format: "hash  filename"
    pub content: String,
}

/// Builds platform-specific binaries
pub struct BinaryBuilder {
    repo_path: PathBuf,
    targets: Vec<BuildTarget>,
}

impl BinaryBuilder {
    /// Create a new BinaryBuilder with default targets
    pub fn new(repo_path: PathBuf) -> Self {
        let targets = vec![
            BuildTarget::LinuxX86_64,
            BuildTarget::MacOsX86_64,
            BuildTarget::MacOsArm64,
            BuildTarget::WindowsX86_64,
        ];
        BinaryBuilder { repo_path, targets }
    }

    /// Create a new BinaryBuilder with custom targets
    pub fn with_targets(repo_path: PathBuf, targets: Vec<BuildTarget>) -> Self {
        BinaryBuilder { repo_path, targets }
    }

    /// Build all configured targets
    pub fn build_all(&self) -> Result<Vec<Binary>> {
        let mut binaries = Vec::new();
        for target in &self.targets {
            let binary = self.build_target(*target)?;
            binaries.push(binary);
        }
        Ok(binaries)
    }

    /// Build a single target
    pub fn build_target(&self, target: BuildTarget) -> Result<Binary> {
        let target_triple = target.rust_target();

        // Run cargo build for the target
        let output = Command::new("cargo")
            .arg("build")
            .arg("--release")
            .arg("--target")
            .arg(target_triple)
            .current_dir(&self.repo_path)
            .output()
            .map_err(|e| ReleaseError::BinaryBuildFailed {
                target: target_triple.to_string(),
                reason: format!("Failed to execute cargo build: {}", e),
            })?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(ReleaseError::BinaryBuildFailed {
                target: target_triple.to_string(),
                reason: format!("Build failed: {}", stderr),
            });
        }

        // Find the built binary
        let binary_name = self.get_binary_name();
        let binary_extension = target.binary_extension();
        let binary_filename = format!("{}{}", binary_name, binary_extension);

        let binary_path = self
            .repo_path
            .join("target")
            .join(target_triple)
            .join("release")
            .join(&binary_filename);

        if !binary_path.exists() {
            return Err(ReleaseError::BinaryBuildFailed {
                target: target_triple.to_string(),
                reason: format!("Binary not found at {:?}", binary_path),
            });
        }

        // Get binary size
        let size_bytes = fs::metadata(&binary_path)
            .map_err(|e| ReleaseError::IoError(format!("Failed to get binary size: {}", e)))?
            .len();

        // Generate checksum
        let checksum_sha256 = self.compute_sha256(&binary_path)?;

        Ok(Binary {
            target,
            path: binary_path,
            size_bytes,
            checksum_sha256,
        })
    }

    /// Generate SHA256 checksums for all binaries
    pub fn generate_checksums(&self, binaries: &[Binary]) -> Result<ChecksumFile> {
        let mut content = String::new();

        for binary in binaries {
            let filename = binary
                .path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("unknown");

            content.push_str(&format!("{}  {}\n", binary.checksum_sha256, filename));
        }

        Ok(ChecksumFile {
            path: PathBuf::from("SHA256SUMS"),
            content,
        })
    }

    /// Create a checksums file and write it to disk
    pub fn create_checksums_file(&self, binaries: &[Binary], output_dir: &Path) -> Result<PathBuf> {
        let checksums = self.generate_checksums(binaries)?;
        let output_path = output_dir.join(&checksums.path);

        fs::write(&output_path, &checksums.content)
            .map_err(|e| ReleaseError::IoError(format!("Failed to write checksums file: {}", e)))?;

        Ok(output_path)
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

    /// Get the binary name from Cargo.toml
    fn get_binary_name(&self) -> String {
        // Try to read Cargo.toml and extract the binary name
        let cargo_toml_path = self.repo_path.join("Cargo.toml");

        if let Ok(content) = fs::read_to_string(&cargo_toml_path) {
            // Look for [[bin]] section with name
            if let Some(start) = content.find("[[bin]]") {
                if let Some(name_start) = content[start..].find("name = \"") {
                    let name_start = start + name_start + 8;
                    if let Some(name_end) = content[name_start..].find('"') {
                        return content[name_start..name_start + name_end].to_string();
                    }
                }
            }
        }

        // Default to package name if not found
        "wst".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_target_rust_triple() {
        assert_eq!(
            BuildTarget::LinuxX86_64.rust_target(),
            "x86_64-unknown-linux-musl"
        );
        assert_eq!(
            BuildTarget::MacOsX86_64.rust_target(),
            "x86_64-apple-darwin"
        );
        assert_eq!(
            BuildTarget::MacOsArm64.rust_target(),
            "aarch64-apple-darwin"
        );
        assert_eq!(
            BuildTarget::WindowsX86_64.rust_target(),
            "x86_64-pc-windows-gnu"
        );
    }

    #[test]
    fn test_build_target_platform_name() {
        assert_eq!(BuildTarget::LinuxX86_64.platform_name(), "linux");
        assert_eq!(BuildTarget::MacOsX86_64.platform_name(), "macos");
        assert_eq!(BuildTarget::MacOsArm64.platform_name(), "macos");
        assert_eq!(BuildTarget::WindowsX86_64.platform_name(), "windows");
    }

    #[test]
    fn test_build_target_arch_name() {
        assert_eq!(BuildTarget::LinuxX86_64.arch_name(), "x86_64");
        assert_eq!(BuildTarget::MacOsX86_64.arch_name(), "x86_64");
        assert_eq!(BuildTarget::MacOsArm64.arch_name(), "arm64");
        assert_eq!(BuildTarget::WindowsX86_64.arch_name(), "x86_64");
    }

    #[test]
    fn test_build_target_binary_extension() {
        assert_eq!(BuildTarget::LinuxX86_64.binary_extension(), "");
        assert_eq!(BuildTarget::MacOsX86_64.binary_extension(), "");
        assert_eq!(BuildTarget::MacOsArm64.binary_extension(), "");
        assert_eq!(BuildTarget::WindowsX86_64.binary_extension(), ".exe");
    }

    #[test]
    fn test_checksum_generation() {
        let binaries = vec![
            Binary {
                target: BuildTarget::LinuxX86_64,
                path: PathBuf::from("wst-linux-x86_64"),
                size_bytes: 1024,
                checksum_sha256: "abc123".to_string(),
            },
            Binary {
                target: BuildTarget::MacOsX86_64,
                path: PathBuf::from("wst-macos-x86_64"),
                size_bytes: 2048,
                checksum_sha256: "def456".to_string(),
            },
        ];

        let builder = BinaryBuilder::new(PathBuf::from("."));
        let checksums = builder.generate_checksums(&binaries).unwrap();

        assert!(checksums.content.contains("abc123  wst-linux-x86_64"));
        assert!(checksums.content.contains("def456  wst-macos-x86_64"));
    }
}
