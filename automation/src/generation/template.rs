//! Template engine for code generation
//!
//! Provides template schema, validation, and rendering capabilities.
//! Supports placeholder substitution, versioning, and caching.

use crate::generation::{GenerationError, GenerationResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Template metadata and schema
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Template {
    /// Template name (unique identifier)
    pub name: String,

    /// Template version (semantic versioning)
    pub version: String,

    /// Template description
    pub description: Option<String>,

    /// Template content (raw template with placeholders)
    pub content: String,

    /// Template type (e.g., "controller", "service", "entity")
    pub template_type: String,

    /// Compatibility information
    pub compatibility: TemplateCompatibility,

    /// Template tags for categorization
    pub tags: Vec<String>,

    /// Required placeholders that must be provided
    pub required_placeholders: Vec<String>,

    /// Optional placeholders with defaults
    pub optional_placeholders: HashMap<String, String>,

    /// Template metadata
    #[serde(default)]
    pub metadata: HashMap<String, serde_json::Value>,
}

impl Template {
    /// Create a new template
    pub fn new(
        name: impl Into<String>,
        version: impl Into<String>,
        content: impl Into<String>,
        template_type: impl Into<String>,
    ) -> Self {
        Template {
            name: name.into(),
            version: version.into(),
            description: None,
            content: content.into(),
            template_type: template_type.into(),
            compatibility: TemplateCompatibility::default(),
            tags: Vec::new(),
            required_placeholders: Vec::new(),
            optional_placeholders: HashMap::new(),
            metadata: HashMap::new(),
        }
    }

    /// Validate template
    pub fn validate(&self) -> GenerationResult<()> {
        if self.name.is_empty() {
            return Err(GenerationError::template("Template name cannot be empty"));
        }

        if self.version.is_empty() {
            return Err(GenerationError::template(
                "Template version cannot be empty",
            ));
        }

        if self.content.is_empty() {
            return Err(GenerationError::template(
                "Template content cannot be empty",
            ));
        }

        if self.template_type.is_empty() {
            return Err(GenerationError::template("Template type cannot be empty"));
        }

        // Validate semantic versioning format
        if !is_valid_semver(&self.version) {
            return Err(GenerationError::template(format!(
                "Invalid semantic version: {}",
                self.version
            )));
        }

        // Validate conditional sections are properly closed
        Self::validate_conditionals(&self.content)?;

        // Validate placeholders are consistent
        let content_placeholders = extract_placeholders(&self.content);
        for required in &self.required_placeholders {
            if !content_placeholders.contains(required) {
                return Err(GenerationError::template(format!(
                    "Required placeholder '{}' not found in template content",
                    required
                )));
            }
        }

        Ok(())
    }

    /// Validate that all conditional sections are properly closed
    fn validate_conditionals(content: &str) -> GenerationResult<()> {
        let mut stack: Vec<String> = Vec::new();
        let mut chars = content.chars().peekable();

        while let Some(ch) = chars.next() {
            if ch == '{' && chars.peek() == Some(&'{') {
                chars.next(); // consume second {

                if chars.peek() == Some(&'#') {
                    chars.next(); // consume #
                    let mut condition_type = String::new();
                    while let Some(&ch) = chars.peek() {
                        if ch == ' ' || ch == '}' {
                            break;
                        }
                        condition_type.push(ch);
                        chars.next();
                    }

                    if condition_type == "if" || condition_type == "unless" {
                        stack.push(condition_type);
                    }
                } else if chars.peek() == Some(&'/') {
                    chars.next(); // consume /
                    let mut condition_type = String::new();
                    while let Some(&ch) = chars.peek() {
                        if ch == '}' {
                            break;
                        }
                        condition_type.push(ch);
                        chars.next();
                    }

                    if condition_type == "if" || condition_type == "unless" {
                        if stack.is_empty() || stack.pop() != Some(condition_type.clone()) {
                            let msg = "Unmatched closing tag".to_string();
                            return Err(GenerationError::template(msg));
                        }
                    }
                }
            }
        }

        if !stack.is_empty() {
            let tag = stack.pop().unwrap();
            return Err(GenerationError::template(format!(
                "Unclosed conditional block: {{{{#{}}}}}",
                tag
            )));
        }

        Ok(())
    }

    /// Extract all placeholders from template content
    pub fn extract_placeholders(&self) -> Vec<String> {
        extract_placeholders(&self.content)
    }

    /// Check if all required placeholders are provided
    pub fn check_required_placeholders(
        &self,
        context: &HashMap<String, String>,
    ) -> GenerationResult<()> {
        for required in &self.required_placeholders {
            if !context.contains_key(required) {
                return Err(GenerationError::validation_failed(format!(
                    "Missing required placeholder: {}",
                    required
                )));
            }
        }
        Ok(())
    }
}

/// Template compatibility information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateCompatibility {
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

impl TemplateCompatibility {
    /// Create default compatibility
    pub fn default() -> Self {
        TemplateCompatibility {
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

/// Template rendering context
#[derive(Debug, Clone)]
pub struct TemplateContext {
    /// Context variables for placeholder substitution
    pub variables: HashMap<String, String>,

    /// Nested context for complex substitutions
    pub nested: HashMap<String, HashMap<String, String>>,
}

impl TemplateContext {
    /// Create new template context
    pub fn new() -> Self {
        TemplateContext {
            variables: HashMap::new(),
            nested: HashMap::new(),
        }
    }

    /// Add a variable to context
    pub fn with_variable(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.variables.insert(key.into(), value.into());
        self
    }

    /// Add multiple variables to context
    pub fn with_variables(mut self, vars: HashMap<String, String>) -> Self {
        self.variables.extend(vars);
        self
    }

    /// Add nested context
    pub fn with_nested(mut self, key: impl Into<String>, nested: HashMap<String, String>) -> Self {
        self.nested.insert(key.into(), nested);
        self
    }

    /// Get variable value
    pub fn get(&self, key: &str) -> Option<&str> {
        self.variables.get(key).map(|s| s.as_str())
    }

    /// Get nested variable value
    pub fn get_nested(&self, parent: &str, key: &str) -> Option<&str> {
        self.nested
            .get(parent)
            .and_then(|nested| nested.get(key))
            .map(|s| s.as_str())
    }
}

impl Default for TemplateContext {
    fn default() -> Self {
        Self::new()
    }
}

/// Extract placeholders from template content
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
    fn test_extract_placeholders() {
        let content = "Hello {{name}}, your email is {{email}}";
        let placeholders = extract_placeholders(content);
        assert_eq!(placeholders.len(), 2);
        assert!(placeholders.contains(&"name".to_string()));
        assert!(placeholders.contains(&"email".to_string()));
    }

    #[test]
    fn test_extract_placeholders_with_spaces() {
        let content = "Hello {{ name }}, your email is {{ email }}";
        let placeholders = extract_placeholders(content);
        assert_eq!(placeholders.len(), 2);
        assert!(placeholders.contains(&"name".to_string()));
        assert!(placeholders.contains(&"email".to_string()));
    }

    #[test]
    fn test_extract_placeholders_no_duplicates() {
        let content = "{{name}} and {{name}} again";
        let placeholders = extract_placeholders(content);
        assert_eq!(placeholders.len(), 1);
        assert_eq!(placeholders[0], "name");
    }

    #[test]
    fn test_valid_semver() {
        assert!(is_valid_semver("1.0.0"));
        assert!(is_valid_semver("2.3.4"));
        assert!(!is_valid_semver("1.0"));
        assert!(!is_valid_semver("1.0.0.0"));
        assert!(!is_valid_semver("a.b.c"));
    }

    #[test]
    fn test_version_comparison() {
        assert_eq!(compare_versions("2.0.0", "1.0.0"), 1);
        assert_eq!(compare_versions("1.0.0", "2.0.0"), -1);
        assert_eq!(compare_versions("1.0.0", "1.0.0"), 0);
        assert_eq!(compare_versions("1.2.0", "1.1.0"), 1);
        assert_eq!(compare_versions("1.0.2", "1.0.1"), 1);
    }

    #[test]
    fn test_template_creation() {
        let template = Template::new("test", "1.0.0", "Hello {{name}}", "greeting");
        assert_eq!(template.name, "test");
        assert_eq!(template.version, "1.0.0");
        assert_eq!(template.template_type, "greeting");
    }

    #[test]
    fn test_template_validation() {
        let mut template = Template::new("test", "1.0.0", "Hello {{name}}", "greeting");
        template.required_placeholders.push("name".to_string());
        assert!(template.validate().is_ok());
    }

    #[test]
    fn test_template_validation_missing_placeholder() {
        let mut template = Template::new("test", "1.0.0", "Hello {{name}}", "greeting");
        template.required_placeholders.push("missing".to_string());
        assert!(template.validate().is_err());
    }

    #[test]
    fn test_template_context() {
        let context = TemplateContext::new()
            .with_variable("name", "John")
            .with_variable("email", "john@example.com");

        assert_eq!(context.get("name"), Some("John"));
        assert_eq!(context.get("email"), Some("john@example.com"));
        assert_eq!(context.get("missing"), None);
    }

    #[test]
    fn test_compatibility_check() {
        let compat = TemplateCompatibility {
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
    fn test_validate_conditional_if() {
        let template = Template::new(
            "test",
            "1.0.0",
            "{{#if feature}}Content{{/if}}",
            "test",
        );
        assert!(template.validate().is_ok());
    }

    #[test]
    fn test_validate_conditional_unless() {
        let template = Template::new(
            "test",
            "1.0.0",
            "{{#unless feature}}Content{{/unless}}",
            "test",
        );
        assert!(template.validate().is_ok());
    }

    #[test]
    fn test_validate_conditional_unclosed() {
        let template = Template::new(
            "test",
            "1.0.0",
            "{{#if feature}}Content",
            "test",
        );
        assert!(template.validate().is_err());
    }

    #[test]
    fn test_validate_conditional_unmatched_close() {
        let template = Template::new(
            "test",
            "1.0.0",
            "{{#if feature}}Content{{/unless}}",
            "test",
        );
        assert!(template.validate().is_err());
    }

    #[test]
    fn test_validate_conditional_nested() {
        let template = Template::new(
            "test",
            "1.0.0",
            "{{#if outer}}{{#if inner}}Content{{/if}}{{/if}}",
            "test",
        );
        assert!(template.validate().is_ok());
    }

    #[test]
    fn test_validate_conditional_multiple() {
        let template = Template::new(
            "test",
            "1.0.0",
            "{{#if a}}A{{/if}}{{#if b}}B{{/if}}",
            "test",
        );
        assert!(template.validate().is_ok());
    }
}
