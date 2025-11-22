#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_naming_convention_detection() {
        assert_eq!(
            NamingPatternExtractor::detect_convention("camelCase"),
            Some(NamingConvention::CamelCase)
        );
        assert_eq!(
            NamingPatternExtractor::detect_convention("snake_case"),
            Some(NamingConvention::SnakeCase)
        );
        assert_eq!(
            NamingPatternExtractor::detect_convention("PascalCase"),
            Some(NamingConvention::PascalCase)
        );
        assert_eq!(
            NamingPatternExtractor::detect_convention("SCREAMING_SNAKE_CASE"),
            Some(NamingConvention::ScreamingSnakeCase)
        );
        assert_eq!(
            NamingPatternExtractor::detect_convention("kebab-case"),
            Some(NamingConvention::KebabCase)
        );
    }

    #[test]
    fn test_pattern_creation() {
        let pattern = Pattern::new(
            PatternType::Naming,
            "test_pattern",
            "A test pattern",
            0.8,
            vec!["project1".to_string(), "project2".to_string(), "project3".to_string()],
            "example",
        );

        assert_eq!(pattern.pattern_type, PatternType::Naming);
        assert_eq!(pattern.name, "test_pattern");
        assert_eq!(pattern.frequency, 0.8);
        assert!(pattern.is_high_confidence());
        assert!(pattern.is_common());
    }

    #[test]
    fn test_pattern_confidence_calculation() {
        let pattern = Pattern::new(
            PatternType::Naming,
            "test",
            "test",
            0.9,
            vec!["p1".to_string(), "p2".to_string(), "p3".to_string()],
            "example",
        );

        assert!(pattern.confidence >= 0.8);
    }

    #[test]
    fn test_pattern_frequency_clamping() {
        let pattern = Pattern::new(
            PatternType::Naming,
            "test",
            "test",
            1.5, // Should be clamped to 1.0
            vec!["p1".to_string()],
            "example",
        );

        assert_eq!(pattern.frequency, 1.0);
    }
}

