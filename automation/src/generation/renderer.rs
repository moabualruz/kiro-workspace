//! Template rendering engine
//!
//! Handles placeholder substitution and template rendering.

use crate::generation::{GenerationError, GenerationResult};
use crate::generation::template::{Template, TemplateContext};
use std::collections::HashMap;

/// Template renderer for placeholder substitution
pub struct TemplateRenderer;

impl TemplateRenderer {
    /// Render template with given context
    pub fn render(template: &Template, context: &TemplateContext) -> GenerationResult<String> {
        // Validate all required placeholders are provided
        template.check_required_placeholders(&context.variables)?;

        // Perform substitution
        let mut result = template.content.clone();

        // Substitute all variables (with and without spaces)
        for (key, value) in &context.variables {
            let placeholder = format!("{{{{{}}}}}", key);
            result = result.replace(&placeholder, value);
            
            // Also handle placeholders with spaces
            let placeholder_with_spaces = format!("{{{{ {} }}}}", key);
            result = result.replace(&placeholder_with_spaces, value);
        }

        // Substitute nested variables
        for (parent, nested_vars) in &context.nested {
            for (key, value) in nested_vars {
                let placeholder = format!("{{{{{}.{}}}}}", parent, key);
                result = result.replace(&placeholder, value);
                
                // Also handle with spaces
                let placeholder_with_spaces = format!("{{{{ {}.{} }}}}", parent, key);
                result = result.replace(&placeholder_with_spaces, value);
            }
        }

        // Check for unsubstituted placeholders
        Self::validate_substitution(&result)?;

        Ok(result)
    }

    /// Render template with HashMap context
    pub fn render_with_map(
        template: &Template,
        variables: &HashMap<String, String>,
    ) -> GenerationResult<String> {
        let context = TemplateContext::new().with_variables(variables.clone());
        Self::render(template, &context)
    }

    /// Validate that all placeholders have been substituted
    fn validate_substitution(content: &str) -> GenerationResult<()> {
        let mut chars = content.chars().peekable();

        while let Some(ch) = chars.next() {
            if ch == '{' && chars.peek() == Some(&'{') {
                chars.next(); // consume second {
                let mut placeholder = String::new();

                while let Some(ch) = chars.next() {
                    if ch == '}' && chars.peek() == Some(&'}') {
                        chars.next(); // consume second }
                        let trimmed = placeholder.trim();
                        if !trimmed.is_empty() {
                            return Err(GenerationError::validation_failed(format!(
                                "Unsubstituted placeholder: {{{{{}}}}}",
                                trimmed
                            )));
                        }
                        break;
                    }
                    placeholder.push(ch);
                }
            }
        }

        Ok(())
    }

    /// Get all unsubstituted placeholders in content
    pub fn get_unsubstituted_placeholders(content: &str) -> Vec<String> {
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_render_simple() {
        let template = Template::new(
            "test",
            "1.0.0",
            "Hello {{name}}, your email is {{email}}",
            "greeting",
        );

        let context = TemplateContext::new()
            .with_variable("name", "John")
            .with_variable("email", "john@example.com");

        let result = TemplateRenderer::render(&template, &context).unwrap();
        assert_eq!(result, "Hello John, your email is john@example.com");
    }

    #[test]
    fn test_render_with_spaces() {
        let template = Template::new(
            "test",
            "1.0.0",
            "Hello {{ name }}, your email is {{ email }}",
            "greeting",
        );

        let context = TemplateContext::new()
            .with_variable("name", "John")
            .with_variable("email", "john@example.com");

        let result = TemplateRenderer::render(&template, &context).unwrap();
        assert_eq!(result, "Hello John, your email is john@example.com");
    }

    #[test]
    fn test_render_missing_placeholder() {
        let mut template = Template::new(
            "test",
            "1.0.0",
            "Hello {{name}}, your email is {{email}}",
            "greeting",
        );
        template.required_placeholders.push("name".to_string());
        template.required_placeholders.push("email".to_string());

        let context = TemplateContext::new().with_variable("name", "John");

        let result = TemplateRenderer::render(&template, &context);
        assert!(result.is_err());
    }

    #[test]
    fn test_render_unsubstituted_placeholder() {
        let template = Template::new(
            "test",
            "1.0.0",
            "Hello {{name}}, your email is {{email}}",
            "greeting",
        );

        let context = TemplateContext::new().with_variable("name", "John");

        let result = TemplateRenderer::render(&template, &context);
        assert!(result.is_err());
    }

    #[test]
    fn test_render_with_map() {
        let template = Template::new(
            "test",
            "1.0.0",
            "Hello {{name}}, your email is {{email}}",
            "greeting",
        );

        let mut variables = HashMap::new();
        variables.insert("name".to_string(), "John".to_string());
        variables.insert("email".to_string(), "john@example.com".to_string());

        let result = TemplateRenderer::render_with_map(&template, &variables).unwrap();
        assert_eq!(result, "Hello John, your email is john@example.com");
    }

    #[test]
    fn test_get_unsubstituted_placeholders() {
        let content = "Hello {{name}}, your email is {{email}}";
        let placeholders = TemplateRenderer::get_unsubstituted_placeholders(content);
        assert_eq!(placeholders.len(), 2);
        assert!(placeholders.contains(&"name".to_string()));
        assert!(placeholders.contains(&"email".to_string()));
    }

    #[test]
    fn test_get_unsubstituted_placeholders_empty() {
        let content = "Hello John, your email is john@example.com";
        let placeholders = TemplateRenderer::get_unsubstituted_placeholders(content);
        assert_eq!(placeholders.len(), 0);
    }
}
