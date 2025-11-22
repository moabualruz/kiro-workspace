#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_pattern(id: &str, pattern_type: PatternType) -> ExtractedPattern {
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
            confidence: 0.2,
            metadata: serde_json::json!({}),
            extracted_at: Utc::now(),
            language: "rust".to_string(),
        }
    }

    #[test]
    fn test_store_new_pattern() {
        let mut manager = PatternPersistenceManager::new();
        let pattern = create_test_pattern("", PatternType::Naming);

        let id = manager.store_pattern(pattern).unwrap();
        assert!(!id.is_empty());
        assert_eq!(manager.pattern_count(), 1);
    }

    #[test]
    fn test_store_duplicate_pattern_updates_frequency() {
        let mut manager = PatternPersistenceManager::new();
        let pattern1 = create_test_pattern("test-id", PatternType::Naming);

        let id1 = manager.store_pattern(pattern1).unwrap();
        assert_eq!(manager.pattern_count(), 1);

        let mut pattern2 = create_test_pattern("test-id", PatternType::Naming);
        pattern2.frequency = 2;

        let id2 = manager.store_pattern(pattern2).unwrap();
        assert_eq!(id1, id2);
        assert_eq!(manager.pattern_count(), 1);

        let stored = manager.get_pattern(&id1).unwrap();
        assert_eq!(stored.frequency, 3); // 1 + 2
    }

    #[test]
    fn test_confidence_calculation() {
        let mut manager = PatternPersistenceManager::new();
        let mut pattern = create_test_pattern("", PatternType::Naming);

        // Test confidence at different frequencies
        pattern.frequency = 1;
        let id = manager.store_pattern(pattern.clone()).unwrap();
        let stored = manager.get_pattern(&id).unwrap();
        assert_eq!(stored.confidence, 0.2); // 1/5

        manager.update_frequency(&id, 5).unwrap();
        let stored = manager.get_pattern(&id).unwrap();
        assert_eq!(stored.confidence, 1.0); // 5/5 = 1.0

        manager.update_frequency(&id, 10).unwrap();
        let stored = manager.get_pattern(&id).unwrap();
        assert_eq!(stored.confidence, 1.0); // capped at 1.0
    }

    #[test]
    fn test_get_pattern_history() {
        let mut manager = PatternPersistenceManager::new();
        let pattern = create_test_pattern("", PatternType::Naming);

        let id = manager.store_pattern(pattern).unwrap();
        assert_eq!(manager.history_count(&id), 1);

        manager.update_frequency(&id, 2).unwrap();
        assert_eq!(manager.history_count(&id), 2);

        let history = manager.get_pattern_history(&id);
        assert_eq!(history.len(), 2);
    }

    #[test]
    fn test_get_patterns_by_type() {
        let mut manager = PatternPersistenceManager::new();

        let pattern1 = create_test_pattern("", PatternType::Naming);
        let pattern2 = create_test_pattern("", PatternType::Architectural);
        let pattern3 = create_test_pattern("", PatternType::Naming);

        manager.store_pattern(pattern1).unwrap();
        manager.store_pattern(pattern2).unwrap();
        manager.store_pattern(pattern3).unwrap();

        let naming_patterns = manager.get_patterns_by_type(PatternType::Naming);
        assert_eq!(naming_patterns.len(), 2);

        let arch_patterns = manager.get_patterns_by_type(PatternType::Architectural);
        assert_eq!(arch_patterns.len(), 1);
    }

    #[test]
    fn test_get_patterns_by_confidence() {
        let mut manager = PatternPersistenceManager::new();

        let mut pattern1 = create_test_pattern("", PatternType::Naming);
        pattern1.confidence = 0.9;

        let mut pattern2 = create_test_pattern("", PatternType::Naming);
        pattern2.confidence = 0.5;

        manager.store_pattern(pattern1).unwrap();
        manager.store_pattern(pattern2).unwrap();

        let high_confidence = manager.get_patterns_by_confidence(0.8);
        assert_eq!(high_confidence.len(), 1);

        let all_patterns = manager.get_patterns_by_confidence(0.0);
        assert_eq!(all_patterns.len(), 2);
    }

    #[test]
    fn test_update_confidence() {
        let mut manager = PatternPersistenceManager::new();
        let pattern = create_test_pattern("", PatternType::Naming);

        let id = manager.store_pattern(pattern).unwrap();
        manager.update_confidence(&id, 0.95).unwrap();

        let stored = manager.get_pattern(&id).unwrap();
        assert_eq!(stored.confidence, 0.95);
    }

    #[test]
    fn test_update_confidence_invalid() {
        let mut manager = PatternPersistenceManager::new();
        let pattern = create_test_pattern("", PatternType::Naming);

        let id = manager.store_pattern(pattern).unwrap();
        let result = manager.update_confidence(&id, 1.5);
        assert!(result.is_err());
    }

    #[test]
    fn test_get_all_patterns() {
        let mut manager = PatternPersistenceManager::new();

        let pattern1 = create_test_pattern("", PatternType::Naming);
        let pattern2 = create_test_pattern("", PatternType::Architectural);

        manager.store_pattern(pattern1).unwrap();
        manager.store_pattern(pattern2).unwrap();

        let all = manager.get_all_patterns();
        assert_eq!(all.len(), 2);
    }
}

