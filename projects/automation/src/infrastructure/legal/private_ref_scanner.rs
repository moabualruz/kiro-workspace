use crate::infrastructure::legal::error::{LegalError, LegalResult};
use crate::infrastructure::legal::file_scanner::FileScanner;
use crate::infrastructure::legal::traits::PrivateRefScanner;
use crate::infrastructure::legal::types::{
    PrivateReference, SKIP_DIRECTORIES, SUPPORTED_SOURCE_EXTENSIONS,
};
use regex::Regex;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Pattern definition for private reference detection
#[derive(Debug, Clone)]
struct PrivatePattern {
    name: String,
    pattern: Regex,
}

/// Implementation of private reference scanner
pub struct PrivateRefScannerImpl {
    patterns: Vec<PrivatePattern>,
}

impl PrivateRefScannerImpl {
    /// Create a new private reference scanner with default patterns
    pub fn new() -> LegalResult<Self> {
        let patterns = vec![
            // Internal URLs and domains
            PrivatePattern {
                name: "internal_domain".to_string(),
                pattern: Regex::new(r"(?i)internal\.[a-z0-9\-\.]+\.com").map_err(|e| {
                    LegalError::PatternError {
                        reason: e.to_string(),
                    }
                })?,
            },
            // Private IP addresses (10.x.x.x, 172.16-31.x.x, 192.168.x.x)
            PrivatePattern {
                name: "private_ip".to_string(),
                pattern: Regex::new(
                    r"192\.168\.\d+\.\d+|10\.\d+\.\d+\.\d+|172\.(?:1[6-9]|2[0-9]|3[01])\.\d+\.\d+",
                )
                .map_err(|e| LegalError::PatternError {
                    reason: e.to_string(),
                })?,
            },
            // Internal API endpoints
            PrivatePattern {
                name: "internal_endpoint".to_string(),
                pattern: Regex::new(r"/(?:internal|admin|private|secret)/").map_err(|e| {
                    LegalError::PatternError {
                        reason: e.to_string(),
                    }
                })?,
            },
            // Internal service names
            PrivatePattern {
                name: "internal_service".to_string(),
                pattern: Regex::new(r"(?:internal|private)-(?:api|service|backend|gateway)")
                    .map_err(|e| LegalError::PatternError {
                        reason: e.to_string(),
                    })?,
            },
            // Localhost references with non-standard ports
            PrivatePattern {
                name: "localhost_reference".to_string(),
                pattern: Regex::new(r"localhost:\d{4,5}").map_err(|e| {
                    LegalError::PatternError {
                        reason: e.to_string(),
                    }
                })?,
            },
            // AWS internal endpoints
            PrivatePattern {
                name: "aws_internal".to_string(),
                pattern: Regex::new(
                    r"(?:internal|private)[a-z0-9\-]*\.(?:ec2|rds|elasticache)\.amazonaws\.com",
                )
                .map_err(|e| LegalError::PatternError {
                    reason: e.to_string(),
                })?,
            },
        ];

        Ok(PrivateRefScannerImpl { patterns })
    }

    /// Create a scanner with custom patterns
    pub fn with_patterns(patterns: Vec<(String, String)>) -> LegalResult<Self> {
        let mut compiled_patterns = Vec::new();

        for (name, pattern_str) in patterns {
            let regex = Regex::new(&pattern_str).map_err(|e| LegalError::PatternError {
                reason: format!("Invalid pattern '{}': {}", name, e),
            })?;
            compiled_patterns.push(PrivatePattern {
                name,
                pattern: regex,
            });
        }

        Ok(PrivateRefScannerImpl {
            patterns: compiled_patterns,
        })
    }

    /// Scan a single file for private references
    fn scan_file(&self, file_path: &Path) -> LegalResult<Vec<PrivateReference>> {
        let content = fs::read_to_string(file_path)
            .map_err(|e| LegalError::FileReadError(file_path.to_path_buf(), e.to_string()))?;

        let mut references = Vec::new();

        for (line_num, line) in content.lines().enumerate() {
            for pattern in &self.patterns {
                if pattern.pattern.is_match(line) {
                    references.push(PrivateReference {
                        file: file_path.to_path_buf(),
                        line: line_num + 1,
                        pattern_type: pattern.name.clone(),
                        content: line.trim().to_string(),
                    });
                }
            }
        }

        Ok(references)
    }

    /// Check if a file should be scanned
    fn should_scan_file(path: &Path) -> bool {
        // Check if it's a file
        if !path.is_file() {
            return false;
        }

        // Check extension for source files
        if let Some(ext) = path.extension() {
            if let Some(ext_str) = ext.to_str() {
                let ext_with_dot = format!(".{}", ext_str);
                if SUPPORTED_SOURCE_EXTENSIONS.contains(&ext_with_dot.as_str()) {
                    return true;
                }
            }
        }

        Self::is_config_file(path)
    }

    /// Check if a file is a configuration file that should be scanned
    fn is_config_file(path: &Path) -> bool {
        if let Some(file_name) = path.file_name() {
            if let Some(name_str) = file_name.to_str() {
                // Check for specific config file names
                if matches!(
                    name_str,
                    "Dockerfile"
                        | "docker-compose.yml"
                        | "docker-compose.yaml"
                        | ".env"
                        | ".env.example"
                        | "config.yml"
                        | "config.yaml"
                        | "settings.json"
                        | "appsettings.json"
                        | ".gitlab-ci.yml"
                        | "Makefile"
                        | "Jenkinsfile"
                ) {
                    return true;
                }

                // Also scan JSON and YAML files in general
                if let Some(ext) = path.extension() {
                    if let Some(ext_str) = ext.to_str() {
                        return matches!(ext_str, "json" | "yaml" | "yml");
                    }
                }
            }
        }
        false
    }

    /// Check if a directory should be skipped
    fn should_skip_directory(path: &Path) -> bool {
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

impl Default for PrivateRefScannerImpl {
    fn default() -> Self {
        Self::new().expect("Failed to create default PrivateRefScannerImpl")
    }
}

impl PrivateRefScanner for PrivateRefScannerImpl {
    fn scan_private_refs(&self, project_root: &Path) -> LegalResult<Vec<PrivateReference>> {
        let source_files = FileScanner::scan_source_files(project_root)?;
        let mut all_references = Vec::new();

        for path in source_files {
            if Self::should_scan_file(&path) {
                let references = self.scan_file(&path)?;
                all_references.extend(references);
            }
        }

        // Also scan configuration files
        for entry in walkdir::WalkDir::new(project_root)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| !Self::should_skip_directory(e.path()))
        {
            let path = entry.path();
            if path.is_file() && Self::is_config_file(path) {
                let references = self.scan_file(path)?;
                all_references.extend(references);
            }
        }

        // Sort by file path and line number for consistent output
        all_references.sort_by(|a, b| a.file.cmp(&b.file).then_with(|| a.line.cmp(&b.line)));

        Ok(all_references)
    }

    fn remove_private_refs(&self, project_root: &Path) -> LegalResult<Vec<PrivateReference>> {
        // First, scan to find all private references
        let references = self.scan_private_refs(project_root)?;

        if references.is_empty() {
            return Ok(Vec::new());
        }

        // Group references by file for efficient processing
        let mut refs_by_file: HashMap<PathBuf, Vec<&PrivateReference>> = HashMap::new();
        for reference in &references {
            refs_by_file
                .entry(reference.file.clone())
                .or_default()
                .push(reference);
        }

        let mut removed_refs = Vec::new();

        // Process each file
        for (file_path, file_refs) in refs_by_file {
            let content = fs::read_to_string(&file_path)
                .map_err(|e| LegalError::FileReadError(file_path.clone(), e.to_string()))?;

            let mut modified_content = content.clone();
            let mut replacements_made = false;

            // Sort references by line number in reverse order to maintain line numbers during replacement
            let mut sorted_refs = file_refs.clone();
            sorted_refs.sort_by_key(|a| std::cmp::Reverse(a.line));

            for reference in sorted_refs {
                let lines: Vec<&str> = modified_content.lines().collect();

                if reference.line > 0 && reference.line <= lines.len() {
                    let line_idx = reference.line - 1;
                    let line = lines[line_idx];

                    // Find and replace the matched pattern with a generic placeholder
                    let mut modified_line = line.to_string();
                    for pattern in &self.patterns {
                        if pattern.name == reference.pattern_type {
                            modified_line = pattern
                                .pattern
                                .replace_all(&modified_line, "[REDACTED]")
                                .to_string();
                            replacements_made = true;
                            break;
                        }
                    }

                    // Reconstruct the file content
                    let mut new_lines = lines.clone();
                    new_lines[line_idx] = &modified_line;
                    modified_content = new_lines.join("\n");
                    if !content.ends_with('\n') && modified_content.ends_with('\n') {
                        modified_content.pop();
                    }
                }
            }

            // Write back the modified content if changes were made
            if replacements_made {
                fs::write(&file_path, &modified_content)
                    .map_err(|e| LegalError::FileWriteError(file_path.clone(), e.to_string()))?;

                removed_refs.extend(file_refs.iter().map(|r| (*r).clone()));
            }
        }

        Ok(removed_refs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_scanner_creation() {
        let scanner = PrivateRefScannerImpl::new();
        assert!(scanner.is_ok());
        let scanner = scanner.unwrap();
        assert!(!scanner.patterns.is_empty());
    }

    #[test]
    fn test_detect_internal_domain() -> LegalResult<()> {
        let temp_dir = TempDir::new()
            .map_err(|e| LegalError::FileReadError(PathBuf::from("temp"), e.to_string()))?;
        let test_file = temp_dir.path().join("test.rs");
        fs::write(
            &test_file,
            "let url = \"https://internal.company.com/api\";",
        )
        .map_err(|e| LegalError::FileWriteError(test_file.clone(), e.to_string()))?;

        let scanner = PrivateRefScannerImpl::new()?;
        let references = scanner.scan_private_refs(temp_dir.path())?;

        assert!(!references.is_empty());
        assert_eq!(references[0].pattern_type, "internal_domain");
        Ok(())
    }

    #[test]
    fn test_detect_private_ip() -> LegalResult<()> {
        let temp_dir = TempDir::new()
            .map_err(|e| LegalError::FileReadError(PathBuf::from("temp"), e.to_string()))?;
        let test_file = temp_dir.path().join("config.json");
        fs::write(&test_file, r#"{"host": "192.168.1.100", "port": 8080}"#)
            .map_err(|e| LegalError::FileWriteError(test_file.clone(), e.to_string()))?;

        let scanner = PrivateRefScannerImpl::new()?;
        let references = scanner.scan_private_refs(temp_dir.path())?;

        assert!(!references.is_empty());
        assert_eq!(references[0].pattern_type, "private_ip");
        Ok(())
    }

    #[test]
    fn test_detect_internal_endpoint() -> LegalResult<()> {
        let temp_dir = TempDir::new()
            .map_err(|e| LegalError::FileReadError(PathBuf::from("temp"), e.to_string()))?;
        let test_file = temp_dir.path().join("api.ts");
        fs::write(&test_file, "const endpoint = '/internal/admin/users';")
            .map_err(|e| LegalError::FileWriteError(test_file.clone(), e.to_string()))?;

        let scanner = PrivateRefScannerImpl::new()?;
        let references = scanner.scan_private_refs(temp_dir.path())?;

        assert!(!references.is_empty());
        assert_eq!(references[0].pattern_type, "internal_endpoint");
        Ok(())
    }

    #[test]
    fn test_no_false_positives() -> LegalResult<()> {
        let temp_dir = TempDir::new()
            .map_err(|e| LegalError::FileReadError(PathBuf::from("temp"), e.to_string()))?;
        let test_file = temp_dir.path().join("example.rs");
        fs::write(
            &test_file,
            "// Example code\nlet url = \"https://example.com\"; // Public domain",
        )
        .map_err(|e| LegalError::FileWriteError(test_file.clone(), e.to_string()))?;

        let scanner = PrivateRefScannerImpl::new()?;
        let references = scanner.scan_private_refs(temp_dir.path())?;

        // Should not detect public domains
        assert!(references.is_empty());
        Ok(())
    }

    #[test]
    fn test_remove_private_refs() -> LegalResult<()> {
        let temp_dir = TempDir::new()
            .map_err(|e| LegalError::FileReadError(PathBuf::from("temp"), e.to_string()))?;
        let test_file = temp_dir.path().join("config.py");
        fs::write(
            &test_file,
            "DATABASE_HOST = '192.168.1.50'\nAPI_URL = 'https://internal.company.com'",
        )
        .map_err(|e| LegalError::FileWriteError(test_file.clone(), e.to_string()))?;

        let scanner = PrivateRefScannerImpl::new()?;
        let removed = scanner.remove_private_refs(temp_dir.path())?;

        assert!(!removed.is_empty());

        // Verify the file was modified
        let modified_content = fs::read_to_string(&test_file)
            .map_err(|e| LegalError::FileReadError(test_file.clone(), e.to_string()))?;
        assert!(modified_content.contains("[REDACTED]"));
        assert!(!modified_content.contains("192.168.1.50"));
        assert!(!modified_content.contains("internal.company.com"));

        Ok(())
    }

    #[test]
    fn test_custom_patterns() -> LegalResult<()> {
        let custom_patterns = vec![(
            "api_key".to_string(),
            r#"api_key\s*=\s*['"].*['"]"#.to_string(),
        )];

        let scanner = PrivateRefScannerImpl::with_patterns(custom_patterns)?;
        assert_eq!(scanner.patterns.len(), 1);
        Ok(())
    }
}
