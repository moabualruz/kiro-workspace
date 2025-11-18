/// Domain model extractor
///
/// Extracts domain models and entities from legacy codebases.

use super::error::{MigrationError, MigrationResult};
use super::{CodebaseAnalysis, DomainField, DomainModel, DomainRelationship};
use std::fs;
use std::path::Path;

/// Extracts domain models from codebase analysis
pub struct DomainModelExtractor;

impl DomainModelExtractor {
    /// Extract domain models from analyzed codebase
    pub fn extract(
        codebase_path: &Path,
        analysis: &mut CodebaseAnalysis,
    ) -> MigrationResult<()> {
        // Extract based on detected language
        match analysis.technology_stack.language.as_str() {
            "typescript" | "javascript" => {
                Self::extract_typescript_models(codebase_path, analysis)?;
            }
            "python" => {
                Self::extract_python_models(codebase_path, analysis)?;
            }
            "java" => {
                Self::extract_java_models(codebase_path, analysis)?;
            }
            _ => {
                // For unsupported languages, return empty models
                // Developer can manually add them during refinement
            }
        }

        Ok(())
    }

    /// Extract TypeScript/JavaScript models
    fn extract_typescript_models(
        codebase_path: &Path,
        analysis: &mut CodebaseAnalysis,
    ) -> MigrationResult<()> {
        // Look for entity/model files
        Self::scan_for_models(codebase_path, &["entity", "model", "schema"], analysis)?;
        Ok(())
    }

    /// Extract Python models
    fn extract_python_models(
        codebase_path: &Path,
        analysis: &mut CodebaseAnalysis,
    ) -> MigrationResult<()> {
        // Look for model files
        Self::scan_for_models(codebase_path, &["models", "model"], analysis)?;
        Ok(())
    }

    /// Extract Java models
    fn extract_java_models(
        codebase_path: &Path,
        analysis: &mut CodebaseAnalysis,
    ) -> MigrationResult<()> {
        // Look for entity files
        Self::scan_for_models(codebase_path, &["entity", "model", "domain"], analysis)?;
        Ok(())
    }

    /// Scan for model files
    fn scan_for_models(
        codebase_path: &Path,
        model_dirs: &[&str],
        analysis: &mut CodebaseAnalysis,
    ) -> MigrationResult<()> {
        Self::walk_directory(codebase_path, &mut |path: &Path| {
            // Check if path contains model directory
            let path_str = path.to_string_lossy();
            let is_model_file = model_dirs.iter().any(|dir| path_str.contains(dir));

            if !is_model_file {
                return;
            }

            // Try to extract model from file
            if let Ok(content) = fs::read_to_string(path) {
                if let Some(model) = Self::extract_model_from_content(&content) {
                    analysis.domain_models.push(model);
                }
            }
        })?;

        Ok(())
    }

    /// Extract model from file content
    fn extract_model_from_content(content: &str) -> Option<DomainModel> {
        // Simple heuristic: look for class/interface definitions
        // This is a basic implementation that can be enhanced with proper parsing

        // Look for class definition
        if let Some(class_match) = Self::find_class_definition(content) {
            let name = class_match.to_string();
            let fields = Self::extract_fields_from_content(content);

            return Some(DomainModel {
                name,
                description: None,
                fields,
                relationships: Vec::new(),
                validations: Vec::new(),
            });
        }

        None
    }

    /// Find class definition
    fn find_class_definition(content: &str) -> Option<&str> {
        // Look for TypeScript/JavaScript class
        if let Some(pos) = content.find("class ") {
            let after_class = &content[pos + 6..];
            if let Some(space_pos) = after_class.find(|c: char| c.is_whitespace() || c == '{') {
                return Some(&after_class[..space_pos]);
            }
        }

        // Look for Python class
        if let Some(pos) = content.find("class ") {
            let after_class = &content[pos + 6..];
            if let Some(paren_pos) = after_class.find(|c: char| c == '(' || c == ':') {
                return Some(&after_class[..paren_pos]);
            }
        }

        None
    }

    /// Extract fields from content
    fn extract_fields_from_content(content: &str) -> Vec<DomainField> {
        let mut fields = Vec::new();

        // Simple heuristic: look for property declarations
        for line in content.lines() {
            let trimmed = line.trim();

            // Skip comments and empty lines
            if trimmed.is_empty() || trimmed.starts_with("//") || trimmed.starts_with("#") {
                continue;
            }

            // Look for TypeScript property
            if let Some(field) = Self::parse_typescript_property(trimmed) {
                fields.push(field);
            }

            // Look for Python property
            if let Some(field) = Self::parse_python_property(trimmed) {
                fields.push(field);
            }
        }

        fields
    }

    /// Parse TypeScript property
    fn parse_typescript_property(line: &str) -> Option<DomainField> {
        // Look for pattern: name: type;
        if let Some(colon_pos) = line.find(':') {
            let name = line[..colon_pos].trim().to_string();
            let after_colon = &line[colon_pos + 1..];

            if let Some(semicolon_pos) = after_colon.find(';') {
                let field_type = after_colon[..semicolon_pos].trim().to_string();
                let is_required = !field_type.contains("?");

                return Some(DomainField {
                    name,
                    field_type,
                    required: is_required,
                    default_value: None,
                    description: None,
                });
            }
        }

        None
    }

    /// Parse Python property
    fn parse_python_property(line: &str) -> Option<DomainField> {
        // Look for pattern: name: type = value
        if line.contains(':') && !line.starts_with("def ") {
            let parts: Vec<&str> = line.split(':').collect();
            if parts.len() >= 2 {
                let name = parts[0].trim().to_string();
                let rest = parts[1];

                let field_type = if let Some(eq_pos) = rest.find('=') {
                    rest[..eq_pos].trim().to_string()
                } else {
                    rest.trim().to_string()
                };

                return Some(DomainField {
                    name,
                    field_type,
                    required: true,
                    default_value: None,
                    description: None,
                });
            }
        }

        None
    }

    /// Walk directory recursively
    fn walk_directory<F>(path: &Path, callback: &mut F) -> MigrationResult<()>
    where
        F: FnMut(&Path),
    {
        if path.is_file() {
            callback(path);
            return Ok(());
        }

        if path.is_dir() {
            for entry in fs::read_dir(path)? {
                let entry = entry?;
                let path = entry.path();

                // Skip hidden directories and common exclusions
                if let Some(name) = path.file_name() {
                    let name_str = name.to_string_lossy();
                    if name_str.starts_with('.')
                        || matches!(
                            name_str.as_ref(),
                            "node_modules" | "target" | "dist" | "build" | "__pycache__"
                        )
                    {
                        continue;
                    }
                }

                if path.is_dir() {
                    Self::walk_directory(&path, callback)?;
                } else {
                    callback(&path);
                }
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_typescript_property() {
        let line = "name: string;";
        let field = DomainModelExtractor::parse_typescript_property(line);
        assert!(field.is_some());
        let field = field.unwrap();
        assert_eq!(field.name, "name");
        assert_eq!(field.field_type, "string");
    }

    #[test]
    fn test_find_class_definition() {
        let content = "class User { }";
        let class_name = DomainModelExtractor::find_class_definition(content);
        assert_eq!(class_name, Some("User"));
    }
}
