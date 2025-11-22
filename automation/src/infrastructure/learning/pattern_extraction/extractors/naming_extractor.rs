//! Naming pattern extractor implementation
//!
//! This module extracts naming conventions from identifiers in code.
//! It classifies identifiers by type and detects naming conventions.

use crate::infrastructure::learning::pattern_extraction::models::{
    IdentifierType, NamingConvention, NamingPattern,
};
use crate::infrastructure::learning::pattern_extraction::parsers::CodeStructure;
use crate::infrastructure::learning::pattern_extraction::traits::{
    CodeParser, NamingPatternExtractor,
};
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
            let is_function = structure
                .functions
                .iter()
                .any(|f| f.name == identifier.name);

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
        let parser =
            crate::infrastructure::learning::pattern_extraction::parsers::GenericCodeParser::new();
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
