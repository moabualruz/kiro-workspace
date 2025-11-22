#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_pattern(
        id: &str,
        pattern_type: PatternType,
        confidence: f64,
        language: &str,
    ) -> ExtractedPattern {
        ExtractedPattern {
            id: id.to_string(),
            pattern_type,
            description: "Test pattern".to_string(),
            source_file: "test.rs".to_string(),
            source_location: CodeLocation {
                line: 1,
                column: 1,
                end_line: 1,
                end_column: 10,
            },
            frequency: 1,
            confidence,
            metadata: serde_json::json!({}),
            extracted_at: Utc::now(),
            language: language.to_string(),
        }
    }

    #[test]
    fn test_pattern_query_by_type() {
        let patterns = vec![
            create_test_pattern("1", PatternType::Naming, 0.8, "rust"),
            create_test_pattern("2", PatternType::Architectural, 0.7, "rust"),
            create_test_pattern("3", PatternType::Naming, 0.9, "rust"),
        ];

        let query = PatternQuery::new().with_pattern_type(PatternType::Naming);
        let results = query.execute(&patterns);
        assert_eq!(results.len(), 2);
        assert!(results.iter().all(|p| p.pattern_type == PatternType::Naming));
    }

    #[test]
    fn test_pattern_query_by_confidence() {
        let patterns = vec![
            create_test_pattern("1", PatternType::Naming, 0.9, "rust"),
            create_test_pattern("2", PatternType::Naming, 0.5, "rust"),
            create_test_pattern("3", PatternType::Naming, 0.8, "rust"),
        ];

        let query = PatternQuery::new().with_min_confidence(0.8);
        let results = query.execute(&patterns);
        assert_eq!(results.len(), 2);
        assert!(results.iter().all(|p| p.confidence >= 0.8));
    }

    #[test]
    fn test_pattern_query_by_language() {
        let patterns = vec![
            create_test_pattern("1", PatternType::Naming, 0.8, "rust"),
            create_test_pattern("2", PatternType::Naming, 0.7, "python"),
            create_test_pattern("3", PatternType::Naming, 0.9, "rust"),
        ];

        let query = PatternQuery::new().with_language("rust".to_string());
        let results = query.execute(&patterns);
        assert_eq!(results.len(), 2);
        assert!(results.iter().all(|p| p.language == "rust"));
    }

    #[test]
    fn test_pattern_query_combined() {
        let patterns = vec![
            create_test_pattern("1", PatternType::Naming, 0.9, "rust"),
            create_test_pattern("2", PatternType::Architectural, 0.9, "rust"),
            create_test_pattern("3", PatternType::Naming, 0.5, "python"),
        ];

        let query = PatternQuery::new()
            .with_pattern_type(PatternType::Naming)
            .with_language("rust".to_string())
            .with_min_confidence(0.8);

        let results = query.execute(&patterns);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "1");
    }

    #[test]
    fn test_query_executor_by_type() {
        let patterns = vec![
            create_test_pattern("1", PatternType::Naming, 0.8, "rust"),
            create_test_pattern("2", PatternType::Architectural, 0.7, "rust"),
        ];

        let results = QueryExecutor::query_by_type(&patterns, PatternType::Naming);
        assert_eq!(results.len(), 1);
    }

    #[test]
    fn test_query_executor_by_confidence() {
        let patterns = vec![
            create_test_pattern("1", PatternType::Naming, 0.9, "rust"),
            create_test_pattern("2", PatternType::Naming, 0.5, "rust"),
        ];

        let results = QueryExecutor::query_by_confidence(&patterns, 0.8);
        assert_eq!(results.len(), 1);
    }

    #[test]
    fn test_query_executor_high_confidence() {
        let patterns = vec![
            create_test_pattern("1", PatternType::Naming, 0.9, "rust"),
            create_test_pattern("2", PatternType::Naming, 0.7, "rust"),
            create_test_pattern("3", PatternType::Naming, 0.85, "rust"),
        ];

        let results = QueryExecutor::get_high_confidence_patterns(&patterns);
        assert_eq!(results.len(), 2);
        assert!(results.iter().all(|p| p.confidence >= 0.8));
    }

    #[test]
    fn test_query_executor_by_language() {
        let patterns = vec![
            create_test_pattern("1", PatternType::Naming, 0.8, "rust"),
            create_test_pattern("2", PatternType::Naming, 0.7, "python"),
        ];

        let results = QueryExecutor::query_by_language(&patterns, "rust");
        assert_eq!(results.len(), 1);
    }
}

