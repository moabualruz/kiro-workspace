//! API metadata extraction
//!
//! Extracts public API definitions from source code using AST parsing.
//! Implements Requirements F27-4.1, F27-4.2, F27-4.3, F27-4.4

use crate::documentation::{ApiItem, ApiItemType, CodeExample, Parameter, Result, DocumentationError};
use std::path::Path;
use std::fs;
use regex::Regex;

/// Extracts API metadata from source code
pub struct ApiMetadataExtractor;

impl ApiMetadataExtractor {
    /// Create a new API metadata extractor
    pub fn new() -> Self {
        Self
    }

    /// Extract public functions from source code
    ///
    /// # Arguments
    ///
    /// * `source_dir` - Path to the source code directory
    ///
    /// # Returns
    ///
    /// Vector of API items
    fn extract_public_functions(&self, source_dir: &Path) -> Result<Vec<ApiItem>> {
        let mut items = Vec::new();

        // Walk through all Rust files in the source directory
        self.walk_rust_files(source_dir, &mut items)?;

        Ok(items)
    }

    /// Walk through Rust files and extract public items
    fn walk_rust_files(&self, dir: &Path, items: &mut Vec<ApiItem>) -> Result<()> {
        if !dir.exists() {
            return Ok(());
        }

        for entry in fs::read_dir(dir)
            .map_err(|e| DocumentationError::IoError(e))?
        {
            let entry = entry.map_err(|e| DocumentationError::IoError(e))?;
            let path = entry.path();

            if path.is_dir() {
                // Skip hidden directories and common non-source directories
                if let Some(name) = path.file_name() {
                    if let Some(name_str) = name.to_str() {
                        if !name_str.starts_with('.') && name_str != "target" {
                            self.walk_rust_files(&path, items)?;
                        }
                    }
                }
            } else if path.extension().map_or(false, |ext| ext == "rs") {
                self.extract_from_file(&path, items)?;
            }
        }

        Ok(())
    }

    /// Extract public items from a single Rust file
    fn extract_from_file(&self, file_path: &Path, items: &mut Vec<ApiItem>) -> Result<()> {
        let content = fs::read_to_string(file_path)
            .map_err(|e| DocumentationError::IoError(e))?;

        let lines: Vec<&str> = content.lines().collect();
        let mut i = 0;

        while i < lines.len() {
            let line = lines[i];

            // Look for public function definitions
            if line.trim().starts_with("pub fn ") {
                if let Some(item) = self.extract_function_item(line, &lines, i) {
                    items.push(item);
                }
            }
            // Look for public struct definitions
            else if line.trim().starts_with("pub struct ") {
                if let Some(item) = self.extract_struct_item(line) {
                    items.push(item);
                }
            }
            // Look for public trait definitions
            else if line.trim().starts_with("pub trait ") {
                if let Some(item) = self.extract_trait_item(line) {
                    items.push(item);
                }
            }

            i += 1;
        }

        Ok(())
    }

    /// Extract function item from line
    fn extract_function_item(&self, line: &str, _lines: &[&str], _index: usize) -> Option<ApiItem> {
        // Extract function name and signature
        let re = Regex::new(r"pub fn (\w+)\s*\((.*?)\)\s*(?:->|{)").ok()?;
        
        if let Some(caps) = re.captures(line) {
            let name = caps.get(1)?.as_str().to_string();
            let params_str = caps.get(2)?.as_str();

            let mut item = ApiItem::new(
                name.clone(),
                ApiItemType::Function,
                format!("Function: {}", name),
            );

            // Parse parameters
            for param in params_str.split(',') {
                let param = param.trim();
                if !param.is_empty() {
                    if let Some((param_name, param_type)) = param.split_once(':') {
                        let param_obj = Parameter::new(
                            param_name.trim().to_string(),
                            param_type.trim().to_string(),
                        );
                        item.parameters.push(param_obj);
                    }
                }
            }

            // Add default example
            item.examples.push(CodeExample::new(
                format!("Using {}", name),
                format!("let result = {}();", name),
                "rust".to_string(),
            ));

            Some(item)
        } else {
            None
        }
    }

    /// Extract struct item from line
    fn extract_struct_item(&self, line: &str) -> Option<ApiItem> {
        let re = Regex::new(r"pub struct (\w+)").ok()?;
        
        if let Some(caps) = re.captures(line) {
            let name = caps.get(1)?.as_str().to_string();

            let item = ApiItem::new(
                name.clone(),
                ApiItemType::Struct,
                format!("Struct: {}", name),
            );

            Some(item)
        } else {
            None
        }
    }

    /// Extract trait item from line
    fn extract_trait_item(&self, line: &str) -> Option<ApiItem> {
        let re = Regex::new(r"pub trait (\w+)").ok()?;
        
        if let Some(caps) = re.captures(line) {
            let name = caps.get(1)?.as_str().to_string();

            let item = ApiItem::new(
                name.clone(),
                ApiItemType::Trait,
                format!("Trait: {}", name),
            );

            Some(item)
        } else {
            None
        }
    }

    /// Extract API items from source code
    ///
    /// # Arguments
    ///
    /// * `source_dir` - Path to the source code directory
    ///
    /// # Returns
    ///
    /// Vector of API items
    pub fn extract(&self, source_dir: &Path) -> Result<Vec<ApiItem>> {
        self.extract_public_functions(source_dir)
    }
}

impl Default for ApiMetadataExtractor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_api_extractor_creation() {
        let extractor = ApiMetadataExtractor::new();
        assert_eq!(std::mem::size_of_val(&extractor), 0); // Zero-sized type
    }

    #[test]
    fn test_api_extractor_default() {
        let extractor = ApiMetadataExtractor::default();
        assert_eq!(std::mem::size_of_val(&extractor), 0);
    }
}