//! Link verification for generated documentation
//!
//! Verifies that all markdown links in documentation point to existing files
//! and that anchor links exist in target files.
//!
//! Implements Requirements F27-1.4

use crate::documentation::{DocumentationError, LinkResult, Result};
use regex::Regex;
use std::fs;
use std::path::{Path, PathBuf};

/// Verifies documentation links
///
/// Checks that all markdown links in documentation point to existing files
/// and that anchor links exist in target files.
pub struct LinkVerifier;

impl LinkVerifier {
    /// Create a new link verifier
    pub fn new() -> Self {
        Self
    }

    /// Extract all markdown links from a file
    ///
    /// Returns a vector of (link_text, link_target) tuples
    fn extract_links(content: &str) -> Vec<(String, String)> {
        let mut links = Vec::new();

        // Match markdown links: [text](url)
        if let Ok(re) = Regex::new(r"\[([^\]]+)\]\(([^)]+)\)") {
            for cap in re.captures_iter(content) {
                if let (Some(text), Some(target)) = (cap.get(1), cap.get(2)) {
                    links.push((text.as_str().to_string(), target.as_str().to_string()));
                }
            }
        }

        links
    }

    /// Resolve a relative link to an absolute path
    ///
    /// Handles relative paths like `../other/file.md` and `./file.md`
    fn resolve_link(base_dir: &Path, link: &str) -> PathBuf {
        // Remove anchor if present
        let link_without_anchor = link.split('#').next().unwrap_or(link);

        if link_without_anchor.is_empty() {
            // Anchor-only link
            return base_dir.to_path_buf();
        }

        if link_without_anchor.starts_with('/') {
            // Absolute path
            PathBuf::from(link_without_anchor)
        } else {
            // Relative path
            base_dir.join(link_without_anchor)
        }
    }

    /// Check if an anchor exists in a file
    ///
    /// Looks for markdown headers that match the anchor
    fn anchor_exists(file_path: &Path, anchor: &str) -> Result<bool> {
        if !file_path.exists() {
            return Ok(false);
        }

        let content = fs::read_to_string(file_path).map_err(|e| {
            DocumentationError::VerificationError(format!("Failed to read file: {}", e))
        })?;

        // Markdown processors derive an anchor from a header: lowercase, spaces to hyphens,
        // other punctuation dropped
        let wanted = anchor.to_lowercase();
        let has_header = content.lines().any(|line| {
            let text = line.trim_start().trim_start_matches('#');
            let is_header = line.trim_start().starts_with('#') && text.starts_with(' ');
            let slug: String = text
                .trim()
                .to_lowercase()
                .chars()
                .filter_map(|c| match c {
                    ' ' | '-' => Some('-'),
                    c if c.is_alphanumeric() || c == '_' => Some(c),
                    _ => None,
                })
                .collect();
            is_header && slug == wanted
        });
        if has_header {
            return Ok(true);
        }

        // Also check for exact anchor match (some markdown processors use this)
        Ok(content.contains(&format!("#{}", anchor)))
    }

    /// Verify a single link
    ///
    /// Returns a LinkResult indicating whether the link is valid
    pub fn verify_link(
        &self,
        base_dir: &Path,
        link_text: &str,
        link_target: &str,
    ) -> Result<LinkResult> {
        // Skip external links (http, https, ftp)
        if link_target.starts_with("http://")
            || link_target.starts_with("https://")
            || link_target.starts_with("ftp://")
        {
            return Ok(LinkResult {
                link_text: link_text.to_string(),
                link_target: link_target.to_string(),
                valid: true,
                error: None,
            });
        }

        // Check if link has an anchor
        if let Some(anchor_pos) = link_target.find('#') {
            let file_part = &link_target[..anchor_pos];
            let anchor_part = &link_target[anchor_pos + 1..];

            let target_path = Self::resolve_link(base_dir, file_part);

            if !target_path.exists() {
                return Ok(LinkResult {
                    link_text: link_text.to_string(),
                    link_target: link_target.to_string(),
                    valid: false,
                    error: Some(format!("Target file not found: {}", target_path.display())),
                });
            }

            // Check if anchor exists
            match Self::anchor_exists(&target_path, anchor_part) {
                Ok(true) => Ok(LinkResult {
                    link_text: link_text.to_string(),
                    link_target: link_target.to_string(),
                    valid: true,
                    error: None,
                }),
                Ok(false) => Ok(LinkResult {
                    link_text: link_text.to_string(),
                    link_target: link_target.to_string(),
                    valid: false,
                    error: Some(format!("Anchor not found: #{}", anchor_part)),
                }),
                Err(e) => Ok(LinkResult {
                    link_text: link_text.to_string(),
                    link_target: link_target.to_string(),
                    valid: false,
                    error: Some(e.to_string()),
                }),
            }
        } else {
            // No anchor, just check if file exists
            let target_path = Self::resolve_link(base_dir, link_target);

            if target_path.exists() {
                Ok(LinkResult {
                    link_text: link_text.to_string(),
                    link_target: link_target.to_string(),
                    valid: true,
                    error: None,
                })
            } else {
                Ok(LinkResult {
                    link_text: link_text.to_string(),
                    link_target: link_target.to_string(),
                    valid: false,
                    error: Some(format!("Target file not found: {}", target_path.display())),
                })
            }
        }
    }

    /// Verify all links in a file
    ///
    /// Returns a vector of LinkResult for each link found
    pub fn verify_file_links(&self, file_path: &Path) -> Result<Vec<LinkResult>> {
        if !file_path.exists() {
            return Ok(Vec::new());
        }

        let content = fs::read_to_string(file_path).map_err(|e| {
            DocumentationError::VerificationError(format!("Failed to read file: {}", e))
        })?;

        let base_dir = file_path.parent().unwrap_or_else(|| Path::new("."));
        let links = Self::extract_links(&content);

        let mut results = Vec::new();
        for (link_text, link_target) in links {
            let result = self.verify_link(base_dir, &link_text, &link_target)?;
            results.push(result);
        }

        Ok(results)
    }

    /// Verify all links in all documentation files
    ///
    /// Returns a vector of LinkResult for all links found in all files
    pub fn verify_all_links(&self, output_dir: &Path) -> Result<Vec<LinkResult>> {
        let mut all_results = Vec::new();

        // Check all markdown files in the output directory
        if let Ok(entries) = fs::read_dir(output_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().is_some_and(|ext| ext == "md") {
                    let results = self.verify_file_links(&path)?;
                    all_results.extend(results);
                }
            }
        }

        Ok(all_results)
    }
}

impl Default for LinkVerifier {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_link_verifier_creation() {
        let verifier = LinkVerifier::new();
        assert_eq!(std::mem::size_of_val(&verifier), 0);
    }

    #[test]
    fn test_extract_links() {
        let content = r#"
# Test

[Link 1](file1.md)
[Link 2](../other/file2.md)
[Link 3](file3.md#section)
"#;
        let links = LinkVerifier::extract_links(content);
        assert_eq!(links.len(), 3);
        assert_eq!(links[0].0, "Link 1");
        assert_eq!(links[0].1, "file1.md");
    }

    #[test]
    fn test_resolve_link_relative() {
        let base = Path::new("/docs");
        let link = "file.md";
        let resolved = LinkVerifier::resolve_link(base, link);
        assert_eq!(resolved, PathBuf::from("/docs/file.md"));
    }

    #[test]
    fn test_resolve_link_parent() {
        let base = Path::new("/docs/sub");
        let link = "../file.md";
        let resolved = LinkVerifier::resolve_link(base, link);
        // The resolved path should contain the parent directory reference
        // which will be resolved when the path is actually used
        let resolved_str = resolved.to_string_lossy().replace("\\", "/");
        assert!(resolved_str.contains("../file.md") || resolved_str.ends_with("file.md"));
    }

    #[test]
    fn test_resolve_link_with_anchor() {
        let base = Path::new("/docs");
        let link = "file.md#section";
        let resolved = LinkVerifier::resolve_link(base, link);
        assert_eq!(resolved, PathBuf::from("/docs/file.md"));
    }

    #[test]
    fn test_verify_link_external() {
        let verifier = LinkVerifier::new();
        let result = verifier
            .verify_link(Path::new("."), "Link", "https://example.com")
            .unwrap();
        assert!(result.valid);
    }

    #[test]
    fn test_verify_link_missing_file() {
        let verifier = LinkVerifier::new();
        let temp_dir = TempDir::new().unwrap();
        let result = verifier
            .verify_link(temp_dir.path(), "Link", "missing.md")
            .unwrap();
        assert!(!result.valid);
        assert!(result.error.is_some());
    }

    #[test]
    fn test_verify_link_existing_file() {
        let verifier = LinkVerifier::new();
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.md");
        fs::write(&file_path, "# Test").unwrap();

        let result = verifier
            .verify_link(temp_dir.path(), "Link", "test.md")
            .unwrap();
        assert!(result.valid);
    }

    #[test]
    fn test_verify_file_links() {
        let verifier = LinkVerifier::new();
        let temp_dir = TempDir::new().unwrap();

        // Create test files
        fs::write(temp_dir.path().join("file1.md"), "# File 1").unwrap();
        fs::write(temp_dir.path().join("file2.md"), "# File 2").unwrap();

        // Create a file with links
        let content = r#"
# Main

[Link to file1](file1.md)
[Link to file2](file2.md)
[Link to missing](missing.md)
"#;
        fs::write(temp_dir.path().join("main.md"), content).unwrap();

        let results = verifier
            .verify_file_links(&temp_dir.path().join("main.md"))
            .unwrap();
        assert_eq!(results.len(), 3);
        assert!(results[0].valid);
        assert!(results[1].valid);
        assert!(!results[2].valid);
    }
}
