//! Glossary Extraction Engine
//!
//! Extracts domain glossary terms from business documents and requirements.
//! Implements interactive glossary building with AI assistance.

use super::domain_discovery::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Glossary extraction engine
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlossaryExtractor {
    /// Extracted terms
    pub terms: HashMap<String, GlossaryTerm>,
    /// Extraction statistics
    pub statistics: ExtractionStatistics,
}

/// Extraction statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractionStatistics {
    /// Number of terms extracted
    pub terms_extracted: usize,
    /// Number of synonyms found
    pub synonyms_found: usize,
    /// Number of relationships identified
    pub relationships_identified: usize,
    /// Extraction confidence (0.0 to 1.0)
    pub confidence: f64,
}

impl GlossaryExtractor {
    /// Create a new glossary extractor
    pub fn new() -> Self {
        GlossaryExtractor {
            terms: HashMap::new(),
            statistics: ExtractionStatistics {
                terms_extracted: 0,
                synonyms_found: 0,
                relationships_identified: 0,
                confidence: 0.0,
            },
        }
    }

    /// Extract glossary from text
    pub fn extract_from_text(&mut self, text: &str) -> DomainDiscoveryResult<Vec<String>> {
        let mut extracted_terms = Vec::new();

        // Simple extraction: split by common delimiters and filter
        let words: Vec<&str> = text
            .split(|c: char| c.is_whitespace() || c == ',' || c == '.')
            .filter(|w| !w.is_empty() && w.len() > 3)
            .collect();

        // Extract potential terms (capitalized words or common domain terms)
        for word in words {
            if word.chars().next().map_or(false, |c| c.is_uppercase()) {
                let term = word.to_string();
                if !self.terms.contains_key(&term) {
                    extracted_terms.push(term.clone());
                    self.terms.insert(
                        term.clone(),
                        GlossaryTerm::new(term, "Extracted from requirements".to_string()),
                    );
                    self.statistics.terms_extracted += 1;
                }
            }
        }

        Ok(extracted_terms)
    }

    /// Add a term to the glossary
    pub fn add_term(&mut self, term: GlossaryTerm) -> DomainDiscoveryResult<()> {
        if term.term.is_empty() {
            return Err(DomainDiscoveryError::InvalidTerm(
                "Term name cannot be empty".to_string(),
            ));
        }

        self.terms.insert(term.term.clone(), term);
        self.statistics.terms_extracted += 1;
        Ok(())
    }

    /// Get a term
    pub fn get_term(&self, name: &str) -> Option<&GlossaryTerm> {
        self.terms.get(name)
    }

    /// Update a term
    pub fn update_term(&mut self, term: GlossaryTerm) -> DomainDiscoveryResult<()> {
        if !self.terms.contains_key(&term.term) {
            return Err(DomainDiscoveryError::InvalidTerm(format!(
                "Term '{}' not found",
                term.term
            )));
        }

        self.terms.insert(term.term.clone(), term);
        Ok(())
    }

    /// Add synonym to a term
    pub fn add_synonym(&mut self, term_name: &str, synonym: String) -> DomainDiscoveryResult<()> {
        if let Some(term) = self.terms.get_mut(term_name) {
            term.add_synonym(synonym);
            self.statistics.synonyms_found += 1;
            Ok(())
        } else {
            Err(DomainDiscoveryError::InvalidTerm(format!(
                "Term '{}' not found",
                term_name
            )))
        }
    }

    /// Add related term
    pub fn add_related_term(
        &mut self,
        term_name: &str,
        related: String,
    ) -> DomainDiscoveryResult<()> {
        if let Some(term) = self.terms.get_mut(term_name) {
            term.add_related_term(related);
            self.statistics.relationships_identified += 1;
            Ok(())
        } else {
            Err(DomainDiscoveryError::InvalidTerm(format!(
                "Term '{}' not found",
                term_name
            )))
        }
    }

    /// Add example to a term
    pub fn add_example(&mut self, term_name: &str, example: String) -> DomainDiscoveryResult<()> {
        if let Some(term) = self.terms.get_mut(term_name) {
            term.add_example(example);
            Ok(())
        } else {
            Err(DomainDiscoveryError::InvalidTerm(format!(
                "Term '{}' not found",
                term_name
            )))
        }
    }

    /// Get all terms
    pub fn get_all_terms(&self) -> Vec<&GlossaryTerm> {
        self.terms.values().collect()
    }

    /// Get glossary as YAML
    pub fn to_yaml(&self) -> DomainDiscoveryResult<String> {
        let glossary_data = serde_yaml::to_string(&self.terms)
            .map_err(|e| DomainDiscoveryError::ParseError(e.to_string()))?;
        Ok(glossary_data)
    }

    /// Get glossary as Markdown
    pub fn to_markdown(&self) -> String {
        let mut markdown = String::from("# Domain Glossary\n\n");

        for term in self.get_all_terms() {
            markdown.push_str(&format!("## {}\n\n", term.term));
            markdown.push_str(&format!("**Definition**: {}\n\n", term.definition));

            if !term.synonyms.is_empty() {
                markdown.push_str("**Synonyms**: ");
                markdown.push_str(&term.synonyms.join(", "));
                markdown.push_str("\n\n");
            }

            if !term.related_terms.is_empty() {
                markdown.push_str("**Related Terms**: ");
                markdown.push_str(&term.related_terms.join(", "));
                markdown.push_str("\n\n");
            }

            if !term.examples.is_empty() {
                markdown.push_str("**Examples**:\n");
                for example in &term.examples {
                    markdown.push_str(&format!("- {}\n", example));
                }
                markdown.push_str("\n");
            }
        }

        markdown
    }

    /// Validate glossary consistency
    pub fn validate(&self) -> Vec<ValidationIssue> {
        let mut issues = Vec::new();

        // Check for undefined related terms
        for term in self.terms.values() {
            for related in &term.related_terms {
                if !self.terms.contains_key(related) {
                    issues.push(ValidationIssue {
                        term: term.term.clone(),
                        issue_type: ValidationIssueType::UndefinedRelatedTerm,
                        message: format!("Related term '{}' is not defined", related),
                    });
                }
            }
        }

        // Check for circular relationships
        for term in self.terms.values() {
            for related in &term.related_terms {
                if let Some(related_term) = self.terms.get(related) {
                    if related_term.related_terms.contains(&term.term) {
                        issues.push(ValidationIssue {
                            term: term.term.clone(),
                            issue_type: ValidationIssueType::CircularRelationship,
                            message: format!(
                                "Circular relationship between '{}' and '{}'",
                                term.term, related
                            ),
                        });
                    }
                }
            }
        }

        issues
    }

    /// Get statistics
    pub fn get_statistics(&self) -> &ExtractionStatistics {
        &self.statistics
    }
}

/// Validation issue
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationIssue {
    /// Term with the issue
    pub term: String,
    /// Issue type
    pub issue_type: ValidationIssueType,
    /// Issue message
    pub message: String,
}

/// Validation issue type
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum ValidationIssueType {
    /// Undefined related term
    UndefinedRelatedTerm,
    /// Circular relationship
    CircularRelationship,
    /// Missing definition
    MissingDefinition,
    /// Duplicate term
    DuplicateTerm,
}

impl Default for GlossaryExtractor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_glossary_extractor_creation() {
        let extractor = GlossaryExtractor::new();
        assert_eq!(extractor.terms.len(), 0);
        assert_eq!(extractor.statistics.terms_extracted, 0);
    }

    #[test]
    fn test_add_term() {
        let mut extractor = GlossaryExtractor::new();
        let term = GlossaryTerm::new("Order".to_string(), "A purchase request".to_string());

        extractor.add_term(term).unwrap();
        assert_eq!(extractor.terms.len(), 1);
        assert_eq!(extractor.statistics.terms_extracted, 1);
    }

    #[test]
    fn test_add_synonym() {
        let mut extractor = GlossaryExtractor::new();
        let term = GlossaryTerm::new("Order".to_string(), "A purchase request".to_string());
        extractor.add_term(term).unwrap();

        extractor
            .add_synonym("Order", "Purchase".to_string())
            .unwrap();
        assert_eq!(extractor.statistics.synonyms_found, 1);

        let updated_term = extractor.get_term("Order").unwrap();
        assert_eq!(updated_term.synonyms.len(), 1);
    }

    #[test]
    fn test_add_related_term() {
        let mut extractor = GlossaryExtractor::new();
        let term1 = GlossaryTerm::new("Order".to_string(), "A purchase request".to_string());
        let term2 = GlossaryTerm::new("Customer".to_string(), "A person who buys".to_string());

        extractor.add_term(term1).unwrap();
        extractor.add_term(term2).unwrap();

        extractor
            .add_related_term("Order", "Customer".to_string())
            .unwrap();
        assert_eq!(extractor.statistics.relationships_identified, 1);
    }

    #[test]
    fn test_to_markdown() {
        let mut extractor = GlossaryExtractor::new();
        let mut term = GlossaryTerm::new("Order".to_string(), "A purchase request".to_string());
        term.add_synonym("Purchase".to_string());
        term.add_example("Customer places an order".to_string());

        extractor.add_term(term).unwrap();

        let markdown = extractor.to_markdown();
        assert!(markdown.contains("# Domain Glossary"));
        assert!(markdown.contains("## Order"));
        assert!(markdown.contains("**Definition**: A purchase request"));
        assert!(markdown.contains("**Synonyms**: Purchase"));
        assert!(markdown.contains("**Examples**:"));
    }

    #[test]
    fn test_validate_undefined_related_term() {
        let mut extractor = GlossaryExtractor::new();
        let mut term = GlossaryTerm::new("Order".to_string(), "A purchase request".to_string());
        term.add_related_term("UndefinedTerm".to_string());

        extractor.add_term(term).unwrap();

        let issues = extractor.validate();
        assert_eq!(issues.len(), 1);
        assert_eq!(
            issues[0].issue_type,
            ValidationIssueType::UndefinedRelatedTerm
        );
    }

    #[test]
    fn test_extract_from_text() {
        let mut extractor = GlossaryExtractor::new();
        let text = "The Order is created by a Customer. The Order contains OrderItems.";

        let extracted = extractor.extract_from_text(text).unwrap();
        assert!(!extracted.is_empty());
    }
}
