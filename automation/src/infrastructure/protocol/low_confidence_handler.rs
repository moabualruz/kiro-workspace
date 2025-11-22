//! Low Confidence Response Handling
//!
//! Provides confidence threshold checking, clarification request mechanisms,
//! and response refinement based on clarifications.

use crate::infrastructure::protocol::error::ProtocolResult;
use crate::infrastructure::protocol::logger::InteractionLogger;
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

