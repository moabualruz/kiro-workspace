#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pattern_comparator_naming() {
        let pattern1 = NamingPattern {
            identifier_name: "UserService".to_string(),
            identifier_type: IdentifierType::Class,
            naming_convention: NamingConvention::PascalCase,
            context: "class".to_string(),
        };

        let pattern2 = NamingPattern {
            identifier_name: "UserService".to_string(),
            identifier_type: IdentifierType::Class,
            naming_convention: NamingConvention::PascalCase,
            context: "different context".to_string(),
        };

        assert!(PatternComparator::compare_naming_patterns(&pattern1, &pattern2));
    }

    #[test]
    fn test_mock_storage_creation() {
        let storage = MockPatternStorage::new();
        assert_eq!(storage.get_stored_patterns().len(), 0);
    }
}

