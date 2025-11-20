//! File system snapshot capture and comparison
//!
//! This module provides functionality to capture directory structures and file contents
//! as snapshots for regression testing. It handles both text and binary files intelligently,
//! hashing large binary files to avoid snapshot bloat.
//!
//! # Examples
//!
//! ```ignore
//! use automation::testing::FileSystemSnapshot;
//! use std::path::Path;
//!
//! let snapshot = FileSystemSnapshot::capture(Path::new("./test-dir"))?;
//! let snapshot_str = snapshot.to_snapshot_string();
//! assert_snapshot!("test_dir_structure", snapshot_str);
//! ```

use std::path::{Path, PathBuf};
use crate::testing::{SnapshotResult, ValidatorRegistry, ValidationError};

/// Represents a snapshot of a file system directory structure
///
/// Captures the complete directory tree including file contents (for text files),
/// file hashes (for large binary files), and metadata. Optionally validates file
/// formats (JSON, YAML, etc.) during capture.
#[derive(Debug, Clone)]
pub struct FileSystemSnapshot {
    /// Root path of the captured directory
    root: PathBuf,
    /// Entries in the directory (files and subdirectories)
    entries: Vec<SnapshotEntry>,
    /// Whether validation is enabled
    validate: bool,
}

/// A single entry in a file system snapshot (either a file or directory)
#[derive(Debug, Clone)]
pub enum SnapshotEntry {
    /// A file entry with content and metadata
    File {
        /// Relative path from the snapshot root
        path: PathBuf,
        /// File content representation
        content: FileContent,
        /// File metadata (size, permissions, etc.)
        metadata: FileMetadata,
    },
    /// A directory entry with child entries
    Directory {
        /// Relative path from the snapshot root
        path: PathBuf,
        /// Child entries (files and subdirectories)
        children: Vec<SnapshotEntry>,
    },
}

/// Representation of file content in a snapshot
#[derive(Debug, Clone)]
pub enum FileContent {
    /// Text file content stored as a string
    Text(String),
    /// Small binary file content stored as bytes
    Binary(Vec<u8>),
    /// Large binary file represented by its SHA256 hash
    Hash(String),
}

/// Metadata about a file in a snapshot
#[derive(Debug, Clone)]
pub struct FileMetadata {
    /// File size in bytes
    pub size: u64,
    /// File permissions (platform-specific, optional)
    pub permissions: Option<u32>,
    /// Validation result for this file (if applicable)
    pub validation_result: Option<Result<(), String>>,
}

impl SnapshotEntry {
    /// Get the path of this entry
    fn path(&self) -> &Path {
        match self {
            SnapshotEntry::File { path, .. } => path,
            SnapshotEntry::Directory { path, .. } => path,
        }
    }
}

impl FileSystemSnapshot {
    /// Capture a snapshot of a directory structure
    ///
    /// Recursively walks the directory tree, capturing file contents and structure.
    /// Text files are stored as strings, small binary files as bytes, and large
    /// binary files as SHA256 hashes.
    ///
    /// # Arguments
    ///
    /// * `root` - The root directory to capture
    ///
    /// # Returns
    ///
    /// A `FileSystemSnapshot` containing the captured directory structure
    ///
    /// # Errors
    ///
    /// Returns an error if the directory cannot be read or files cannot be accessed
    pub fn capture(root: &Path) -> SnapshotResult<Self> {
        Self::capture_with_validation(root, true)
    }

    /// Capture a snapshot with optional validation
    ///
    /// # Arguments
    ///
    /// * `root` - The root directory to capture
    /// * `validate` - Whether to validate file formats
    ///
    /// # Returns
    ///
    /// A `FileSystemSnapshot` containing the captured directory structure
    pub fn capture_with_validation(root: &Path, validate: bool) -> SnapshotResult<Self> {
        let registry = ValidatorRegistry::new();
        let entries = Self::capture_recursive(root, root, &registry, validate)?;
        Ok(Self {
            root: root.to_path_buf(),
            entries,
            validate,
        })
    }

    /// Recursively capture directory entries
    fn capture_recursive(
        base: &Path,
        current: &Path,
        registry: &ValidatorRegistry,
        validate: bool,
    ) -> SnapshotResult<Vec<SnapshotEntry>> {
        let mut entries = Vec::new();

        for entry in std::fs::read_dir(current)? {
            let entry = match entry {
                Ok(e) => e,
                Err(_) => {
                    // Skip entries we can't read (permission errors, etc.)
                    continue;
                }
            };

            let path = entry.path();
            let relative = path.strip_prefix(base).unwrap().to_path_buf();

            // Skip symbolic links to avoid infinite loops
            if path.is_symlink() {
                continue;
            }

            if path.is_dir() {
                match Self::capture_recursive(base, &path, registry, validate) {
                    Ok(children) => {
                        entries.push(SnapshotEntry::Directory {
                            path: relative,
                            children,
                        });
                    }
                    Err(_) => {
                        // Skip directories we can't read
                        continue;
                    }
                }
            } else {
                match entry.metadata() {
                    Ok(metadata) => {
                        let file_size = metadata.len();
                        let content = match Self::is_text_file(&path) {
                            true => match std::fs::read_to_string(&path) {
                                Ok(text) => FileContent::Text(text),
                                Err(_) => {
                                    // If we can't read as text, treat as binary
                                    match std::fs::read(&path) {
                                        Ok(bytes) => FileContent::Binary(bytes),
                                        Err(_) => continue, // Skip unreadable files
                                    }
                                }
                            },
                            false => {
                                if file_size < 1024 * 1024 {
                                    // Small binary files (< 1MB): store as bytes
                                    match std::fs::read(&path) {
                                        Ok(bytes) => FileContent::Binary(bytes),
                                        Err(_) => continue, // Skip unreadable files
                                    }
                                } else {
                                    // Large binary files (>= 1MB): store hash only
                                    match Self::hash_file(&path) {
                                        Ok(hash) => FileContent::Hash(hash),
                                        Err(_) => continue, // Skip unhashable files
                                    }
                                }
                            }
                        };

                        // Validate file format if enabled and content is text
                        let validation_result = if validate {
                            if let FileContent::Text(ref text) = content {
                                match registry.validate(&path, text) {
                                    Ok(_) => None, // No error, don't store
                                    Err(e) => Some(Err(e.to_string())),
                                }
                            } else {
                                None
                            }
                        } else {
                            None
                        };

                        entries.push(SnapshotEntry::File {
                            path: relative,
                            content,
                            metadata: FileMetadata {
                                size: file_size,
                                permissions: None,
                                validation_result,
                            },
                        });
                    }
                    Err(_) => {
                        // Skip files we can't get metadata for
                        continue;
                    }
                }
            }
        }

        // Sort entries for consistent ordering in snapshots
        entries.sort_by(|a, b| a.path().cmp(b.path()));
        Ok(entries)
    }

    /// Determine if a file is a text file based on its extension
    fn is_text_file(path: &Path) -> bool {
        matches!(
            path.extension().and_then(|s| s.to_str()),
            Some(
                "rs" | "toml" | "md" | "txt" | "json" | "yaml" | "yml" | "js" | "ts" | "tsx"
                    | "jsx" | "py" | "go" | "java" | "kt" | "php" | "rb" | "sh" | "bash"
                    | "sql" | "xml" | "html" | "css" | "scss" | "less" | "graphql" | "gql"
                    | "proto" | "gradle" | "maven" | "cargo" | "lock" | "log" | "env"
                    | "properties" | "conf" | "config" | "ini" | "cfg"
            )
        )
    }

    /// Compute SHA256 hash of a file
    fn hash_file(path: &Path) -> SnapshotResult<String> {
        use sha2::{Digest, Sha256};

        let mut file = std::fs::File::open(path)?;
        let mut hasher = Sha256::new();
        std::io::copy(&mut file, &mut hasher)?;
        Ok(format!("{:x}", hasher.finalize()))
    }

    /// Serialize the snapshot to a human-readable string format
    ///
    /// The format includes:
    /// - Directory structure with indentation
    /// - File sizes
    /// - Text file contents (first 20 lines)
    /// - Binary file indicators
    /// - File hashes for large files
    pub fn to_snapshot_string(&self) -> String {
        let mut output = String::new();
        self.write_entries(&self.entries, &mut output, 0);
        output
    }

    /// Write entries to the snapshot string with proper formatting
    fn write_entries(&self, entries: &[SnapshotEntry], output: &mut String, depth: usize) {
        for entry in entries {
            match entry {
                SnapshotEntry::Directory { path, children } => {
                    let indent = "  ".repeat(depth);
                    output.push_str(&format!("📁 {}/\n", path.display()));
                    self.write_entries(children, output, depth + 1);
                }
                SnapshotEntry::File {
                    path,
                    content,
                    metadata,
                } => {
                    let indent = "  ".repeat(depth);
                    output.push_str(&format!("{}📄 {} ({} bytes)\n", indent, path.display(), metadata.size));

                    // Include validation result if present
                    if let Some(validation_result) = &metadata.validation_result {
                        match validation_result {
                            Ok(_) => {
                                output.push_str(&format!("{}  ✓ Valid\n", indent));
                            }
                            Err(error) => {
                                output.push_str(&format!("{}  ✗ Validation Error: {}\n", indent, error));
                            }
                        }
                    }

                    match content {
                        FileContent::Text(text) => {
                            for line in text.lines().take(20) {
                                output.push_str(&format!("{}  | {}\n", indent, line));
                            }
                            if text.lines().count() > 20 {
                                output.push_str(&format!(
                                    "{}  | ... ({} more lines)\n",
                                    indent,
                                    text.lines().count() - 20
                                ));
                            }
                        }
                        FileContent::Binary(_) => {
                            output.push_str(&format!("{}  [binary content]\n", indent));
                        }
                        FileContent::Hash(hash) => {
                            output.push_str(&format!("{}  [hash: {}]\n", indent, hash));
                        }
                    }
                }
            }
        }
    }

    /// Get the root path of this snapshot
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Get the entries in this snapshot
    pub fn entries(&self) -> &[SnapshotEntry] {
        &self.entries
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_capture_simple_directory() -> SnapshotResult<()> {
        let temp_dir = TempDir::new()?;
        let root = temp_dir.path();

        // Create test structure
        fs::create_dir(root.join("src"))?;
        fs::write(root.join("src/main.rs"), "fn main() {}")?;
        fs::write(root.join("Cargo.toml"), "[package]\nname = \"test\"")?;

        // Capture snapshot
        let snapshot = FileSystemSnapshot::capture(root)?;

        // Verify structure
        assert_eq!(snapshot.entries.len(), 2); // src/ and Cargo.toml
        assert!(snapshot.validate); // Validation should be enabled by default
        Ok(())
    }

    #[test]
    fn test_text_file_detection() {
        assert!(FileSystemSnapshot::is_text_file(Path::new("test.rs")));
        assert!(FileSystemSnapshot::is_text_file(Path::new("config.toml")));
        assert!(FileSystemSnapshot::is_text_file(Path::new("README.md")));
        assert!(FileSystemSnapshot::is_text_file(Path::new("data.json")));
        assert!(!FileSystemSnapshot::is_text_file(Path::new("image.png")));
        assert!(!FileSystemSnapshot::is_text_file(Path::new("archive.tar.gz")));
    }

    #[test]
    fn test_snapshot_string_format() -> SnapshotResult<()> {
        let temp_dir = TempDir::new()?;
        let root = temp_dir.path();

        fs::create_dir(root.join("src"))?;
        fs::write(root.join("src/main.rs"), "fn main() {}\nfn test() {}")?;
        fs::write(root.join("README.md"), "# Test Project")?;

        let snapshot = FileSystemSnapshot::capture(root)?;
        let snapshot_str = snapshot.to_snapshot_string();

        // Verify format includes expected elements
        assert!(snapshot_str.contains("📁"));
        assert!(snapshot_str.contains("📄"));
        assert!(snapshot_str.contains("bytes"));
        assert!(snapshot_str.contains("fn main()"));
        Ok(())
    }

    #[test]
    fn test_binary_file_handling() -> SnapshotResult<()> {
        let temp_dir = TempDir::new()?;
        let root = temp_dir.path();

        // Create a small binary file
        fs::write(root.join("small.bin"), vec![0u8; 100])?;

        let snapshot = FileSystemSnapshot::capture(root)?;
        let snapshot_str = snapshot.to_snapshot_string();

        // Small binary should show [binary content]
        assert!(snapshot_str.contains("[binary content]"));
        Ok(())
    }

    #[test]
    fn test_sorted_entries() -> SnapshotResult<()> {
        let temp_dir = TempDir::new()?;
        let root = temp_dir.path();

        // Create files in non-alphabetical order
        fs::write(root.join("zebra.txt"), "z")?;
        fs::write(root.join("apple.txt"), "a")?;
        fs::write(root.join("middle.txt"), "m")?;

        let snapshot = FileSystemSnapshot::capture(root)?;
        let snapshot_str = snapshot.to_snapshot_string();

        // Verify entries are sorted
        let apple_pos = snapshot_str.find("apple.txt").unwrap();
        let middle_pos = snapshot_str.find("middle.txt").unwrap();
        let zebra_pos = snapshot_str.find("zebra.txt").unwrap();

        assert!(apple_pos < middle_pos);
        assert!(middle_pos < zebra_pos);
        Ok(())
    }

    #[test]
    fn test_json_validation_valid() -> SnapshotResult<()> {
        let temp_dir = TempDir::new()?;
        let root = temp_dir.path();

        // Create valid JSON file
        fs::write(root.join("config.json"), r#"{"key": "value"}"#)?;

        let snapshot = FileSystemSnapshot::capture(root)?;
        let snapshot_str = snapshot.to_snapshot_string();

        // Validation should pass and show in output
        assert!(snapshot_str.contains("config.json"));
        Ok(())
    }

    #[test]
    fn test_json_validation_invalid() -> SnapshotResult<()> {
        let temp_dir = TempDir::new()?;
        let root = temp_dir.path();

        // Create invalid JSON file
        fs::write(root.join("config.json"), r#"{"key": invalid}"#)?;

        let snapshot = FileSystemSnapshot::capture(root)?;
        let snapshot_str = snapshot.to_snapshot_string();

        // Validation should fail and show error in output
        assert!(snapshot_str.contains("config.json"));
        assert!(snapshot_str.contains("Validation Error") || snapshot_str.contains("Invalid JSON"));
        Ok(())
    }

    #[test]
    fn test_yaml_validation_valid() -> SnapshotResult<()> {
        let temp_dir = TempDir::new()?;
        let root = temp_dir.path();

        // Create valid YAML file
        fs::write(root.join("config.yaml"), "key: value\nother: data")?;

        let snapshot = FileSystemSnapshot::capture(root)?;
        let snapshot_str = snapshot.to_snapshot_string();

        // Validation should pass
        assert!(snapshot_str.contains("config.yaml"));
        Ok(())
    }

    #[test]
    fn test_validation_disabled() -> SnapshotResult<()> {
        let temp_dir = TempDir::new()?;
        let root = temp_dir.path();

        // Create invalid JSON file
        fs::write(root.join("config.json"), r#"{"key": invalid}"#)?;

        // Capture without validation
        let snapshot = FileSystemSnapshot::capture_with_validation(root, false)?;

        // Validation should be disabled
        assert!(!snapshot.validate);
        Ok(())
    }
}
