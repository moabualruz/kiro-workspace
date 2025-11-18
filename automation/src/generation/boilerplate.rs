//! Boilerplate engine for project scaffolding
//!
//! Provides boilerplate schema, validation, loading, and application capabilities.
//! Supports versioning, inheritance, and deterministic project generation.

use crate::generation::renderer::TemplateRenderer;
use crate::generation::template::TemplateContext;
use crate::generation::{GenerationError, GenerationResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

/// Boilerplate metadata and schema
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Boilerplate {
    /// Boilerplate name (unique identifier)
    pub name: String,

    /// Boilerplate version (semantic versioning)
    pub version: String,

    /// Boilerplate description
    pub description: Option<String>,

    /// Boilerplate type (e.g., "nestjs-service", "react-app")
    pub boilerplate_type: String,

    /// Compatibility information
    pub compatibility: BoilerplateCompatibility,

    /// Boilerplate tags for categorization
    pub tags: Vec<String>,

    /// Files included in boilerplate
    pub files: Vec<BoilerplateFile>,

    /// Boilerplate metadata
    #[serde(default)]
    pub metadata: HashMap<String, serde_json::Value>,

    /// Inheritance information
    pub inheritance: Option<BoilerplateInheritance>,
}

/// Boilerplate file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoilerplateFile {
    /// File path relative to project root
    pub path: String,

    /// File content
    pub content: String,

    /// Whether this file is a template (contains placeholders)
    pub is_template: bool,

    /// Required placeholders in this file
    #[serde(default)]
    pub required_placeholders: Vec<String>,

    /// Optional placeholders with defaults
    #[serde(default)]
    pub optional_placeholders: HashMap<String, String>,
}

impl BoilerplateFile {
    /// Create new boilerplate file
    pub fn new(path: impl Into<String>, content: impl Into<String>) -> Self {
        BoilerplateFile {
            path: path.into(),
            content: content.into(),
            is_template: false,
            required_placeholders: Vec::new(),
            optional_placeholders: HashMap::new(),
        }
    }

    /// Mark file as template
    pub fn as_template(mut self) -> Self {
        self.is_template = true;
        self
    }

    /// Add required placeholder
    pub fn with_required_placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.required_placeholders.push(placeholder.into());
        self
    }

    /// Add optional placeholder with default
    pub fn with_optional_placeholder(
        mut self,
        placeholder: impl Into<String>,
        default: impl Into<String>,
    ) -> Self {
        self.optional_placeholders
            .insert(placeholder.into(), default.into());
        self
    }

    /// Validate file
    pub fn validate(&self) -> GenerationResult<()> {
        if self.path.is_empty() {
            return Err(GenerationError::boilerplate("File path cannot be empty"));
        }

        if self.is_template {
            // Extract placeholders from content
            let content_placeholders = extract_placeholders(&self.content);

            // Check that all required placeholders are in content
            for required in &self.required_placeholders {
                if !content_placeholders.contains(required) {
                    return Err(GenerationError::boilerplate(format!(
                        "Required placeholder '{}' not found in file content: {}",
                        required, self.path
                    )));
                }
            }
        }

        Ok(())
    }
}

/// Boilerplate compatibility information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoilerplateCompatibility {
    /// Framework compatibility (e.g., "nestjs")
    pub framework: Option<String>,

    /// Language compatibility (e.g., "typescript")
    pub language: Option<String>,

    /// Minimum version requirement
    pub min_version: Option<String>,

    /// Maximum version requirement
    pub max_version: Option<String>,

    /// Additional compatibility constraints
    pub constraints: Vec<String>,
}

impl BoilerplateCompatibility {
    /// Create default compatibility
    pub fn default() -> Self {
        BoilerplateCompatibility {
            framework: None,
            language: None,
            min_version: None,
            max_version: None,
            constraints: Vec::new(),
        }
    }

    /// Check if compatible with given framework and version
    pub fn is_compatible(&self, framework: &str, version: &str) -> bool {
        if let Some(ref req_framework) = self.framework {
            if req_framework != framework {
                return false;
            }
        }

        if let Some(ref min_ver) = self.min_version {
            if !is_version_gte(version, min_ver) {
                return false;
            }
        }

        if let Some(ref max_ver) = self.max_version {
            if !is_version_lte(version, max_ver) {
                return false;
            }
        }

        true
    }
}

/// Boilerplate inheritance information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoilerplateInheritance {
    /// Base boilerplate name
    pub base_boilerplate: String,

    /// Base boilerplate version
    pub base_version: String,

    /// Files that override base boilerplate
    pub overrides: Vec<String>,
}

impl Boilerplate {
    /// Create new boilerplate
    pub fn new(
        name: impl Into<String>,
        version: impl Into<String>,
        boilerplate_type: impl Into<String>,
    ) -> Self {
        Boilerplate {
            name: name.into(),
            version: version.into(),
            description: None,
            boilerplate_type: boilerplate_type.into(),
            compatibility: BoilerplateCompatibility::default(),
            tags: Vec::new(),
            files: Vec::new(),
            metadata: HashMap::new(),
            inheritance: None,
        }
    }

    /// Add file to boilerplate
    pub fn with_file(mut self, file: BoilerplateFile) -> Self {
        self.files.push(file);
        self
    }

    /// Add tag to boilerplate
    pub fn with_tag(mut self, tag: impl Into<String>) -> Self {
        self.tags.push(tag.into());
        self
    }

    /// Set inheritance
    pub fn with_inheritance(mut self, inheritance: BoilerplateInheritance) -> Self {
        self.inheritance = Some(inheritance);
        self
    }

    /// Validate boilerplate
    pub fn validate(&self) -> GenerationResult<()> {
        if self.name.is_empty() {
            return Err(GenerationError::boilerplate(
                "Boilerplate name cannot be empty",
            ));
        }

        if self.version.is_empty() {
            return Err(GenerationError::boilerplate(
                "Boilerplate version cannot be empty",
            ));
        }

        if self.boilerplate_type.is_empty() {
            return Err(GenerationError::boilerplate(
                "Boilerplate type cannot be empty",
            ));
        }

        // Validate semantic versioning format
        if !is_valid_semver(&self.version) {
            return Err(GenerationError::boilerplate(format!(
                "Invalid semantic version: {}",
                self.version
            )));
        }

        // Validate all files
        for file in &self.files {
            file.validate()?;
        }

        Ok(())
    }

    /// Get all required placeholders across all files
    pub fn get_all_required_placeholders(&self) -> Vec<String> {
        let mut placeholders = Vec::new();
        for file in &self.files {
            for placeholder in &file.required_placeholders {
                if !placeholders.contains(placeholder) {
                    placeholders.push(placeholder.clone());
                }
            }
        }
        placeholders
    }

    /// Get all optional placeholders across all files
    pub fn get_all_optional_placeholders(&self) -> HashMap<String, String> {
        let mut placeholders = HashMap::new();
        for file in &self.files {
            for (key, value) in &file.optional_placeholders {
                placeholders.insert(key.clone(), value.clone());
            }
        }
        placeholders
    }
}

/// Boilerplate applier
pub struct BoilerplateApplier;

impl BoilerplateApplier {
    /// Apply boilerplate to project directory
    pub fn apply(
        boilerplate: &Boilerplate,
        project_dir: &Path,
        context: &TemplateContext,
    ) -> GenerationResult<BoilerplateApplicationResult> {
        // Validate boilerplate
        boilerplate.validate()?;

        // Validate all required placeholders are provided
        let required = boilerplate.get_all_required_placeholders();
        for placeholder in &required {
            if context.get(placeholder).is_none() {
                return Err(GenerationError::validation_failed(format!(
                    "Missing required placeholder for boilerplate: {}",
                    placeholder
                )));
            }
        }

        // Create project directory if it doesn't exist
        if !project_dir.exists() {
            std::fs::create_dir_all(project_dir).map_err(|e| {
                GenerationError::io_error(format!("Failed to create project directory: {}", e))
            })?;
        }

        let mut result = BoilerplateApplicationResult {
            boilerplate_name: boilerplate.name.clone(),
            boilerplate_version: boilerplate.version.clone(),
            files_created: Vec::new(),
            files_skipped: Vec::new(),
            errors: Vec::new(),
        };

        // Apply each file
        for file in &boilerplate.files {
            match Self::apply_file(file, project_dir, context) {
                Ok(file_path) => {
                    result.files_created.push(file_path);
                }
                Err(e) => {
                    result
                        .errors
                        .push(format!("Failed to apply file {}: {}", file.path, e));
                }
            }
        }

        // Return error if any files failed
        if !result.errors.is_empty() {
            return Err(GenerationError::boilerplate(format!(
                "Failed to apply boilerplate: {}",
                result.errors.join("; ")
            )));
        }

        Ok(result)
    }

    /// Apply single file from boilerplate
    fn apply_file(
        file: &BoilerplateFile,
        project_dir: &Path,
        context: &TemplateContext,
    ) -> GenerationResult<String> {
        let file_path = project_dir.join(&file.path);

        // Create parent directories if needed
        if let Some(parent) = file_path.parent() {
            if !parent.exists() {
                std::fs::create_dir_all(parent).map_err(|e| {
                    GenerationError::io_error(format!("Failed to create directory: {}", e))
                })?;
            }
        }

        // Render content if template
        let content = if file.is_template {
            // Create a temporary template for rendering
            let mut temp_template = crate::generation::Template::new(
                &file.path,
                "1.0.0",
                &file.content,
                "boilerplate-file",
            );
            temp_template.required_placeholders = file.required_placeholders.clone();
            temp_template.optional_placeholders = file.optional_placeholders.clone();

            TemplateRenderer::render(&temp_template, context)?
        } else {
            file.content.clone()
        };

        // Write file
        std::fs::write(&file_path, &content).map_err(|e| {
            GenerationError::io_error(format!("Failed to write file {}: {}", file.path, e))
        })?;

        Ok(file.path.clone())
    }
}

/// Result of boilerplate application
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoilerplateApplicationResult {
    /// Boilerplate name
    pub boilerplate_name: String,

    /// Boilerplate version
    pub boilerplate_version: String,

    /// Files created
    pub files_created: Vec<String>,

    /// Files skipped
    pub files_skipped: Vec<String>,

    /// Errors encountered
    pub errors: Vec<String>,
}

/// Extract placeholders from content
/// Supports {{placeholder}} syntax
fn extract_placeholders(content: &str) -> Vec<String> {
    let mut placeholders = Vec::new();
    let mut chars = content.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch == '{' && chars.peek() == Some(&'{') {
            chars.next(); // consume second {
            let mut placeholder = String::new();

            while let Some(ch) = chars.next() {
                if ch == '}' && chars.peek() == Some(&'}') {
                    chars.next(); // consume second }
                    let trimmed = placeholder.trim().to_string();
                    if !trimmed.is_empty() && !placeholders.contains(&trimmed) {
                        placeholders.push(trimmed);
                    }
                    break;
                }
                placeholder.push(ch);
            }
        }
    }

    placeholders
}

/// Check if version string is valid semantic version
fn is_valid_semver(version: &str) -> bool {
    let parts: Vec<&str> = version.split('.').collect();
    if parts.len() != 3 {
        return false;
    }

    parts.iter().all(|part| part.parse::<u32>().is_ok())
}

/// Check if version1 >= version2
fn is_version_gte(version1: &str, version2: &str) -> bool {
    compare_versions(version1, version2) >= 0
}

/// Check if version1 <= version2
fn is_version_lte(version1: &str, version2: &str) -> bool {
    compare_versions(version1, version2) <= 0
}

/// Compare two semantic versions
/// Returns: 1 if v1 > v2, -1 if v1 < v2, 0 if equal
fn compare_versions(v1: &str, v2: &str) -> i32 {
    let parts1: Vec<u32> = v1.split('.').filter_map(|p| p.parse().ok()).collect();
    let parts2: Vec<u32> = v2.split('.').filter_map(|p| p.parse().ok()).collect();

    for i in 0..3 {
        let p1 = parts1.get(i).copied().unwrap_or(0);
        let p2 = parts2.get(i).copied().unwrap_or(0);

        if p1 > p2 {
            return 1;
        } else if p1 < p2 {
            return -1;
        }
    }

    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_boilerplate_file_creation() {
        let file = BoilerplateFile::new("src/main.rs", "fn main() {}");
        assert_eq!(file.path, "src/main.rs");
        assert_eq!(file.content, "fn main() {}");
        assert!(!file.is_template);
    }

    #[test]
    fn test_boilerplate_file_as_template() {
        let file = BoilerplateFile::new("src/main.rs", "fn main() {}")
            .as_template()
            .with_required_placeholder("project_name");

        assert!(file.is_template);
        assert!(file
            .required_placeholders
            .contains(&"project_name".to_string()));
    }

    #[test]
    fn test_boilerplate_creation() {
        let boilerplate = Boilerplate::new("test", "1.0.0", "rust-app")
            .with_file(BoilerplateFile::new("Cargo.toml", "[package]"))
            .with_tag("rust");

        assert_eq!(boilerplate.name, "test");
        assert_eq!(boilerplate.version, "1.0.0");
        assert_eq!(boilerplate.files.len(), 1);
        assert!(boilerplate.tags.contains(&"rust".to_string()));
    }

    #[test]
    fn test_boilerplate_validation() {
        let boilerplate = Boilerplate::new("test", "1.0.0", "rust-app")
            .with_file(BoilerplateFile::new("Cargo.toml", "[package]"));

        assert!(boilerplate.validate().is_ok());
    }

    #[test]
    fn test_boilerplate_validation_invalid_version() {
        let boilerplate = Boilerplate::new("test", "1.0", "rust-app");
        assert!(boilerplate.validate().is_err());
    }

    #[test]
    fn test_extract_placeholders() {
        let content = "Hello {{name}}, your email is {{email}}";
        let placeholders = extract_placeholders(content);
        assert_eq!(placeholders.len(), 2);
        assert!(placeholders.contains(&"name".to_string()));
        assert!(placeholders.contains(&"email".to_string()));
    }

    #[test]
    fn test_boilerplate_compatibility() {
        let compat = BoilerplateCompatibility {
            framework: Some("nestjs".to_string()),
            language: Some("typescript".to_string()),
            min_version: Some("9.0.0".to_string()),
            max_version: None,
            constraints: Vec::new(),
        };

        assert!(compat.is_compatible("nestjs", "9.0.0"));
        assert!(compat.is_compatible("nestjs", "10.0.0"));
        assert!(!compat.is_compatible("nestjs", "8.0.0"));
        assert!(!compat.is_compatible("express", "9.0.0"));
    }

    #[test]
    fn test_version_comparison() {
        assert_eq!(compare_versions("2.0.0", "1.0.0"), 1);
        assert_eq!(compare_versions("1.0.0", "2.0.0"), -1);
        assert_eq!(compare_versions("1.0.0", "1.0.0"), 0);
    }
}
