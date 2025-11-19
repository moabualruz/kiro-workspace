//! Low Confidence Response Handling
//!
//! Provides confidence threshold checking, clarification request mechanisms,
//! and response refinement based on clarifications.

use crate::protocol::error::ProtocolResult;
use crate::protocol::logger::InteractionLogger;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Configuration for confidence threshold handling
#[derive(Debug, Clone)]
pub struct ConfidenceThresholdConfig {
    /// Minimum confidence score (0.0-1.0) before requesting clarification
    pub minimum_confidence: f32,

    /// Maximum number of clarification rounds
    pub max_clarification_rounds: u32,

    /// Timeout for clarification response in milliseconds
    pub clarification_timeout_ms: u64,
}

impl Default for ConfidenceThresholdConfig {
    fn default() -> Self {
        Self {
            minimum_confidence: 0.6,
            max_clarification_rounds: 3,
            clarification_timeout_ms: 30000,
        }
    }
}

/// Represents an ambiguity that needs clarification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ambiguity {
    /// Topic that is ambiguous
    pub topic: String,

    /// Description of the ambiguity
    pub description: String,

    /// Possible options or interpretations
    pub options: Vec<String>,
}

impl Ambiguity {
    /// Creates a new ambiguity
    pub fn new(topic: String, description: String) -> Self {
        Self {
            topic,
            description,
            options: Vec::new(),
        }
    }

    /// Adds an option
    pub fn add_option(mut self, option: String) -> Self {
        self.options.push(option);
        self
    }
}

/// Clarification request sent to AI component
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClarificationRequest {
    /// Unique request ID
    pub request_id: String,

    /// Ambiguities that need clarification
    pub ambiguities: Vec<Ambiguity>,

    /// Original confidence score
    pub original_confidence: f32,

    /// Timestamp of the request
    pub timestamp: DateTime<Utc>,

    /// Clarification round number
    pub round: u32,
}

impl ClarificationRequest {
    /// Creates a new clarification request
    pub fn new(request_id: String, original_confidence: f32) -> Self {
        Self {
            request_id,
            ambiguities: Vec::new(),
            original_confidence,
            timestamp: Utc::now(),
            round: 1,
        }
    }

    /// Adds an ambiguity
    pub fn add_ambiguity(mut self, ambiguity: Ambiguity) -> Self {
        self.ambiguities.push(ambiguity);
        self
    }

    /// Sets the clarification round
    pub fn with_round(mut self, round: u32) -> Self {
        self.round = round;
        self
    }
}

/// Clarification response from AI component
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClarificationResponse {
    /// Request ID this response is for
    pub request_id: String,

    /// Clarifications provided
    pub clarifications: Vec<Clarification>,

    /// Updated confidence score after clarification
    pub updated_confidence: f32,

    /// Timestamp of the response
    pub timestamp: DateTime<Utc>,
}

/// Individual clarification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Clarification {
    /// Topic that was clarified
    pub topic: String,

    /// Resolution provided
    pub resolution: String,

    /// Rationale for the resolution
    pub rationale: String,
}

impl Clarification {
    /// Creates a new clarification
    pub fn new(topic: String, resolution: String, rationale: String) -> Self {
        Self {
            topic,
            resolution,
            rationale,
        }
    }
}

impl ClarificationResponse {
    /// Creates a new clarification response
    pub fn new(request_id: String, updated_confidence: f32) -> Self {
        Self {
            request_id,
            clarifications: Vec::new(),
            updated_confidence,
            timestamp: Utc::now(),
        }
    }

    /// Adds a clarification
    pub fn add_clarification(mut self, clarification: Clarification) -> Self {
        self.clarifications.push(clarification);
        self
    }
}

/// Low Confidence Response Handler
///
/// Manages confidence threshold checking, clarification requests,
/// and response refinement based on clarifications.
pub struct LowConfidenceHandler {
    config: ConfidenceThresholdConfig,
    logger: Option<Arc<dyn InteractionLogger>>,
}

impl LowConfidenceHandler {
    /// Creates a new low confidence handler
    pub fn new(config: ConfidenceThresholdConfig) -> Self {
        Self {
            config,
            logger: None,
        }
    }

    /// Creates a handler with a logger
    pub fn with_logger(config: ConfidenceThresholdConfig, logger: Arc<dyn InteractionLogger>) -> Self {
        Self {
            config,
            logger: Some(logger),
        }
    }

    /// Checks if a confidence score is below the threshold
    pub fn is_low_confidence(&self, confidence: f32) -> bool {
        confidence < self.config.minimum_confidence
    }

    /// Handles a low confidence response
    pub fn handle_low_confidence(
        &self,
        request_id: &str,
        confidence: f32,
    ) -> ProtocolResult<()> {
        // Log the low confidence
        if let Some(ref logger) = self.logger {
            let warning_msg = format!(
                "Low confidence response: {} (threshold: {})",
                confidence, self.config.minimum_confidence
            );
            logger.log_error(request_id, &warning_msg)?;
        }

        Ok(())
    }

    /// Creates a clarification request for low confidence response
    pub fn create_clarification_request(
        &self,
        request_id: String,
        confidence: f32,
        ambiguities: Vec<Ambiguity>,
    ) -> ClarificationRequest {
        let mut request = ClarificationRequest::new(request_id, confidence);
        for ambiguity in ambiguities {
            request = request.add_ambiguity(ambiguity);
        }
        request
    }

    /// Processes a clarification response and refines the analysis
    pub fn process_clarification(
        &self,
        request_id: &str,
        response: &ClarificationResponse,
    ) -> ProtocolResult<()> {
        // Log the clarification response
        if let Some(ref logger) = self.logger {
            let info_msg = format!(
                "Clarification received: {} clarifications, updated confidence: {}",
                response.clarifications.len(),
                response.updated_confidence
            );
            logger.log_error(request_id, &info_msg)?;
        }

        Ok(())
    }

    /// Checks if we should request another clarification round
    pub fn should_request_clarification(
        &self,
        confidence: f32,
        round: u32,
    ) -> bool {
        confidence < self.config.minimum_confidence && round < self.config.max_clarification_rounds
    }

    /// Gets the minimum confidence threshold
    pub fn get_minimum_confidence(&self) -> f32 {
        self.config.minimum_confidence
    }

    /// Gets the maximum clarification rounds
    pub fn get_max_clarification_rounds(&self) -> u32 {
        self.config.max_clarification_rounds
    }
}

impl Default for LowConfidenceHandler {
    fn default() -> Self {
        Self::new(ConfidenceThresholdConfig::default())
    }
}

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
