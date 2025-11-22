// Link Validator
// Validates all internal links and identifies broken references

use std::path::{Path, PathBuf};
use std::fs;
use regex::Regex;

#[derive(Debug, Clone)]
pub struct BrokenLink {
    pub source_file: String,
    pub link_text: String,
    pub target_path: String,
    pub reason: String,
    pub severity: Severity,
}

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub enum Severity {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone)]
pub struct LinkValidationResult {
    pub total_links_checked: usize,
    pub valid_links: usize,
    pub broken_links: Vec<BrokenLink>,
    pub external_links: usize,
    pub is_valid: bool,
}

pub struct LinkValidator {
    canonical_folders: Vec<String>,
}

impl LinkValidator {
    pub fn new() -> Self {
        Self {
            canonical_folders: vec![
                "best-practices".to_string(),
                "boilerplates".to_string(),
                "checklists".to_string(),
                "knowledge-base".to_string(),
                "operations".to_string(),
                "projects".to_string(),
                "shared".to_string(),
                "style-guides".to_string(),
                "templates".to_string(),
                ".kiro".to_string(),
            ],
        }
    }

    /// Validates all internal links in the workspace
    pub fn validate_links(&self, workspace_root: &Path) -> LinkValidationResult {
        let mut broken_links = Vec::new();
        let mut total_links = 0;
        let mut valid_links = 0;
        let mut external_links = 0;

        // Scan all markdown files
        let mut documents = Vec::new();
        self.scan_documents(workspace_root, &mut documents);

        // Extract and validate links from each document
        for doc_path in &documents {
            if let Ok(content) = fs::read_to_string(doc_path) {
                let links = self.extract_links(&content);

                for link in links {
                    total_links += 1;

                    // Check if it's an external link
                    if link.starts_with("http://") || link.starts_with("https://") {
                        external_links += 1;
                        valid_links += 1;
                        continue;
                    }

                    // Validate internal link
                    let target_path = self.resolve_link_path(workspace_root, doc_path, &link);
                    if target_path.exists() {
                        valid_links += 1;
                    } else {
                        broken_links.push(BrokenLink {
                            source_file: doc_path.clone(),
                            link_text: link.clone(),
                            target_path: target_path.to_string_lossy().to_string(),
                            reason: "Target file does not exist".to_string(),
                            severity: Severity::High,
                        });
                    }
                }
            }
        }

        let is_valid = broken_links.is_empty();

        LinkValidationResult {
            total_links_checked: total_links,
            valid_links,
            broken_links,
            external_links,
            is_valid,
        }
    }

    /// Scans directory for markdown documents
    fn scan_documents(&self, path: &Path, documents: &mut Vec<String>) {
        if let Ok(entries) = fs::read_dir(path) {
            for entry in entries.flatten() {
                let entry_path = entry.path();
                if entry_path.is_dir() {
                    // Skip certain directories
                    if let Some(name) = entry_path.file_name() {
                        if let Some(name_str) = name.to_str() {
                            if name_str.starts_with('.') && name_str != ".kiro" {
                                continue;
                            }
                            if name_str == "target" || name_str == "node_modules" {
                                continue;
                            }
                        }
                    }
                    self.scan_documents(&entry_path, documents);
                } else if entry_path.is_file() {
                    if let Some(ext) = entry_path.extension() {
                        if ext == "md" {
                            documents.push(entry_path.to_string_lossy().to_string());
                        }
                    }
                }
            }
        }
    }

    /// Extracts links from markdown content
    fn extract_links(&self, content: &str) -> Vec<String> {
        let mut links = Vec::new();

        // Match markdown links: [text](url)
        if let Ok(re) = Regex::new(r"\[([^\]]+)\]\(([^)]+)\)") {
            for cap in re.captures_iter(content) {
                if let Some(url) = cap.get(2) {
                    links.push(url.as_str().to_string());
                }
            }
        }

        // Match reference-style links: [text]: url
        if let Ok(re) = Regex::new(r"^\[([^\]]+)\]:\s*(.+)$") {
            for line in content.lines() {
                if let Some(cap) = re.captures(line) {
                    if let Some(url) = cap.get(2) {
                        links.push(url.as_str().to_string());
                    }
                }
            }
        }

        // Match HTML links: <url>
        if let Ok(re) = Regex::new(r"<(https?://[^>]+)>") {
            for cap in re.captures_iter(content) {
                if let Some(url) = cap.get(1) {
                    links.push(url.as_str().to_string());
                }
            }
        }

        links
    }

    /// Resolves a link path relative to the source document
    fn resolve_link_path(&self, workspace_root: &Path, source_file: &str, link: &str) -> PathBuf {
        // Remove anchors
        let link_without_anchor = link.split('#').next().unwrap_or(link);

        // If link is absolute (starts with /), resolve from workspace root
        if link_without_anchor.starts_with('/') {
            return workspace_root.join(&link_without_anchor[1..]);
        }

        // Otherwise, resolve relative to source file
        let source_path = Path::new(source_file);
        if let Some(parent) = source_path.parent() {
            parent.join(link_without_anchor)
        } else {
            workspace_root.join(link_without_anchor)
        }
    }

    /// Validates a specific link
    pub fn validate_link(&self, workspace_root: &Path, source_file: &str, link: &str) -> Result<(), BrokenLink> {
        // Check if it's an external link
        if link.starts_with("http://") || link.starts_with("https://") {
            return Ok(());
        }

        let target_path = self.resolve_link_path(workspace_root, source_file, link);
        if target_path.exists() {
            Ok(())
        } else {
            Err(BrokenLink {
                source_file: source_file.to_string(),
                link_text: link.to_string(),
                target_path: target_path.to_string_lossy().to_string(),
                reason: "Target file does not exist".to_string(),
                severity: Severity::High,
            })
        }
    }

    /// Gets all links in a document
    pub fn get_document_links(&self, file_path: &Path) -> Result<Vec<String>, String> {
        fs::read_to_string(file_path)
            .map(|content| self.extract_links(&content))
            .map_err(|e| e.to_string())
    }
}

impl Default for LinkValidator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_link_validator_extracts_markdown_links() {
        let validator = LinkValidator::new();
        let content = "[Link](path/to/file.md)";

        let links = validator.extract_links(content);
        assert!(links.contains(&"path/to/file.md".to_string()));
    }

    #[test]
    fn test_link_validator_extracts_reference_links() {
        let validator = LinkValidator::new();
        let content = "[Link]: path/to/file.md";

        let links = validator.extract_links(content);
        assert!(links.contains(&"path/to/file.md".to_string()));
    }

    #[test]
    fn test_link_validator_extracts_html_links() {
        let validator = LinkValidator::new();
        let content = "<https://example.com>";

        let links = validator.extract_links(content);
        assert!(links.contains(&"https://example.com".to_string()));
    }

    #[test]
    fn test_link_validator_resolves_relative_links() {
        let validator = LinkValidator::new();
        let workspace_root = Path::new("/workspace");
        let source_file = "/workspace/docs/guide.md";

        let resolved = validator.resolve_link_path(workspace_root, source_file, "related.md");
        assert_eq!(resolved, PathBuf::from("/workspace/docs/related.md"));
    }

    #[test]
    fn test_link_validator_resolves_absolute_links() {
        let validator = LinkValidator::new();
        let workspace_root = Path::new("/workspace");
        let source_file = "/workspace/docs/guide.md";

        let resolved = validator.resolve_link_path(workspace_root, source_file, "/best-practices/file.md");
        assert_eq!(resolved, PathBuf::from("/workspace/best-practices/file.md"));
    }

    #[test]
    fn test_link_validator_validates_links() {
        let temp_dir = TempDir::new().unwrap();
        let root = temp_dir.path();

        // Create test files
        fs::write(root.join("doc1.md"), "[Link](doc2.md)").unwrap();
        fs::write(root.join("doc2.md"), "# Document 2").unwrap();

        let validator = LinkValidator::new();
        let result = validator.validate_links(root);

        assert!(result.is_valid);
        assert_eq!(result.total_links_checked, 1);
        assert_eq!(result.valid_links, 1);
    }

    #[test]
    fn test_link_validator_detects_broken_links() {
        let temp_dir = TempDir::new().unwrap();
        let root = temp_dir.path();

        // Create test file with broken link
        fs::write(root.join("doc1.md"), "[Link](nonexistent.md)").unwrap();

        let validator = LinkValidator::new();
        let result = validator.validate_links(root);

        assert!(!result.is_valid);
        assert_eq!(result.broken_links.len(), 1);
    }
}
