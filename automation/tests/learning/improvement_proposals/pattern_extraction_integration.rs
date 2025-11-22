#[cfg(test)]
mod tests {
    use super::*;
    use crate::learning::pattern_analyzer::PatternType;

    #[test]
    fn test_consume_patterns() {
        let integration = DefaultPatternExtractionIntegration::new();

        let patterns = vec![Pattern::new(
            PatternType::Naming,
            "camelCase",
            "Use camelCase for variable names",
            0.85,
            vec!["project1".to_string(), "project2".to_string(), "project3".to_string()],
            "let myVariable = 42;",
        )];

        let count = integration.consume_patterns(patterns).unwrap();
        assert_eq!(count, 1);
    }

    #[test]
    fn test_trigger_proposal_generation() {
        let integration = DefaultPatternExtractionIntegration::new();

        let patterns = vec![Pattern::new(
            PatternType::Naming,
            "camelCase",
            "Use camelCase for variable names",
            0.85,
            vec!["project1".to_string(), "project2".to_string(), "project3".to_string()],
            "let myVariable = 42;",
        )];

        let proposals = integration.trigger_proposal_generation(patterns).unwrap();
        assert_eq!(proposals.len(), 1);
        assert!(proposals[0].is_complete());
    }

    #[test]
    fn test_get_buffered_patterns() {
        let integration = DefaultPatternExtractionIntegration::new();

        let patterns = vec![Pattern::new(
            PatternType::Naming,
            "camelCase",
            "Use camelCase for variable names",
            0.85,
            vec!["project1".to_string(), "project2".to_string(), "project3".to_string()],
            "let myVariable = 42;",
        )];

        integration.consume_patterns(patterns.clone()).unwrap();

        let buffered = integration.get_buffered_patterns().unwrap();
        assert_eq!(buffered.len(), 1);
    }

    #[test]
    fn test_clear_pattern_buffer() {
        let integration = DefaultPatternExtractionIntegration::new();

        let patterns = vec![Pattern::new(
            PatternType::Naming,
            "camelCase",
            "Use camelCase for variable names",
            0.85,
            vec!["project1".to_string(), "project2".to_string(), "project3".to_string()],
            "let myVariable = 42;",
        )];

        integration.consume_patterns(patterns).unwrap();
        integration.clear_pattern_buffer().unwrap();

        let buffered = integration.get_buffered_patterns().unwrap();
        assert_eq!(buffered.len(), 0);
    }

    #[test]
    fn test_filter_low_confidence_patterns() {
        let integration = DefaultPatternExtractionIntegration::new();

        let patterns = vec![Pattern::new(
            PatternType::Naming,
            "camelCase",
            "Use camelCase for variable names",
            0.5, // Low confidence
            vec!["project1".to_string()], // Only 1 project
            "let myVariable = 42;",
        )];

        let proposals = integration.trigger_proposal_generation(patterns).unwrap();
        assert_eq!(proposals.len(), 0); // Should not generate proposal for low confidence
    }
}

