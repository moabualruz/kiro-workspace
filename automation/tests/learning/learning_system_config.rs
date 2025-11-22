#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = LearningSystemConfiguration::default();
        assert!(config.extraction_enabled);
        assert!(config.proposals_enabled);
        assert!(!config.auto_apply_enabled);
        assert_eq!(config.min_confidence, 0.8);
        assert_eq!(config.min_frequency, 3);
    }

    #[test]
    fn test_parse_bool() {
        assert!(LearningSystemConfigLoader::parse_bool("true").unwrap());
        assert!(LearningSystemConfigLoader::parse_bool("1").unwrap());
        assert!(LearningSystemConfigLoader::parse_bool("yes").unwrap());
        assert!(!LearningSystemConfigLoader::parse_bool("false").unwrap());
        assert!(!LearningSystemConfigLoader::parse_bool("0").unwrap());
        assert!(!LearningSystemConfigLoader::parse_bool("no").unwrap());
    }

    #[test]
    fn test_parse_f64() {
        assert_eq!(LearningSystemConfigLoader::parse_f64("0.8").unwrap(), 0.8);
        assert_eq!(LearningSystemConfigLoader::parse_f64("1.0").unwrap(), 1.0);
    }

    #[test]
    fn test_parse_usize() {
        assert_eq!(LearningSystemConfigLoader::parse_usize("10").unwrap(), 10);
        assert_eq!(LearningSystemConfigLoader::parse_usize("100").unwrap(), 100);
    }

    #[test]
    fn test_validate_config() {
        let config = LearningSystemConfiguration::default();
        assert!(LearningSystemConfigLoader::validate(&config).is_ok());
    }

    #[test]
    fn test_validate_invalid_confidence() {
        let mut config = LearningSystemConfiguration::default();
        config.min_confidence = 1.5;
        assert!(LearningSystemConfigLoader::validate(&config).is_err());
    }

    #[test]
    fn test_builder() {
        let config = LearningSystemConfigBuilder::new()
            .with_min_confidence(0.9)
            .with_min_frequency(5)
            .build()
            .unwrap();

        assert_eq!(config.min_confidence, 0.9);
        assert_eq!(config.min_frequency, 5);
    }
}

