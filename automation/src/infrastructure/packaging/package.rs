//! Package types

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use super::error::PackagingResult;
use super::models::Platform;

/// A distribution package
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Package {
    /// Target platform
    pub platform: Platform,
    /// Package filename
    pub filename: String,
    /// Path to package file
    pub path: PathBuf,
    /// Package size in bytes
    pub size: u64,
    /// Creation timestamp
    pub created_at: DateTime<Utc>,
    /// SHA256 checksum (optional, set after generation)
    pub checksum: Option<String>,
}

impl Package {
    /// Create a new package
    pub fn new(
        platform: Platform,
        filename: String,
        path: PathBuf,
        size: u64,
    ) -> Self {
        Package {
            platform,
            filename,
            path,
            size,
            created_at: Utc::now(),
            checksum: None,
        }
    }

    /// Set the checksum for this package
    pub fn with_checksum(mut self, checksum: String) -> Self {
        self.checksum = Some(checksum);
        self
    }

    /// Verify the package file exists and is non-empty
    pub fn verify_exists(&self) -> PackagingResult<()> {
        if !self.path.exists() {
            return Err(super::error::PackagingError::file_not_found(
                self.path.clone(),
            ));
        }

        if self.size == 0 {
            return Err(super::error::PackagingError::validation(
                "Package file is empty",
            ));
        }

        Ok(())
    }
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_platform_as_str() {
        assert_eq!(Platform::LinuxX86_64.as_str(), "linux-x86_64");
        assert_eq!(Platform::LinuxAarch64.as_str(), "linux-aarch64");
        assert_eq!(Platform::MacosX86_64.as_str(), "macos-x86_64");
        assert_eq!(Platform::MacosAarch64.as_str(), "macos-aarch64");
        assert_eq!(Platform::WindowsX86_64.as_str(), "windows-x86_64");
        assert_eq!(Platform::WindowsAarch64.as_str(), "windows-aarch64");
    }

    #[test]
    fn test_platform_dir_name() {
        assert_eq!(Platform::LinuxX86_64.dir_name(), "linux");
        assert_eq!(Platform::LinuxAarch64.dir_name(), "linux");
        assert_eq!(Platform::MacosX86_64.dir_name(), "macos");
        assert_eq!(Platform::MacosAarch64.dir_name(), "macos");
        assert_eq!(Platform::WindowsX86_64.dir_name(), "windows");
        assert_eq!(Platform::WindowsAarch64.dir_name(), "windows");
    }

    #[test]
    fn test_platform_file_extension() {
        assert_eq!(Platform::LinuxX86_64.file_extension(), "tar.gz");
        assert_eq!(Platform::MacosX86_64.file_extension(), "tar.gz");
        assert_eq!(Platform::WindowsX86_64.file_extension(), "zip");
    }

    #[test]
    fn test_platform_from_str() {
        assert_eq!(
            Platform::from_str("linux-x86_64").unwrap(),
            Platform::LinuxX86_64
        );
        assert_eq!(
            Platform::from_str("macos-aarch64").unwrap(),
            Platform::MacosAarch64
        );
        assert!(Platform::from_str("invalid").is_err());
    }

    #[test]
    fn test_platform_all() {
        let all = Platform::all();
        assert_eq!(all.len(), 6);
        assert!(all.contains(&Platform::LinuxX86_64));
        assert!(all.contains(&Platform::WindowsAarch64));
    }

    #[test]
    fn test_platform_display() {
        assert_eq!(Platform::LinuxX86_64.to_string(), "linux-x86_64");
        assert_eq!(Platform::MacosAarch64.to_string(), "macos-aarch64");
    }

    #[test]
    fn test_package_creation() {
        let pkg = Package::new(
            Platform::LinuxX86_64,
            "automation-x86_64-linux.tar.gz".to_string(),
            PathBuf::from("/tmp/automation-x86_64-linux.tar.gz"),
            1024,
        );

        assert_eq!(pkg.platform, Platform::LinuxX86_64);
        assert_eq!(pkg.filename, "automation-x86_64-linux.tar.gz");
        assert_eq!(pkg.size, 1024);
        assert_eq!(pkg.checksum, None);
    }

    #[test]
    fn test_package_with_checksum() {
        let pkg = Package::new(
            Platform::LinuxX86_64,
            "automation-x86_64-linux.tar.gz".to_string(),
            PathBuf::from("/tmp/automation-x86_64-linux.tar.gz"),
            1024,
        )
        .with_checksum("abc123".to_string());

        assert_eq!(pkg.checksum, Some("abc123".to_string()));
    }

    #[test]
    fn test_package_verify_exists_missing_file() {
        let pkg = Package::new(
            Platform::LinuxX86_64,
            "automation-x86_64-linux.tar.gz".to_string(),
            PathBuf::from("/nonexistent/path/file.tar.gz"),
            1024,
        );

        assert!(pkg.verify_exists().is_err());
    }

    #[test]
    fn test_package_verify_exists_empty_file() {
        let pkg = Package::new(
            Platform::LinuxX86_64,
            "automation-x86_64-linux.tar.gz".to_string(),
            PathBuf::from("/tmp/automation-x86_64-linux.tar.gz"),
            0,
        );

        assert!(pkg.verify_exists().is_err());
    }
}
