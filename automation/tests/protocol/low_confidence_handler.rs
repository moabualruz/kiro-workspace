#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_confidence_threshold_config_default() {
        let config = ConfidenceThresholdConfig::default();
        assert_eq!(config.minimum_confidence, 0.6);
        assert_eq!(config.max_clarification_rounds, 3);
        assert_eq!(config.clarification_timeout_ms, 30000);
    }

    #[test]
    fn test_ambiguity_creation() {
        let ambiguity = Ambiguity::new(
            "requirement".to_string(),
            "Unclear what the requirement means".to_string(),
        );

        assert_eq!(ambiguity.topic, "requirement");
        assert_eq!(ambiguity.description, "Unclear what the requirement means");
        assert!(ambiguity.options.is_empty());
    }

    #[test]
    fn test_ambiguity_add_option() {
        let ambiguity = Ambiguity::new(
            "requirement".to_string(),
            "Unclear what the requirement means".to_string(),
        )
        .add_option("Option 1".to_string())
        .add_option("Option 2".to_string());

        assert_eq!(ambiguity.options.len(), 2);
        assert_eq!(ambiguity.options[0], "Option 1");
        assert_eq!(ambiguity.options[1], "Option 2");
    }

    #[test]
    fn test_clarification_request_creation() {
        let request = ClarificationRequest::new("req-1".to_string(), 0.5);

        assert_eq!(request.request_id, "req-1");
        assert_eq!(request.original_confidence, 0.5);
        assert_eq!(request.round, 1);
        assert!(request.ambiguities.is_empty());
    }

    #[test]
    fn test_clarification_request_add_ambiguity() {
        let ambiguity = Ambiguity::new(
            "requirement".to_string(),
            "Unclear".to_string(),
        );
        let request = ClarificationRequest::new("req-1".to_string(), 0.5)
            .add_ambiguity(ambiguity);

        assert_eq!(request.ambiguities.len(), 1);
        assert_eq!(request.ambiguities[0].topic, "requirement");
    }

    #[test]
    fn test_clarification_request_with_round() {
        let request = ClarificationRequest::new("req-1".to_string(), 0.5)
            .with_round(2);

        assert_eq!(request.round, 2);
    }

    #[test]
    fn test_clarification_creation() {
        let clarification = Clarification::new(
            "requirement".to_string(),
            "The requirement means X".to_string(),
            "Based on context Y".to_string(),
        );

        assert_eq!(clarification.topic, "requirement");
        assert_eq!(clarification.resolution, "The requirement means X");
        assert_eq!(clarification.rationale, "Based on context Y");
    }

    #[test]
    fn test_clarification_response_creation() {
        let response = ClarificationResponse::new("req-1".to_string(), 0.85);

        assert_eq!(response.request_id, "req-1");
        assert_eq!(response.updated_confidence, 0.85);
        assert!(response.clarifications.is_empty());
    }

    #[test]
    fn test_clarification_response_add_clarification() {
        let clarification = Clarification::new(
            "requirement".to_string(),
            "Resolution".to_string(),
            "Rationale".to_string(),
        );
        let response = ClarificationResponse::new("req-1".to_string(), 0.85)
            .add_clarification(clarification);

        assert_eq!(response.clarifications.len(), 1);
        assert_eq!(response.clarifications[0].topic, "requirement");
    }

    #[test]
    fn test_low_confidence_handler_creation() {
        let config = ConfidenceThresholdConfig::default();
        let handler = LowConfidenceHandler::new(config);
        assert!(handler.logger.is_none());
    }

    #[test]
    fn test_low_confidence_handler_is_low_confidence() {
        let config = ConfidenceThresholdConfig::default();
        let handler = LowConfidenceHandler::new(config);

        assert!(handler.is_low_confidence(0.5)); // Below 0.6
        assert!(!handler.is_low_confidence(0.6)); // At threshold
        assert!(!handler.is_low_confidence(0.8)); // Above threshold
    }

    #[test]
    fn test_low_confidence_handler_should_request_clarification() {
        let config = ConfidenceThresholdConfig::default();
        let handler = LowConfidenceHandler::new(config);

        assert!(handler.should_request_clarification(0.5, 1)); // Low confidence, round 1
        assert!(!handler.should_request_clarification(0.8, 1)); // High confidence
        assert!(!handler.should_request_clarification(0.5, 4)); // Max rounds exceeded
    }

    #[test]
    fn test_low_confidence_handler_get_minimum_confidence() {
        let config = ConfidenceThresholdConfig::default();
        let handler = LowConfidenceHandler::new(config);

        assert_eq!(handler.get_minimum_confidence(), 0.6);
    }

    #[test]
    fn test_low_confidence_handler_get_max_clarification_rounds() {
        let config = ConfidenceThresholdConfig::default();
        let handler = LowConfidenceHandler::new(config);

        assert_eq!(handler.get_max_clarification_rounds(), 3);
    }

    #[test]
    fn test_low_confidence_handler_create_clarification_request() {
        let config = ConfidenceThresholdConfig::default();
        let handler = LowConfidenceHandler::new(config);

        let ambiguity = Ambiguity::new(
            "requirement".to_string(),
            "Unclear".to_string(),
        );

        let request = handler.create_clarification_request(
            "req-1".to_string(),
            0.5,
            vec![ambiguity],
        );

        assert_eq!(request.request_id, "req-1");
        assert_eq!(request.original_confidence, 0.5);
        assert_eq!(request.ambiguities.len(), 1);
    }

    #[test]
    fn test_low_confidence_handler_default() {
        let handler = LowConfidenceHandler::default();
        assert_eq!(handler.get_minimum_confidence(), 0.6);
        assert_eq!(handler.get_max_clarification_rounds(), 3);
    }

    #[test]
    fn test_confidence_threshold_config_custom() {
        let config = ConfidenceThresholdConfig {
            minimum_confidence: 0.8,
            max_clarification_rounds: 5,
            clarification_timeout_ms: 60000,
        };

        assert_eq!(config.minimum_confidence, 0.8);
        assert_eq!(config.max_clarification_rounds, 5);
        assert_eq!(config.clarification_timeout_ms, 60000);
    }

    #[test]
    fn test_clarification_request_multiple_ambiguities() {
        let ambiguity1 = Ambiguity::new("topic1".to_string(), "desc1".to_string());
        let ambiguity2 = Ambiguity::new("topic2".to_string(), "desc2".to_string());

        let request = ClarificationRequest::new("req-1".to_string(), 0.5)
            .add_ambiguity(ambiguity1)
            .add_ambiguity(ambiguity2);

        assert_eq!(request.ambiguities.len(), 2);
        assert_eq!(request.ambiguities[0].topic, "topic1");
        assert_eq!(request.ambiguities[1].topic, "topic2");
    }

    #[test]
    fn test_clarification_response_multiple_clarifications() {
        let clarification1 = Clarification::new(
            "topic1".to_string(),
            "resolution1".to_string(),
            "rationale1".to_string(),
        );
        let clarification2 = Clarification::new(
            "topic2".to_string(),
            "resolution2".to_string(),
            "rationale2".to_string(),
        );

        let response = ClarificationResponse::new("req-1".to_string(), 0.85)
            .add_clarification(clarification1)
            .add_clarification(clarification2);

        assert_eq!(response.clarifications.len(), 2);
        assert_eq!(response.clarifications[0].topic, "topic1");
        assert_eq!(response.clarifications[1].topic, "topic2");
    }
}

