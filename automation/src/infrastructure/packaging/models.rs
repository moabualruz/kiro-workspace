//! Data models for packaging system

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use super::error::PackagingResult;

/// Supported platforms for distribution packages
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Platform {
    /// Linux x86_64
    LinuxX86_64,
    /// Linux ARM64
    LinuxAarch64,
    /// macOS x86_64
    MacosX86_64,
    /// macOS ARM64
    MacosAarch64,
    /// Windows x86_64
    WindowsX86_64,
    /// Windows ARM64
    WindowsAarch64,
}

impl Platform {
    /// Get the platform identifier string
    pub fn as_str(&self) -> &'static str {
        match self {
            Platform::LinuxX86_64 => "linux-x86_64",
            Platform::LinuxAarch64 => "linux-aarch64",
            Platform::MacosX86_64 => "macos-x86_64",
            Platform::MacosAarch64 => "macos-aarch64",
            Platform::WindowsX86_64 => "windows-x86_64",
            Platform::WindowsAarch64 => "windows-aarch64",
        }
    }

    /// Get the directory name for this platform
    pub fn dir_name(&self) -> &'static str {
        match self {
            Platform::LinuxX86_64 | Platform::LinuxAarch64 => "linux",
            Platform::MacosX86_64 | Platform::MacosAarch64 => "macos",
            Platform::WindowsX86_64 | Platform::WindowsAarch64 => "windows",
        }
    }

    /// Get the file extension for packages on this platform
    pub fn file_extension(&self) -> &'static str {
        match self {
            Platform::LinuxX86_64 | Platform::LinuxAarch64 | Platform::MacosX86_64
            | Platform::MacosAarch64 => "tar.gz",
            Platform::WindowsX86_64 | Platform::WindowsAarch64 => "zip",
        }
    }

    /// Parse a platform from a string
    pub fn from_str(s: &str) -> PackagingResult<Self> {
        match s {
            "linux-x86_64" => Ok(Platform::LinuxX86_64),
            "linux-aarch64" => Ok(Platform::LinuxAarch64),
            "macos-x86_64" => Ok(Platform::MacosX86_64),
            "macos-aarch64" => Ok(Platform::MacosAarch64),
            "windows-x86_64" => Ok(Platform::WindowsX86_64),
            "windows-aarch64" => Ok(Platform::WindowsAarch64),
            _ => Err(super::error::PackagingError::invalid_platform(s)),
        }
    }

    /// Get all supported platforms
    pub fn all() -> &'static [Platform] {
        &[
            Platform::LinuxX86_64,
            Platform::LinuxAarch64,
            Platform::MacosX86_64,
            Platform::MacosAarch64,
            Platform::WindowsX86_64,
            Platform::WindowsAarch64,
        ]
    }
}

impl std::fmt::Display for Platform {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// A checksum entry
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ChecksumEntry {
    /// SHA256 hash
    pub hash: String,
    /// Filename
    pub filename: String,
    /// Hash algorithm (always "SHA256")
    pub algorithm: String,
}

impl ChecksumEntry {
    /// Create a new checksum entry
    pub fn new(hash: String, filename: String) -> Self {
        ChecksumEntry {
            hash,
            filename,
            algorithm: "SHA256".to_string(),
        }
    }

    /// Format as standard checksum line: `<hash> <filename>`
    pub fn to_checksum_line(&self) -> String {
        format!("{}  {}", self.hash, self.filename)
    }

    /// Parse from standard checksum line format
    pub fn from_checksum_line(line: &str) -> PackagingResult<Self> {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 2 {
            return Err(super::error::PackagingError::checksum(
                "Invalid checksum line format",
            ));
        }

        Ok(ChecksumEntry::new(
            parts[0].to_string(),
            parts[1..].join(" "),
        ))
    }
}

/// A checksum file containing multiple entries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChecksumFile {
    /// Checksum entries
    pub entries: Vec<ChecksumEntry>,
    /// Creation timestamp
    pub created_at: chrono::DateTime<chrono::Utc>,
}

impl ChecksumFile {
    /// Create a new checksum file
    pub fn new(entries: Vec<ChecksumEntry>) -> Self {
        ChecksumFile {
            entries,
            created_at: chrono::Utc::now(),
        }
    }

    /// Format as standard checksum file content
    pub fn to_string(&self) -> String {
        self.entries
            .iter()
            .map(|e| e.to_checksum_line())
            .collect::<Vec<_>>()
            .join("\n")
    }
}

impl std::fmt::Display for ChecksumFile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_string())
    }
}

impl ChecksumFile {

    /// Parse from standard checksum file content
    pub fn from_string(content: &str) -> PackagingResult<Self> {
        let mut entries = Vec::new();

        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }

            entries.push(ChecksumEntry::from_checksum_line(trimmed)?);
        }

        Ok(ChecksumFile::new(entries))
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
    fn test_checksum_entry_creation() {
        let entry = ChecksumEntry::new(
            "abc123".to_string(),
            "file.tar.gz".to_string(),
        );

        assert_eq!(entry.hash, "abc123");
        assert_eq!(entry.filename, "file.tar.gz");
        assert_eq!(entry.algorithm, "SHA256");
    }

    #[test]
    fn test_checksum_entry_to_line() {
        let entry = ChecksumEntry::new(
            "abc123".to_string(),
            "file.tar.gz".to_string(),
        );

        let line = entry.to_checksum_line();
        assert_eq!(line, "abc123  file.tar.gz");
    }

    #[test]
    fn test_checksum_entry_from_line() {
        let line = "abc123  file.tar.gz";
        let entry = ChecksumEntry::from_checksum_line(line).unwrap();

        assert_eq!(entry.hash, "abc123");
        assert_eq!(entry.filename, "file.tar.gz");
    }

    #[test]
    fn test_checksum_file_creation() {
        let entries = vec![
            ChecksumEntry::new("hash1".to_string(), "file1.tar.gz".to_string()),
            ChecksumEntry::new("hash2".to_string(), "file2.tar.gz".to_string()),
        ];

        let checksum_file = ChecksumFile::new(entries);
        assert_eq!(checksum_file.entries.len(), 2);
    }

    #[test]
    fn test_checksum_file_to_string() {
        let entries = vec![
            ChecksumEntry::new("hash1".to_string(), "file1.tar.gz".to_string()),
            ChecksumEntry::new("hash2".to_string(), "file2.tar.gz".to_string()),
        ];

        let checksum_file = ChecksumFile::new(entries);
        let content = checksum_file.to_string();

        assert!(content.contains("hash1  file1.tar.gz"));
        assert!(content.contains("hash2  file2.tar.gz"));
    }

    #[test]
    fn test_checksum_file_from_string() {
        let content = "hash1  file1.tar.gz\nhash2  file2.tar.gz\n";
        let checksum_file = ChecksumFile::from_string(content).unwrap();

        assert_eq!(checksum_file.entries.len(), 2);
        assert_eq!(checksum_file.entries[0].hash, "hash1");
        assert_eq!(checksum_file.entries[1].hash, "hash2");
    }

    #[test]
    fn test_checksum_file_from_string_with_comments() {
        let content = "# Comment\nhash1  file1.tar.gz\n# Another comment\nhash2  file2.tar.gz\n";
        let checksum_file = ChecksumFile::from_string(content).unwrap();

        assert_eq!(checksum_file.entries.len(), 2);
    }
}
