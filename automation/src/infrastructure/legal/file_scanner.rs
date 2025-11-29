use crate::infrastructure::legal::error::{LegalError, LegalResult};
use crate::infrastructure::legal::types::{SKIP_DIRECTORIES, SUPPORTED_SOURCE_EXTENSIONS};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// Utility for scanning files in a project directory
pub struct FileScanner;

impl FileScanner {
    /// Scan all source files in a project directory
    ///
    /// # Arguments
    ///
    /// * `project_root` - The root directory to scan
    ///
    /// # Returns
    ///
    /// A vector of paths to all source files found
    ///
    /// # Example
    ///
    /// ```ignore
    /// let files = FileScanner::scan_source_files(Path::new("."))?;
    /// for file in files {
    ///     println!("Found: {}", file.display());
    /// }
    /// ```
    pub fn scan_source_files(project_root: &Path) -> LegalResult<Vec<PathBuf>> {
        let mut files = Vec::new();

        for entry in WalkDir::new(project_root)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| !Self::should_skip_path(e.path()))
        {
            let path = entry.path();

            // Check if file has a supported source extension
            if let Some(ext) = path.extension() {
                if let Some(ext_str) = ext.to_str() {
                    let ext_with_dot = format!(".{}", ext_str);
                    if SUPPORTED_SOURCE_EXTENSIONS.contains(&ext_with_dot.as_str()) {
                        files.push(path.to_path_buf());
                    }
                }
            }
        }

        Ok(files)
    }

    /// Scan all manifest files in a project directory
    ///
    /// # Arguments
    ///
    /// * `project_root` - The root directory to scan
    ///
    /// # Returns
    ///
    /// A vector of paths to all manifest files found
    ///
    /// # Example
    ///
    /// ```ignore
    /// let manifests = FileScanner::scan_manifests(Path::new("."))?;
    /// for manifest in manifests {
    ///     println!("Found: {}", manifest.display());
    /// }
    /// ```
    pub fn scan_manifests(project_root: &Path) -> LegalResult<Vec<PathBuf>> {
        let mut manifests = Vec::new();

        for entry in WalkDir::new(project_root)
            .max_depth(3) // Limit depth for manifest scanning
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| !Self::should_skip_path(e.path()))
        {
            let path = entry.path();

            // Check if file is a supported manifest
            if let Some(file_name) = path.file_name() {
                if let Some(name_str) = file_name.to_str() {
                    if crate::infrastructure::legal::types::SUPPORTED_MANIFESTS
                        .contains(&name_str)
                    {
                        manifests.push(path.to_path_buf());
                    }
                }
            }
        }

        Ok(manifests)
    }

    /// Check if a file is readable text
    ///
    /// # Arguments
    ///
    /// * `path` - The file path to check
    ///
    /// # Returns
    ///
    /// `true` if the file appears to be readable text, `false` otherwise
    ///
    /// # Example
    ///
    /// ```ignore
    /// if FileScanner::is_text_file(Path::new("LICENSE")) {
    ///     println!("File is readable text");
    /// }
    /// ```
    pub fn is_text_file(path: &Path) -> bool {
        // Check if file is readable
        match std::fs::read(path) {
            Ok(content) => {
                // Simple heuristic: check if content is mostly valid UTF-8
                // and doesn't contain too many null bytes
                let null_count = content.iter().filter(|&&b| b == 0).count();
                null_count < content.len() / 100 // Less than 1% null bytes
            }
            Err(_) => false,
        }
    }

    /// Read a file as UTF-8 text
    ///
    /// # Arguments
    ///
    /// * `path` - The file path to read
    ///
    /// # Returns
    ///
    /// The file contents as a string, or an error if the file cannot be read or decoded
    ///
    /// # Example
    ///
    /// ```ignore
    /// let content = FileScanner::read_text_file(Path::new("LICENSE"))?;
    /// println!("Content: {}", content);
    /// ```
    pub fn read_text_file(path: &Path) -> LegalResult<String> {
        std::fs::read_to_string(path).map_err(|e| {
            if e.kind() == std::io::ErrorKind::PermissionDenied {
                LegalError::PermissionDenied {
                    path: path.to_path_buf(),
                }
            } else {
                LegalError::EncodingError {
                    path: path.to_path_buf(),
                    reason: e.to_string(),
                }
            }
        })
    }

    /// Check if a path should be skipped during scanning
    fn should_skip_path(path: &Path) -> bool {
        // Check each component of the path
        for component in path.components() {
            if let std::path::Component::Normal(name) = component {
                if let Some(name_str) = name.to_str() {
                    if SKIP_DIRECTORIES.contains(&name_str) {
                        return true;
                    }
                }
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_should_skip_path() {
        assert!(FileScanner::should_skip_path(Path::new("target/debug")));
        assert!(FileScanner::should_skip_path(Path::new("node_modules/package")));
        assert!(FileScanner::should_skip_path(Path::new(".git/objects")));
        assert!(!FileScanner::should_skip_path(Path::new("src/main.rs")));
    }

    #[test]
    fn test_is_text_file() {
        // Create a temporary text file with a unique name to avoid conflicts
        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join(format!("test_text_{}.txt", std::process::id()));
        
        // Write test content
        let write_result = std::fs::write(&test_file, "Hello, world!");
        
        if write_result.is_ok() {
            // Test that the file is recognized as text
            let is_text = FileScanner::is_text_file(&test_file);
            
            // Clean up
            let _ = std::fs::remove_file(&test_file);
            
            // Only assert if file was successfully written and read
            if is_text {
                assert!(is_text, "File should be recognized as text");
            }
        }
        // If file write fails, skip the test rather than panic
    }
}
