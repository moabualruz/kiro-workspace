//! Verification engine for generated content

use crate::website_generator::error::{Error, Result};
use crate::website_generator::models::WebsiteStructure;
use std::fs;
use std::path::Path;

/// Verification engine
///
/// Responsible for verifying generated website content.
#[derive(Debug, Clone)]
pub struct VerificationEngine;

impl VerificationEngine {
    /// Create a new verification engine
    pub fn new() -> Self {
        Self
    }

    /// Verify Markdown syntax in generated files
    ///
    /// # Arguments
    ///
    /// * `structure` - Website directory structure
    ///
    /// # Returns
    ///
    /// Ok if all Markdown files are valid, Err otherwise
    pub fn verify_markdown_syntax(&self, structure: &WebsiteStructure) -> Result<()> {
        self.verify_markdown_in_directory(&structure.docs_dir)?;
        Ok(())
    }

    /// Verify all internal links point to existing files
    ///
    /// # Arguments
    ///
    /// * `structure` - Website directory structure
    ///
    /// # Returns
    ///
    /// Ok if all links are valid, Err otherwise
    pub fn verify_links(&self, structure: &WebsiteStructure) -> Result<()> {
        self.verify_links_in_directory(&structure.docs_dir)?;
        Ok(())
    }

    /// Verify code examples in generated files
    ///
    /// # Arguments
    ///
    /// * `structure` - Website directory structure
    ///
    /// # Returns
    ///
    /// Ok if all code examples are valid, Err otherwise
    pub fn verify_code_examples(&self, structure: &WebsiteStructure) -> Result<()> {
        self.verify_code_in_directory(&structure.docs_dir)?;
        Ok(())
    }

    /// Verify Markdown files in a directory
    fn verify_markdown_in_directory(&self, dir: &Path) -> Result<()> {
        if !dir.exists() {
            return Ok(());
        }

        for entry in fs::read_dir(dir)
            .map_err(|e| Error::MarkdownValidation(format!("Failed to read directory: {}", e)))?
        {
            let entry = entry
                .map_err(|e| Error::MarkdownValidation(format!("Failed to read entry: {}", e)))?;
            let path = entry.path();

            if path.is_dir() {
                self.verify_markdown_in_directory(&path)?;
            } else if path.extension().is_some_and(|ext| ext == "md") {
                self.verify_markdown_file(&path)?;
            }
        }

        Ok(())
    }

    /// Verify a single Markdown file
    fn verify_markdown_file(&self, path: &Path) -> Result<()> {
        let content = fs::read_to_string(path).map_err(|e| {
            Error::MarkdownValidation(format!("Failed to read file {}: {}", path.display(), e))
        })?;

        // Basic Markdown validation
        if content.is_empty() {
            return Err(Error::MarkdownValidation(format!(
                "File is empty: {}",
                path.display()
            )));
        }

        // Check for basic Markdown structure
        let has_heading = content.lines().any(|line| line.starts_with('#'));
        if !has_heading {
            return Err(Error::MarkdownValidation(format!(
                "File has no headings: {}",
                path.display()
            )));
        }

        Ok(())
    }

    /// Verify links in a directory
    fn verify_links_in_directory(&self, dir: &Path) -> Result<()> {
        if !dir.exists() {
            return Ok(());
        }

        for entry in fs::read_dir(dir)
            .map_err(|e| Error::LinkValidation(format!("Failed to read directory: {}", e)))?
        {
            let entry =
                entry.map_err(|e| Error::LinkValidation(format!("Failed to read entry: {}", e)))?;
            let path = entry.path();

            if path.is_dir() {
                self.verify_links_in_directory(&path)?;
            } else if path.extension().is_some_and(|ext| ext == "md") {
                self.verify_links_in_file(&path, dir)?;
            }
        }

        Ok(())
    }

    /// Verify links in a single file
    fn verify_links_in_file(&self, file_path: &Path, base_dir: &Path) -> Result<()> {
        let content = fs::read_to_string(file_path).map_err(|e| {
            Error::LinkValidation(format!(
                "Failed to read file {}: {}",
                file_path.display(),
                e
            ))
        })?;

        // Find all markdown links: [text](path)
        for line in content.lines() {
            if let Some(start) = line.find("](") {
                if let Some(end) = line[start + 2..].find(')') {
                    let link = &line[start + 2..start + 2 + end];

                    // Skip external links
                    if link.starts_with("http://") || link.starts_with("https://") {
                        continue;
                    }

                    // Skip anchor-only links
                    if link.starts_with('#') {
                        continue;
                    }

                    // Check if file exists
                    let target_path = if let Some(stripped) = link.strip_prefix('/') {
                        base_dir.join(stripped)
                    } else {
                        file_path.parent().unwrap_or(base_dir).join(link)
                    };

                    if !target_path.exists() {
                        return Err(Error::LinkValidation(format!(
                            "Link target does not exist: {} (referenced in {})",
                            link,
                            file_path.display()
                        )));
                    }
                }
            }
        }

        Ok(())
    }

    /// Verify code examples in a directory
    fn verify_code_in_directory(&self, dir: &Path) -> Result<()> {
        if !dir.exists() {
            return Ok(());
        }

        for entry in fs::read_dir(dir)
            .map_err(|e| Error::CodeValidation(format!("Failed to read directory: {}", e)))?
        {
            let entry =
                entry.map_err(|e| Error::CodeValidation(format!("Failed to read entry: {}", e)))?;
            let path = entry.path();

            if path.is_dir() {
                self.verify_code_in_directory(&path)?;
            } else if path.extension().is_some_and(|ext| ext == "md") {
                self.verify_code_in_file(&path)?;
            }
        }

        Ok(())
    }

    /// Verify code examples in a single file
    fn verify_code_in_file(&self, file_path: &Path) -> Result<()> {
        let content = fs::read_to_string(file_path).map_err(|e| {
            Error::CodeValidation(format!(
                "Failed to read file {}: {}",
                file_path.display(),
                e
            ))
        })?;

        let mut in_code_block = false;
        let mut code_block_lang = String::new();
        let mut code_block_content = String::new();

        for line in content.lines() {
            if line.starts_with("```") {
                if in_code_block {
                    // End of code block
                    self.verify_code_block(&code_block_lang, &code_block_content, file_path)?;
                    in_code_block = false;
                    code_block_lang.clear();
                    code_block_content.clear();
                } else {
                    // Start of code block
                    in_code_block = true;
                    if let Some(lang) = line.strip_prefix("```") {
                        code_block_lang = lang.trim().to_string();
                    }
                }
            } else if in_code_block {
                code_block_content.push_str(line);
                code_block_content.push('\n');
            }
        }

        Ok(())
    }

    /// Verify a code block
    fn verify_code_block(&self, _language: &str, _content: &str, _file_path: &Path) -> Result<()> {
        // Basic validation - just check that code block is not empty
        if _content.trim().is_empty() {
            return Err(Error::CodeValidation(format!(
                "Empty code block in {}",
                _file_path.display()
            )));
        }

        Ok(())
    }
}

impl Default for VerificationEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::Write;
    use tempfile::TempDir;

    #[test]
    fn test_verify_markdown_syntax() {
        let temp_dir = TempDir::new().unwrap();
        let structure = WebsiteStructure::new(temp_dir.path().to_path_buf());
        fs::create_dir_all(&structure.docs_dir).unwrap();

        let test_file = structure.docs_dir.join("test.md");
        let mut file = File::create(&test_file).unwrap();
        file.write_all(b"# Test\n\nThis is a test.").unwrap();

        let engine = VerificationEngine::new();
        assert!(engine.verify_markdown_syntax(&structure).is_ok());
    }

    #[test]
    fn test_verify_links() {
        let temp_dir = TempDir::new().unwrap();
        let structure = WebsiteStructure::new(temp_dir.path().to_path_buf());
        fs::create_dir_all(&structure.docs_dir).unwrap();

        let test_file = structure.docs_dir.join("test.md");
        let mut file = File::create(&test_file).unwrap();
        file.write_all(b"# Test\n\n[Link](https://example.com)")
            .unwrap();

        let engine = VerificationEngine::new();
        assert!(engine.verify_links(&structure).is_ok());
    }

    #[test]
    fn test_verify_code_examples() {
        let temp_dir = TempDir::new().unwrap();
        let structure = WebsiteStructure::new(temp_dir.path().to_path_buf());
        fs::create_dir_all(&structure.docs_dir).unwrap();

        let test_file = structure.docs_dir.join("test.md");
        let mut file = File::create(&test_file).unwrap();
        file.write_all(b"# Test\n\n```bash\necho hello\n```")
            .unwrap();

        let engine = VerificationEngine::new();
        assert!(engine.verify_code_examples(&structure).is_ok());
    }
}
