//! Optimized file system snapshot capture
//!
//! This module provides performance-optimized snapshot capture with:
//! - Streaming file hashing for large files
//! - Lazy serialization
//! - Efficient metadata caching
//! - Reduced memory allocations

use crate::infrastructure::testing::{SnapshotResult, ValidationError, ValidatorRegistry};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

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
                "rs" | "toml"
                    | "md"
                    | "txt"
                    | "json"
                    | "yaml"
                    | "yml"
                    | "js"
                    | "ts"
                    | "tsx"
                    | "jsx"
                    | "py"
                    | "go"
                    | "java"
                    | "kt"
                    | "php"
                    | "rb"
                    | "sh"
                    | "bash"
                    | "sql"
                    | "xml"
                    | "html"
                    | "css"
                    | "scss"
                    | "less"
                    | "graphql"
                    | "gql"
                    | "proto"
                    | "gradle"
                    | "maven"
                    | "cargo"
                    | "lock"
                    | "log"
                    | "env"
                    | "properties"
                    | "conf"
                    | "config"
                    | "ini"
                    | "cfg"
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
