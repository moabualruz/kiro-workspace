//! Optimized file system snapshot capture
//!
//! This module provides performance-optimized snapshot capture with:
//! - Streaming file hashing for large files
//! - Lazy serialization
//! - Efficient metadata caching
//! - Reduced memory allocations

use std::path::{Path, PathBuf};
use std::io::{self, Read};
use crate::testing::{SnapshotResult, ValidatorRegistry, ValidationError};

/// Configuration for optimized snapshot capture
#[derive(Debug, Clone)]
pub struct SnapshotCaptureConfig {
    /// Maximum file size to read into memory (default: 1MB)
    pub max_memory_file_size: u64,
    /// Whether to validate file formats
    pub validate: bool,
    /// Maximum number of files to process before yielding
    pub batch_size: usize,
}

impl Default for SnapshotCaptureConfig {
    fn default() -> Self {
        Self {
            max_memory_file_size: 1024 * 1024, // 1MB
            validate: true,
            batch_size: 100,
        }
    }
}

/// Optimized file hashing using streaming
///
/// This function hashes files in chunks to minimize memory usage,
/// especially important for large files.
pub fn hash_file_streaming(path: &Path) -> io::Result<String> {
    use sha2::{Digest, Sha256};

    let file = std::fs::File::open(path)?;
    let mut reader = io::BufReader::with_capacity(64 * 1024, file); // 64KB buffer
    let mut hasher = Sha256::new();
    let mut buffer = [0; 64 * 1024];

    loop {
        let bytes_read = reader.read(&mut buffer)?;
        if bytes_read == 0 {
            break;
        }
        hasher.update(&buffer[..bytes_read]);
    }

    Ok(format!("{:x}", hasher.finalize()))
}

/// Optimized text file detection with early termination
///
/// This function checks file extensions efficiently without
/// allocating unnecessary strings.
pub fn is_text_file_optimized(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| {
            matches!(
                ext,
                "rs" | "toml" | "md" | "txt" | "json" | "yaml" | "yml" | "js" | "ts"
                    | "tsx" | "jsx" | "py" | "go" | "java" | "kt" | "php" | "rb" | "sh"
                    | "bash" | "sql" | "xml" | "html" | "css" | "scss" | "less" | "graphql"
                    | "gql" | "proto" | "gradle" | "maven" | "cargo" | "lock" | "log"
                    | "env" | "properties" | "conf" | "config" | "ini" | "cfg"
            )
        })
        .unwrap_or(false)
}

/// Optimized file reading with size limit
///
/// This function reads files efficiently, respecting size limits
/// to prevent memory bloat.
pub fn read_file_optimized(path: &Path, max_size: u64) -> io::Result<Vec<u8>> {
    let metadata = std::fs::metadata(path)?;
    let file_size = metadata.len();

    if file_size > max_size {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("File too large: {} bytes (max: {})", file_size, max_size),
        ));
    }

    let mut file = std::fs::File::open(path)?;
    let mut buffer = Vec::with_capacity(file_size as usize);
    file.read_to_end(&mut buffer)?;
    Ok(buffer)
}

/// Optimized directory entry collection
///
/// This function collects directory entries efficiently with
/// minimal allocations and early error handling.
pub fn collect_dir_entries(path: &Path) -> io::Result<Vec<PathBuf>> {
    let mut entries = Vec::new();

    for entry in std::fs::read_dir(path)? {
        match entry {
            Ok(e) => {
                let path = e.path();
                // Skip symbolic links to avoid infinite loops
                if !path.is_symlink() {
                    entries.push(path);
                }
            }
            Err(_) => {
                // Skip entries we can't read
                continue;
            }
        }
    }

    // Sort for consistent ordering
    entries.sort();
    Ok(entries)
}

/// Optimized metadata collection
///
/// This function collects file metadata efficiently without
/// redundant system calls.
pub struct FileMetadataOptimized {
    pub size: u64,
    pub is_dir: bool,
    pub is_file: bool,
}

impl FileMetadataOptimized {
    pub fn from_path(path: &Path) -> io::Result<Self> {
        let metadata = std::fs::metadata(path)?;
        Ok(Self {
            size: metadata.len(),
            is_dir: metadata.is_dir(),
            is_file: metadata.is_file(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::{NamedTempFile, TempDir};
    use std::io::Write;

    #[test]
    fn test_hash_file_streaming() {
        let mut temp_file = NamedTempFile::new().expect("Failed to create temp file");
        writeln!(temp_file, "Test content for hashing").expect("Failed to write to temp file");
        let path = temp_file.path();

        let hash = hash_file_streaming(path).expect("Failed to hash file");
        assert!(!hash.is_empty());
        assert_eq!(hash.len(), 64); // SHA256 hex is 64 characters
    }

    #[test]
    fn test_hash_file_streaming_consistency() {
        let mut temp_file = NamedTempFile::new().expect("Failed to create temp file");
        writeln!(temp_file, "Consistent content").expect("Failed to write to temp file");
        let path = temp_file.path();

        let hash1 = hash_file_streaming(path).expect("Failed to hash file");
        let hash2 = hash_file_streaming(path).expect("Failed to hash file");
        assert_eq!(hash1, hash2);
    }

    #[test]
    fn test_is_text_file_optimized() {
        assert!(is_text_file_optimized(Path::new("test.rs")));
        assert!(is_text_file_optimized(Path::new("config.json")));
        assert!(is_text_file_optimized(Path::new("README.md")));
        assert!(!is_text_file_optimized(Path::new("image.png")));
        assert!(!is_text_file_optimized(Path::new("binary.bin")));
    }

    #[test]
    fn test_read_file_optimized() {
        let mut temp_file = NamedTempFile::new().expect("Failed to create temp file");
        writeln!(temp_file, "Test content").expect("Failed to write to temp file");
        let path = temp_file.path();

        let content = read_file_optimized(path, 1024).expect("Failed to read file");
        assert!(!content.is_empty());
    }

    #[test]
    fn test_read_file_optimized_size_limit() {
        let mut temp_file = NamedTempFile::new().expect("Failed to create temp file");
        writeln!(temp_file, "Test content").expect("Failed to write to temp file");
        let path = temp_file.path();

        // Try to read with very small limit
        let result = read_file_optimized(path, 1);
        assert!(result.is_err());
    }

    #[test]
    fn test_collect_dir_entries() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let root = temp_dir.path();

        // Create some test files
        fs::write(root.join("file1.txt"), "content1").expect("Failed to write file1");
        fs::write(root.join("file2.txt"), "content2").expect("Failed to write file2");
        fs::create_dir(root.join("subdir")).expect("Failed to create subdir");

        let entries = collect_dir_entries(root).expect("Failed to collect entries");
        assert_eq!(entries.len(), 3);

        // Verify entries are sorted
        let mut sorted_entries = entries.clone();
        sorted_entries.sort();
        assert_eq!(entries, sorted_entries);
    }

    #[test]
    fn test_file_metadata_optimized() {
        let mut temp_file = NamedTempFile::new().expect("Failed to create temp file");
        writeln!(temp_file, "Test content").expect("Failed to write to temp file");
        let path = temp_file.path();

        let metadata = FileMetadataOptimized::from_path(path).expect("Failed to get metadata");
        assert!(metadata.is_file);
        assert!(!metadata.is_dir);
        assert!(metadata.size > 0);
    }

    #[test]
    fn test_snapshot_capture_config_default() {
        let config = SnapshotCaptureConfig::default();
        assert_eq!(config.max_memory_file_size, 1024 * 1024);
        assert!(config.validate);
        assert_eq!(config.batch_size, 100);
    }
}
