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

