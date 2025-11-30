//! Template rendering engine
//!
//! Handles placeholder substitution, conditional sections, and template rendering.

use crate::infrastructure::generation::template::{Template, TemplateContext};
use crate::infrastructure::generation::{GenerationError, GenerationResult};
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

        // Pre-allocate buffer for substitution to reduce allocations
        let mut buffer = String::with_capacity(result.len() + 256);

        // Perform substitution with pre-allocated buffer
        // Substitute all variables (with and without spaces)
        for (key, value) in &context.variables {
            // Build placeholders without allocating in loop
            buffer.clear();
            buffer.push_str("{{");
            buffer.push_str(key);
            buffer.push_str("}}");
            result = result.replace(&buffer, value);

            // Also handle placeholders with spaces
            buffer.clear();
            buffer.push_str("{{ ");
            buffer.push_str(key);
            buffer.push_str(" }}");
            result = result.replace(&buffer, value);
        }

        // Substitute nested variables
        for (parent, nested_vars) in &context.nested {
            for (key, value) in nested_vars {
                // Build nested placeholder without allocating in loop
                buffer.clear();
                buffer.push_str("{{");
                buffer.push_str(parent);
                buffer.push('.');
                buffer.push_str(key);
                buffer.push_str("}}");
                result = result.replace(&buffer, value);

                // Also handle with spaces
                buffer.clear();
                buffer.push_str("{{ ");
                buffer.push_str(parent);
                buffer.push('.');
                buffer.push_str(key);
                buffer.push_str(" }}");
                result = result.replace(&buffer, value);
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
        // Pre-allocate result buffer to reduce allocations
        let mut result = String::with_capacity(content.len());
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
        // Pre-allocate buffers to reduce allocations
        let mut condition_type = String::with_capacity(16);
        let mut variable_name = String::with_capacity(64);
        let mut content = String::with_capacity(512);
        let mut temp_string = String::with_capacity(64);

        // Parse the condition type (if, unless, etc.)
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
        let mut depth = 1;

        while depth > 0 {
            match chars.next() {
                Some('{') if chars.peek() == Some(&'{') => {
                    chars.next(); // consume second {
                    if chars.peek() == Some(&'/') {
                        chars.next(); // consume /
                        temp_string.clear();
                        while let Some(&ch) = chars.peek() {
                            if ch == '}' {
                                break;
                            }
                            temp_string.push(ch);
                            chars.next();
                        }

                        if temp_string == condition_type {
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
                        content.push_str(&temp_string);
                    } else if chars.peek() == Some(&'#') {
                        chars.next(); // consume #
                        temp_string.clear();
                        while let Some(&ch) = chars.peek() {
                            if ch == ' ' || ch == '}' {
                                break;
                            }
                            temp_string.push(ch);
                            chars.next();
                        }

                        if temp_string == condition_type {
                            depth += 1;
                        }

                        content.push('{');
                        content.push('{');
                        content.push('#');
                        content.push_str(&temp_string);
                    } else {
                        content.push('{');
                        content.push('{');
                    }
                },
                Some(ch) => content.push(ch),
                None => {
                    return Err(GenerationError::validation_failed(format!(
                        "Unclosed conditional block: {{{{#{}}}}}",
                        condition_type
                    )))
                },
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
            },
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
        // Use stack-allocated buffer for placeholder validation (typically < 64 bytes)
        let mut placeholder = String::with_capacity(64);

        while let Some(ch) = chars.next() {
            if ch == '{' && chars.peek() == Some(&'{') {
                chars.next(); // consume second {
                placeholder.clear();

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
        // Pre-allocate vector with reasonable capacity
        let mut placeholders = Vec::with_capacity(16);
        let mut chars = content.chars().peekable();
        // Use stack-allocated buffer for placeholder names (typically < 64 bytes)
        let mut placeholder = String::with_capacity(64);

        while let Some(ch) = chars.next() {
            if ch == '{' && chars.peek() == Some(&'{') {
                chars.next(); // consume second {
                placeholder.clear();

                while let Some(ch) = chars.next() {
                    if ch == '}' && chars.peek() == Some(&'}') {
                        chars.next(); // consume second }
                        let trimmed = placeholder.trim();
                        if !trimmed.is_empty() && !placeholders.contains(&trimmed.to_string()) {
                            placeholders.push(trimmed.to_string());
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
    use proptest::prelude::*;

    // Property 3: Heap Reduction Maintains Memory Safety
    // **Feature: f14-memory-optimization, Property 3: Heap Reduction Maintains Memory Safety**
    // **Validates: Requirements F14-4**
    //
    // This property verifies that heap reduction optimizations in the template renderer
    // maintain memory safety and correctness. The renderer should produce identical results
    // regardless of internal buffer allocation strategies.
    proptest! {
        #[test]
        fn prop_template_rendering_maintains_correctness(
            key in r"[a-zA-Z_][a-zA-Z0-9_]{0,20}",
            value in r"[a-zA-Z0-9 ]{1,50}",
            prefix in r"[a-zA-Z0-9 ]{0,50}",
            suffix in r"[a-zA-Z0-9 ]{0,50}"
        ) {
            // Create a template with a placeholder
            let placeholder = format!("{{{{{}}}}}", key);
            let template_content = format!("{}{}{}", prefix, placeholder, suffix);

            let template = Template::new(
                "test",
                "1.0.0",
                template_content,
                "test"
            );

            // Create context with the value
            let mut context = TemplateContext::new();
            context.variables.insert(key.clone(), value.clone());

            // Render the template
            let result = TemplateRenderer::render(&template, &context);

            // Verify rendering succeeds
            prop_assert!(result.is_ok(), "Template rendering should succeed");

            // Verify the placeholder was substituted
            let rendered = result.unwrap();
            prop_assert!(!rendered.contains(&placeholder), "Placeholder should be substituted");
            prop_assert!(rendered.contains(&value), "Value should be in rendered output");
            prop_assert!(rendered.contains(&prefix), "Prefix should be preserved");
            prop_assert!(rendered.contains(&suffix), "Suffix should be preserved");
        }
    }

    // Property: Placeholder detection maintains correctness
    proptest! {
        #[test]
        fn prop_placeholder_detection_correctness(
            placeholder_name in r"[a-zA-Z_][a-zA-Z0-9_]{0,20}",
            prefix in r"[a-zA-Z0-9 ]{0,50}",
            suffix in r"[a-zA-Z0-9 ]{0,50}"
        ) {
            // Create content with a placeholder
            let placeholder = format!("{{{{{}}}}}", placeholder_name);
            let content_with_placeholder = format!("{}{}{}", prefix, placeholder, suffix);

            // Get unsubstituted placeholders
            let placeholders = TemplateRenderer::get_unsubstituted_placeholders(&content_with_placeholder);

            // Verify the placeholder is detected
            prop_assert!(
                placeholders.contains(&placeholder_name),
                "Placeholder should be detected"
            );

            // Verify no duplicates
            let total_count = placeholders.iter().filter(|p| *p == &placeholder_name).count();
            prop_assert_eq!(total_count, 1, "Placeholder should appear exactly once in results");
            prop_assert_eq!(placeholders.len(), 1, "Should have exactly one unique placeholder");
        }
    }

    // Property: Conditional processing maintains correctness
    proptest! {
        #[test]
        fn prop_conditional_processing_correctness(
            content in r"[a-zA-Z0-9 ]{10,100}",
            var_name in r"[a-zA-Z_][a-zA-Z0-9_]{0,20}"
        ) {
            // Create template with conditional - use safe format
            let template_content = format!("START{{{{#if {}}}}}{}{{{{/if}}}}END", var_name, content);
            let template = Template::new(
                "test",
                "1.0.0",
                template_content,
                "test"
            );

            // Test with variable present
            let mut context_with_var = TemplateContext::new();
            context_with_var.variables.insert(var_name.clone(), "value".to_string());

            let result_with_var = TemplateRenderer::render(&template, &context_with_var);
            prop_assert!(result_with_var.is_ok(), "Rendering with variable should succeed");
            let rendered_with = result_with_var.unwrap();
            prop_assert!(rendered_with.contains(&content), "Content should be included when variable exists");
            prop_assert!(rendered_with.contains("START"), "START should be preserved");
            prop_assert!(rendered_with.contains("END"), "END should be preserved");

            // Test without variable
            let context_without_var = TemplateContext::new();
            let result_without_var = TemplateRenderer::render(&template, &context_without_var);
            prop_assert!(result_without_var.is_ok(), "Rendering without variable should succeed");
            let rendered_without = result_without_var.unwrap();
            prop_assert!(!rendered_without.contains(&content), "Content should be excluded when variable doesn't exist");
            prop_assert!(rendered_without.contains("START"), "START should be preserved");
            prop_assert!(rendered_without.contains("END"), "END should be preserved");
        }
    }

    // Unit test: Basic placeholder substitution
    #[test]
    fn test_basic_placeholder_substitution() {
        let template = Template::new(
            "test",
            "1.0.0",
            "Hello {{name}}, welcome to {{place}}!",
            "test",
        );

        let mut context = TemplateContext::new();
        context
            .variables
            .insert("name".to_string(), "Alice".to_string());
        context
            .variables
            .insert("place".to_string(), "Wonderland".to_string());

        let result = TemplateRenderer::render(&template, &context).unwrap();
        assert_eq!(result, "Hello Alice, welcome to Wonderland!");
    }

    // Unit test: Conditional inclusion
    #[test]
    fn test_conditional_inclusion() {
        let template = Template::new(
            "test",
            "1.0.0",
            "{{#if premium}}Premium content{{/if}}",
            "test",
        );

        let mut context = TemplateContext::new();
        context
            .variables
            .insert("premium".to_string(), "true".to_string());

        let result = TemplateRenderer::render(&template, &context).unwrap();
        assert_eq!(result, "Premium content");
    }

    // Unit test: Conditional exclusion
    #[test]
    fn test_conditional_exclusion() {
        let template = Template::new(
            "test",
            "1.0.0",
            "{{#if premium}}Premium content{{/if}}",
            "test",
        );

        let context = TemplateContext::new();

        let result = TemplateRenderer::render(&template, &context).unwrap();
        assert_eq!(result, "");
    }

    // Unit test: Placeholder detection
    #[test]
    fn test_placeholder_detection() {
        let content = "Hello {{name}}, your email is {{email}}";
        let placeholders = TemplateRenderer::get_unsubstituted_placeholders(content);

        assert_eq!(placeholders.len(), 2);
        assert!(placeholders.contains(&"name".to_string()));
        assert!(placeholders.contains(&"email".to_string()));
    }

    // Unit test: No duplicate placeholders
    #[test]
    fn test_no_duplicate_placeholders() {
        let content = "{{name}} and {{name}} again";
        let placeholders = TemplateRenderer::get_unsubstituted_placeholders(content);

        assert_eq!(placeholders.len(), 1);
        assert_eq!(placeholders[0], "name");
    }
}
