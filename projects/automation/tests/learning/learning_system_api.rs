#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_default() {
        let config = LearningSystemConfig::default();
        assert!(config.enable_extraction);
        assert!(config.enable_proposals);
        assert!(!config.enable_auto_apply);
        assert_eq!(config.min_confidence, 0.8);
        assert_eq!(config.min_frequency, 3);
    }

    #[test]
    fn test_operation_result_creation() {
        let result = LearningOperationResult {
            success: true,
            patterns_processed: 10,
            proposals_generated: 5,
            proposals_approved: 3,
            improvements_applied: 2,
            timestamp: Utc::now(),
            error: None,
        };

        assert!(result.success);
        assert_eq!(result.patterns_processed, 10);
        assert_eq!(result.proposals_generated, 5);
    }

    #[test]
    fn test_builder_default() {
        let builder = LearningSystemAPIBuilder::new();
        assert_eq!(builder.config.min_confidence, 0.8);
        assert_eq!(builder.config.min_frequency, 3);
    }

    #[test]
    fn test_builder_with_config() {
        let config = LearningSystemConfig {
            enable_extraction: false,
            enable_proposals: false,
            enable_auto_apply: true,
            min_confidence: 0.9,
            min_frequency: 5,
            max_proposals_per_cycle: 20,
            enable_audit_logging: false,
        };

        let builder = LearningSystemAPIBuilder::new().with_config(config.clone());
        assert!(!builder.config.enable_extraction);
        assert_eq!(builder.config.min_confidence, 0.9);
    }
}

