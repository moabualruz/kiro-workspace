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

