//! Naming pattern extractor implementation
//!
//! This module extracts naming conventions from identifiers in code.
//! It classifies identifiers by type and detects naming conventions.

use crate::learning::pattern_extraction::traits::{CodeParser, NamingPatternExtractor};
use crate::learning::pattern_extraction::models::{
    IdentifierType, NamingConvention, NamingPattern,
};
use crate::learning::pattern_extraction::parsers::CodeStructure;
use anyhow::Result;
use async_trait::async_trait;

/// Concrete implementation of NamingPatternExtractor
pub struct DefaultNamingPatternExtractor;

impl DefaultNamingPatternExtractor {
    /// Create a new naming pattern extractor
    pub fn new() -> Self {
        DefaultNamingPatternExtractor
    }

    /// Detect naming convention from a single identifier name
    pub fn detect_convention_for_name(&self, name: &str) -> NamingConvention {
        // Check for UPPER_CASE (all uppercase with underscores)
        if name.chars().all(|c| c.is_uppercase() || c == '_') && name.contains('_') {
            return NamingConvention::UpperCase;
        }

        // Check for kebab-case (lowercase with hyphens)
        if name.contains('-') && name.chars().all(|c| c.is_lowercase() || c == '-') {
            return NamingConvention::KebabCase;
        }

        // Check for snake_case (lowercase with underscores)
        if name.contains('_') && name.chars().all(|c| c.is_lowercase() || c == '_') {
            return NamingConvention::SnakeCase;
        }

        // Check for PascalCase (starts with uppercase, no separators)
        if name.chars().next().map_or(false, |c| c.is_uppercase())
            && !name.contains('_')
            && !name.contains('-')
            && name.chars().all(|c| c.is_alphanumeric())
        {
            // PascalCase: starts with uppercase
            // This includes both single-word (User) and multi-word (UserService)
            return NamingConvention::PascalCase;
        }

        // Check for camelCase (starts with lowercase, has internal capitals)
        if name.chars().next().map_or(false, |c| c.is_lowercase())
            && !name.contains('_')
            && !name.contains('-')
            && name.chars().any(|c| c.is_uppercase())
        {
            return NamingConvention::CamelCase;
        }

        // Default to camelCase for simple lowercase names
        NamingConvention::CamelCase
    }

    /// Extract all identifiers from code structure
    fn extract_identifiers_from_structure(
        &self,
        structure: &CodeStructure,
    ) -> Vec<(String, IdentifierType, String)> {
        let mut identifiers = Vec::new();

        // Extract class names
        for class in &structure.classes {
            identifiers.push((
                class.name.clone(),
                IdentifierType::Class,
                format!("class definition at line {}", class.line),
            ));
        }

        // Extract function names
        for function in &structure.functions {
            identifiers.push((
                function.name.clone(),
                IdentifierType::Function,
                format!("function definition at line {}", function.line),
            ));
        }

        // Extract variable names from identifiers
        for identifier in &structure.identifiers {
            // Skip if it's already captured as class or function
            let is_class = structure.classes.iter().any(|c| c.name == identifier.name);
            let is_function = structure.functions.iter().any(|f| f.name == identifier.name);

            if !is_class && !is_function {
                identifiers.push((
                    identifier.name.clone(),
                    IdentifierType::Variable,
                    format!("identifier at line {}", identifier.line),
                ));
            }
        }

        identifiers
    }
}

impl Default for DefaultNamingPatternExtractor {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl NamingPatternExtractor for DefaultNamingPatternExtractor {
    async fn extract(&self, code: &str, language: &str) -> Result<Vec<NamingPattern>> {
        // Parse code to extract structure
        let parser = crate::learning::pattern_extraction::parsers::GenericCodeParser::new();
        let structure = parser.parse(code, language).await?;

        let mut patterns = Vec::new();

        // Extract identifiers from structure
        let identifiers = self.extract_identifiers_from_structure(&structure);

        for (name, id_type, context) in identifiers {
            let convention = self.detect_convention_for_name(&name);
            patterns.push(NamingPattern {
                identifier_name: name,
                identifier_type: id_type,
                naming_convention: convention,
                context,
            });
        }

        Ok(patterns)
    }

    fn classify_identifier(&self, _name: &str, context: &str) -> IdentifierType {
        // Classify based on context hints
        if context.contains("class") {
            IdentifierType::Class
        } else if context.contains("function") || context.contains("method") {
            IdentifierType::Function
        } else if context.contains("file") {
            IdentifierType::File
        } else {
            IdentifierType::Variable
        }
    }

    fn detect_convention(&self, names: &[String]) -> NamingConvention {
        if names.is_empty() {
            return NamingConvention::CamelCase;
        }

        // Count conventions using a vector of tuples instead of HashMap
        let mut convention_counts: Vec<(NamingConvention, usize)> = Vec::new();

        for name in names {
            let convention = self.detect_convention_for_name(name);
            if let Some(entry) = convention_counts.iter_mut().find(|(c, _)| *c == convention) {
                entry.1 += 1;
            } else {
                convention_counts.push((convention, 1));
            }
        }

        // Return the most common convention
        convention_counts
            .into_iter()
            .max_by_key(|(_, count)| *count)
            .map(|(convention, _)| convention)
            .unwrap_or(NamingConvention::CamelCase)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_pascal_case() {
        let extractor = DefaultNamingPatternExtractor::new();
        assert_eq!(
            extractor.detect_convention_for_name("UserService"),
            NamingConvention::PascalCase
        );
        assert_eq!(
            extractor.detect_convention_for_name("HttpClient"),
            NamingConvention::PascalCase
        );
    }

    #[test]
    fn test_detect_camel_case() {
        let extractor = DefaultNamingPatternExtractor::new();
        assert_eq!(
            extractor.detect_convention_for_name("getUserName"),
            NamingConvention::CamelCase
        );
        assert_eq!(
            extractor.detect_convention_for_name("createHttpClient"),
            NamingConvention::CamelCase
        );
    }

    #[test]
    fn test_detect_snake_case() {
        let extractor = DefaultNamingPatternExtractor::new();
        assert_eq!(
            extractor.detect_convention_for_name("get_user_name"),
            NamingConvention::SnakeCase
        );
        assert_eq!(
            extractor.detect_convention_for_name("create_http_client"),
            NamingConvention::SnakeCase
        );
    }

    #[test]
    fn test_detect_kebab_case() {
        let extractor = DefaultNamingPatternExtractor::new();
        assert_eq!(
            extractor.detect_convention_for_name("get-user-name"),
            NamingConvention::KebabCase
        );
        assert_eq!(
            extractor.detect_convention_for_name("create-http-client"),
            NamingConvention::KebabCase
        );
    }

    #[test]
    fn test_detect_upper_case() {
        let extractor = DefaultNamingPatternExtractor::new();
        assert_eq!(
            extractor.detect_convention_for_name("MAX_SIZE"),
            NamingConvention::UpperCase
        );
        assert_eq!(
            extractor.detect_convention_for_name("API_KEY"),
            NamingConvention::UpperCase
        );
    }

    #[test]
    fn test_classify_identifier() {
        let extractor = DefaultNamingPatternExtractor::new();
        assert_eq!(
            extractor.classify_identifier("User", "class definition"),
            IdentifierType::Class
        );
        assert_eq!(
            extractor.classify_identifier("getUserName", "function definition"),
            IdentifierType::Function
        );
        assert_eq!(
            extractor.classify_identifier("userName", "variable"),
            IdentifierType::Variable
        );
    }

    #[test]
    fn test_detect_convention_from_list() {
        let extractor = DefaultNamingPatternExtractor::new();
        let names = vec![
            "getUserName".to_string(),
            "createUser".to_string(),
            "deleteUser".to_string(),
        ];
        assert_eq!(
            extractor.detect_convention(&names),
            NamingConvention::CamelCase
        );
    }

    #[test]
    fn test_detect_convention_empty_list() {
        let extractor = DefaultNamingPatternExtractor::new();
        let names = vec![];
        assert_eq!(
            extractor.detect_convention(&names),
            NamingConvention::CamelCase
        );
    }

    #[tokio::test]
    async fn test_extract_typescript() {
        let extractor = DefaultNamingPatternExtractor::new();
        let code = r#"
            class UserService {
                getUserName() {
                    let userName = "John";
                }
            }
        "#;

        let result = extractor.extract(code, "typescript").await;
        assert!(result.is_ok());

        let patterns = result.unwrap();
        assert!(!patterns.is_empty());

        // Check that we extracted class name
        let class_pattern = patterns
            .iter()
            .find(|p| p.identifier_type == IdentifierType::Class);
        assert!(class_pattern.is_some());
    }

    #[tokio::test]
    async fn test_extract_python() {
        let extractor = DefaultNamingPatternExtractor::new();
        let code = r#"
            class UserService:
                def get_user_name(self):
                    user_name = "John"
        "#;

        let result = extractor.extract(code, "python").await;
        assert!(result.is_ok());

        let patterns = result.unwrap();
        assert!(!patterns.is_empty());
    }
}
