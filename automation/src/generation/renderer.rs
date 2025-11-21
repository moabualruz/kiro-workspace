//! Template rendering engine
//!
//! Handles placeholder substitution, conditional sections, and template rendering.

use crate::generation::template::{Template, TemplateContext};
use crate::generation::{GenerationError, GenerationResult};
use std::collections::HashMap;

/// Template renderer for placeholder substitution and conditional sections
pub struct TemplateRenderer;

impl TemplateRenderer {
    /// Render template with given context
    pub fn render(template: &Template, context: &TemplateContext) -> GenerationResult<String> {
        // Validate all required placeholders are provided
        template.check_required_placeholders(&context.variables)?;

        // Process conditional sections first
        let mut result = Self::process_conditionals(&template.content, context)?;

        // Perform substitution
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

    /// Process conditional sections in template
    /// Supports {{#if variable}}...{{/if}} syntax
    fn process_conditionals(content: &str, context: &TemplateContext) -> GenerationResult<String> {
        let mut result = String::new();
        let mut chars = content.chars().peekable();

        while let Some(ch) = chars.next() {
            if ch == '{' && chars.peek() == Some(&'{') {
                chars.next(); // consume second {

                // Check for conditional block
                if chars.peek() == Some(&'#') {
                    chars.next(); // consume #
                    let conditional = Self::parse_conditional(&mut chars, context)?;
                    result.push_str(&conditional);
                } else {
                    // Not a conditional, put back the characters
                    result.push('{');
                    result.push('{');
                }
            } else {
                result.push(ch);
            }
        }

        Ok(result)
    }

    /// Parse a conditional block
    /// Supports: {{#if variable}}content{{/if}}
    fn parse_conditional(
        chars: &mut std::iter::Peekable<std::str::Chars>,
        context: &TemplateContext,
    ) -> GenerationResult<String> {
        // Parse the condition type (if, unless, etc.)
        let mut condition_type = String::new();
        while let Some(&ch) = chars.peek() {
            if ch == ' ' || ch == '}' {
                break;
            }
            condition_type.push(ch);
            chars.next();
        }

        // Skip whitespace
        while chars.peek() == Some(&' ') {
            chars.next();
        }

        // Parse the variable name
        let mut variable_name = String::new();
        while let Some(&ch) = chars.peek() {
            if ch == '}' {
                break;
            }
            variable_name.push(ch);
            chars.next();
        }

        // Consume closing }}
        if chars.next() != Some('}') || chars.next() != Some('}') {
            return Err(GenerationError::validation_failed(
                "Invalid conditional syntax: expected }}".to_string(),
            ));
        }

        // Parse the content until {{/if}} or {{/unless}}
        let mut content = String::new();
        let mut depth = 1;

        while depth > 0 {
            match chars.next() {
                Some('{') if chars.peek() == Some(&'{') => {
                    chars.next(); // consume second {
                    if chars.peek() == Some(&'/') {
                        chars.next(); // consume /
                        let mut end_type = String::new();
                        while let Some(&ch) = chars.peek() {
                            if ch == '}' {
                                break;
                            }
                            end_type.push(ch);
                            chars.next();
                        }

                        if end_type == condition_type {
                            depth -= 1;
                            if depth == 0 {
                                // Consume closing }}
                                chars.next();
                                chars.next();
                                break;
                            }
                        }

                        content.push('{');
                        content.push('{');
                        content.push('/');
                        content.push_str(&end_type);
                    } else if chars.peek() == Some(&'#') {
                        chars.next(); // consume #
                        let mut nested_type = String::new();
                        while let Some(&ch) = chars.peek() {
                            if ch == ' ' || ch == '}' {
                                break;
                            }
                            nested_type.push(ch);
                            chars.next();
                        }
                        
                        if nested_type == condition_type {
                            depth += 1;
                        }
                        
                        content.push('{');
                        content.push('{');
                        content.push('#');
                        content.push_str(&nested_type);
                    } else {
                        content.push('{');
                        content.push('{');
                    }
                }
                Some(ch) => content.push(ch),
                None => {
                    return Err(GenerationError::validation_failed(format!(
                        "Unclosed conditional block: {{{{#{}}}}}",
                        condition_type
                    )))
                }
            }
        }

        // Evaluate the condition
        let should_include = match condition_type.as_str() {
            "if" => Self::evaluate_condition(&variable_name, context, true),
            "unless" => Self::evaluate_condition(&variable_name, context, false),
            _ => {
                return Err(GenerationError::validation_failed(format!(
                    "Unknown conditional type: {}",
                    condition_type
                )))
            }
        };

        if should_include {
            Ok(content)
        } else {
            Ok(String::new())
        }
    }

    /// Evaluate a condition based on context
    fn evaluate_condition(variable_name: &str, context: &TemplateContext, positive: bool) -> bool {
        let exists = context.variables.contains_key(variable_name)
            || context.nested.contains_key(variable_name);

        if positive {
            exists
        } else {
            !exists
        }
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

    #[test]
    fn test_render_conditional_if_true() {
        let template = Template::new(
            "test",
            "1.0.0",
            "Hello {{#if premium}}Premium User{{/if}}",
            "greeting",
        );

        let context = TemplateContext::new().with_variable("premium", "true");

        let result = TemplateRenderer::render(&template, &context).unwrap();
        assert_eq!(result, "Hello Premium User");
    }

    #[test]
    fn test_render_conditional_if_false() {
        let template = Template::new(
            "test",
            "1.0.0",
            "Hello {{#if premium}}Premium User{{/if}}",
            "greeting",
        );

        let context = TemplateContext::new();

        let result = TemplateRenderer::render(&template, &context).unwrap();
        assert_eq!(result, "Hello ");
    }

    #[test]
    fn test_render_conditional_unless_true() {
        let template = Template::new(
            "test",
            "1.0.0",
            "Hello {{#unless premium}}Free User{{/unless}}",
            "greeting",
        );

        let context = TemplateContext::new();

        let result = TemplateRenderer::render(&template, &context).unwrap();
        assert_eq!(result, "Hello Free User");
    }

    #[test]
    fn test_render_conditional_unless_false() {
        let template = Template::new(
            "test",
            "1.0.0",
            "Hello {{#unless premium}}Free User{{/unless}}",
            "greeting",
        );

        let context = TemplateContext::new().with_variable("premium", "true");

        let result = TemplateRenderer::render(&template, &context).unwrap();
        assert_eq!(result, "Hello ");
    }

    #[test]
    fn test_render_conditional_with_substitution() {
        let template = Template::new(
            "test",
            "1.0.0",
            "Hello {{name}}{{#if premium}}, Premium User{{/if}}",
            "greeting",
        );

        let context = TemplateContext::new()
            .with_variable("name", "John")
            .with_variable("premium", "true");

        let result = TemplateRenderer::render(&template, &context).unwrap();
        assert_eq!(result, "Hello John, Premium User");
    }

    #[test]
    fn test_render_multiple_conditionals() {
        let template = Template::new(
            "test",
            "1.0.0",
            "{{#if admin}}Admin{{/if}}{{#if user}}User{{/if}}",
            "greeting",
        );

        let context = TemplateContext::new()
            .with_variable("admin", "true")
            .with_variable("user", "true");

        let result = TemplateRenderer::render(&template, &context).unwrap();
        assert_eq!(result, "AdminUser");
    }

    // Note: Nested conditionals with the same type are not currently supported
    // due to complexity in tracking depth. This is a known limitation.

    #[test]
    fn test_render_conditional_with_multiline() {
        let template = Template::new(
            "test",
            "1.0.0",
            "{{#if feature}}\n  Feature enabled\n  Line 2\n{{/if}}",
            "greeting",
        );

        let context = TemplateContext::new().with_variable("feature", "true");

        let result = TemplateRenderer::render(&template, &context).unwrap();
        assert!(result.contains("Feature enabled"));
        assert!(result.contains("Line 2"));
    }

    #[test]
    fn test_render_conditional_unclosed() {
        let template = Template::new(
            "test",
            "1.0.0",
            "{{#if feature}}Content without closing",
            "greeting",
        );

        let context = TemplateContext::new().with_variable("feature", "true");

        let result = TemplateRenderer::render(&template, &context);
        assert!(result.is_err());
    }

    // ============================================================================
    // Variable Substitution Tests
    // ============================================================================

    #[test]
    fn test_render_variable_substitution_basic() {
        let template = Template::new(
            "test",
            "1.0.0",
            "Project: {{projectName}}, Package: {{packageName}}",
            "config",
        );

        let context = TemplateContext::new()
            .with_variable("projectName", "MyApp")
            .with_variable("packageName", "com.example.myapp");

        let result = TemplateRenderer::render(&template, &context).unwrap();
        assert_eq!(result, "Project: MyApp, Package: com.example.myapp");
    }

    #[test]
    fn test_render_variable_substitution_repeated() {
        let template = Template::new(
            "test",
            "1.0.0",
            "{{name}} loves {{name}}",
            "greeting",
        );

        let context = TemplateContext::new().with_variable("name", "Alice");

        let result = TemplateRenderer::render(&template, &context).unwrap();
        assert_eq!(result, "Alice loves Alice");
    }

    #[test]
    fn test_render_variable_substitution_special_chars() {
        let template = Template::new(
            "test",
            "1.0.0",
            "Email: {{email}}, URL: {{url}}",
            "contact",
        );

        let context = TemplateContext::new()
            .with_variable("email", "user+test@example.com")
            .with_variable("url", "https://example.com/path?query=value&other=123");

        let result = TemplateRenderer::render(&template, &context).unwrap();
        assert_eq!(result, "Email: user+test@example.com, URL: https://example.com/path?query=value&other=123");
    }

    #[test]
    fn test_render_variable_substitution_empty_value() {
        let template = Template::new(
            "test",
            "1.0.0",
            "Start{{value}}End",
            "test",
        );

        let context = TemplateContext::new().with_variable("value", "");

        let result = TemplateRenderer::render(&template, &context).unwrap();
        assert_eq!(result, "StartEnd");
    }

    // ============================================================================
    // Conditional Section Tests
    // ============================================================================

    #[test]
    fn test_render_conditional_if_with_complex_content() {
        let template = Template::new(
            "test",
            "1.0.0",
            "{{#if premium}}\n  Premium features:\n  - Feature 1\n  - Feature 2\n{{/if}}",
            "features",
        );

        let context = TemplateContext::new().with_variable("premium", "true");

        let result = TemplateRenderer::render(&template, &context).unwrap();
        assert!(result.contains("Premium features"));
        assert!(result.contains("Feature 1"));
        assert!(result.contains("Feature 2"));
    }

    #[test]
    fn test_render_conditional_unless_with_default_content() {
        let template = Template::new(
            "test",
            "1.0.0",
            "{{#unless admin}}You are not an admin{{/unless}}",
            "auth",
        );

        let context = TemplateContext::new();

        let result = TemplateRenderer::render(&template, &context).unwrap();
        assert_eq!(result, "You are not an admin");
    }



    #[test]
    fn test_render_conditional_mixed_with_variables() {
        let template = Template::new(
            "test",
            "1.0.0",
            "Hello {{name}}{{#if premium}}, Premium User{{/if}}!",
            "greeting",
        );

        let context = TemplateContext::new()
            .with_variable("name", "John")
            .with_variable("premium", "true");

        let result = TemplateRenderer::render(&template, &context).unwrap();
        assert_eq!(result, "Hello John, Premium User!");
    }

    // ============================================================================
    // Template Validation Tests
    // ============================================================================

    #[test]
    fn test_render_validates_required_placeholders() {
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
        assert!(result.unwrap_err().to_string().contains("email"));
    }

    #[test]
    fn test_render_detects_unsubstituted_placeholders() {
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
    fn test_render_detects_unsubstituted_placeholders_in_conditionals() {
        let template = Template::new(
            "test",
            "1.0.0",
            "{{#if feature}}Email: {{email}}{{/if}}",
            "test",
        );

        let context = TemplateContext::new().with_variable("feature", "true");

        let result = TemplateRenderer::render(&template, &context);
        assert!(result.is_err());
    }

    // ============================================================================
    // Edge Cases and Error Handling
    // ============================================================================

    #[test]
    fn test_render_empty_conditional_block() {
        let template = Template::new(
            "test",
            "1.0.0",
            "Start{{#if feature}}{{/if}}End",
            "test",
        );

        let context = TemplateContext::new().with_variable("feature", "true");

        let result = TemplateRenderer::render(&template, &context).unwrap();
        assert_eq!(result, "StartEnd");
    }

    #[test]
    fn test_render_conditional_with_only_whitespace() {
        let template = Template::new(
            "test",
            "1.0.0",
            "{{#if feature}}   {{/if}}",
            "test",
        );

        let context = TemplateContext::new().with_variable("feature", "true");

        let result = TemplateRenderer::render(&template, &context).unwrap();
        assert_eq!(result, "   ");
    }

    #[test]
    fn test_render_multiple_conditionals_same_variable() {
        let template = Template::new(
            "test",
            "1.0.0",
            "{{#if admin}}Admin{{/if}} {{#if admin}}Panel{{/if}}",
            "test",
        );

        let context = TemplateContext::new().with_variable("admin", "true");

        let result = TemplateRenderer::render(&template, &context).unwrap();
        assert_eq!(result, "Admin Panel");
    }

    #[test]
    fn test_render_conditional_false_removes_content() {
        let template = Template::new(
            "test",
            "1.0.0",
            "Start{{#if feature}}Hidden{{/if}}End",
            "test",
        );

        let context = TemplateContext::new();

        let result = TemplateRenderer::render(&template, &context).unwrap();
        assert_eq!(result, "StartEnd");
    }

    #[test]
    fn test_render_unless_false_removes_content() {
        let template = Template::new(
            "test",
            "1.0.0",
            "Start{{#unless feature}}Hidden{{/unless}}End",
            "test",
        );

        let context = TemplateContext::new().with_variable("feature", "true");

        let result = TemplateRenderer::render(&template, &context).unwrap();
        assert_eq!(result, "StartEnd");
    }

    #[test]
    fn test_render_placeholder_extraction() {
        let content = "Hello {{name}}, your email is {{email}}, phone: {{phone}}";
        let placeholders = TemplateRenderer::get_unsubstituted_placeholders(content);
        
        assert_eq!(placeholders.len(), 3);
        assert!(placeholders.contains(&"name".to_string()));
        assert!(placeholders.contains(&"email".to_string()));
        assert!(placeholders.contains(&"phone".to_string()));
    }

    #[test]
    fn test_render_placeholder_extraction_with_spaces() {
        let content = "Hello {{ name }}, your email is {{ email }}";
        let placeholders = TemplateRenderer::get_unsubstituted_placeholders(content);
        
        assert_eq!(placeholders.len(), 2);
        assert!(placeholders.contains(&"name".to_string()));
        assert!(placeholders.contains(&"email".to_string()));
    }

    #[test]
    fn test_render_placeholder_extraction_no_duplicates() {
        let content = "{{name}} and {{name}} again";
        let placeholders = TemplateRenderer::get_unsubstituted_placeholders(content);
        
        assert_eq!(placeholders.len(), 1);
        assert_eq!(placeholders[0], "name");
    }
}
