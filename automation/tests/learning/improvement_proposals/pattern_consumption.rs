#[cfg(test)]
mod tests {
    use super::*;
    use crate::learning::pattern_analyzer::PatternType;

    #[test]
    fn test_consume_and_validate_valid_patterns() {
        let consumer = DefaultPatternConsumer::new();

        let patterns = vec![Pattern::new(
            PatternType::Naming,
            "camelCase",
            "Use camelCase for variable names",
            0.85,
            vec!["project1".to_string(), "project2".to_string()],
            "let myVariable = 42;",
        )];

        let stats = consumer.consume_and_validate(patterns).unwrap();
        assert_eq!(stats.total_consumed, 1);
        assert_eq!(stats.buffered_count, 1);
        assert_eq!(stats.rejected_count, 0);
    }

    #[test]
    fn test_consume_and_validate_invalid_patterns() {
        let consumer = DefaultPatternConsumer::new();

        // Create a pattern with invalid confidence
        let mut pattern = Pattern::new(
            PatternType::Naming,
            "camelCase",
            "Use camelCase for variable names",
            0.85,
            vec!["project1".to_string()],
            "let myVariable = 42;",
        );
        pattern.confidence = 1.5; // Invalid: > 1.0

        let stats = consumer.consume_and_validate(vec![pattern]).unwrap();
        assert_eq!(stats.total_consumed, 1);
        assert_eq!(stats.buffered_count, 0);
        assert_eq!(stats.rejected_count, 1);
    }

    #[test]
    fn test_get_next_batch() {
        let consumer = DefaultPatternConsumer::new();

        let patterns = vec![
            Pattern::new(
                PatternType::Naming,
                "camelCase",
                "Use camelCase for variable names",
                0.85,
                vec!["project1".to_string()],
                "let myVariable = 42;",
            ),
            Pattern::new(
                PatternType::Naming,
                "snake_case",
                "Use snake_case for constants",
                0.80,
                vec!["project1".to_string()],
                "const MY_CONSTANT = 42;",
            ),
            Pattern::new(
                PatternType::Naming,
                "PascalCase",
                "Use PascalCase for classes",
                0.82,
                vec!["project1".to_string()],
                "class MyClass {}",
            ),
        ];

        consumer.consume_and_validate(patterns).unwrap();

        let batch = consumer.get_next_batch(2).unwrap();
        assert_eq!(batch.len(), 2);

        let stats = consumer.get_statistics().unwrap();
        assert_eq!(stats.processed_count, 2);
        assert_eq!(stats.buffered_count, 1);
    }

    #[test]
    fn test_get_all_buffered() {
        let consumer = DefaultPatternConsumer::new();

        let patterns = vec![
            Pattern::new(
                PatternType::Naming,
                "camelCase",
                "Use camelCase for variable names",
                0.85,
                vec!["project1".to_string()],
                "let myVariable = 42;",
            ),
            Pattern::new(
                PatternType::Naming,
                "snake_case",
                "Use snake_case for constants",
                0.80,
                vec!["project1".to_string()],
                "const MY_CONSTANT = 42;",
            ),
        ];

        consumer.consume_and_validate(patterns).unwrap();

        let buffered = consumer.get_all_buffered().unwrap();
        assert_eq!(buffered.len(), 2);
    }

    #[test]
    fn test_clear_buffer() {
        let consumer = DefaultPatternConsumer::new();

        let patterns = vec![Pattern::new(
            PatternType::Naming,
            "camelCase",
            "Use camelCase for variable names",
            0.85,
            vec!["project1".to_string()],
            "let myVariable = 42;",
        )];

        consumer.consume_and_validate(patterns).unwrap();
        consumer.clear_buffer().unwrap();

        let stats = consumer.get_statistics().unwrap();
        assert_eq!(stats.buffered_count, 0);
    }

    #[test]
    fn test_validate_pattern_with_empty_name() {
        let mut pattern = Pattern::new(
            PatternType::Naming,
            "test",
            "Test pattern",
            0.85,
            vec!["project1".to_string()],
            "example",
        );
        pattern.name = String::new();

        assert!(!DefaultPatternConsumer::validate_pattern(&pattern));
    }

    #[test]
    fn test_validate_pattern_with_no_projects() {
        let mut pattern = Pattern::new(
            PatternType::Naming,
            "test",
            "Test pattern",
            0.85,
            vec!["project1".to_string()],
            "example",
        );
        pattern.projects.clear();

        assert!(!DefaultPatternConsumer::validate_pattern(&pattern));
    }
}

