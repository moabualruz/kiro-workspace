//! Phase-specific message handlers for AI-Automation Protocol

use crate::infrastructure::protocol::confidence::ConfidenceScore;
use crate::infrastructure::protocol::error::{ProtocolError, ProtocolResult};
use crate::infrastructure::protocol::types::{
    Analysis, AnalysisRequest, AnalysisResponse, Clarification, ClarificationRequest,
    ClarificationResponse, Message, RefinedArtifact, RefinementRequest, RefinementResponse,
    Validation, ValidationRequest, ValidationResponse,
};

/// Trait for calculating confidence scores for responses
pub trait ConfidenceCalculator: Send + Sync {
    /// Calculates confidence for a response
    fn calculate_confidence(&self, message: &Message) -> ProtocolResult<ConfidenceScore>;
}

/// Trait for handling phase-specific messages
pub trait PhaseHandler: Send + Sync {
    /// Handles a message for this phase
    fn handle(&self, message: &Message) -> ProtocolResult<Message>;

    /// Returns the phase this handler supports
    fn phase(&self) -> &str;

    /// Checks if this handler can process the given message type
    fn supports_message_type(&self, message_type: &str) -> bool;
}

/// Handler for analysis phase
pub struct AnalysisHandler;

impl AnalysisHandler {
    /// Creates a new analysis handler
    pub fn new() -> Self {
        Self
    }
}

impl Default for AnalysisHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl AnalysisHandler {
    /// Calculates confidence for analysis response
    fn calculate_analysis_confidence(&self, request: &AnalysisRequest) -> ConfidenceScore {
        let mut confidence =
            ConfidenceScore::new(0.0, "Analysis confidence assessment".to_string());

        // Factor 1: Requirements clarity (0.0-1.0)
        let clarity_factor = if request.requirements.description.len() > 100 {
            0.9
        } else {
            0.7
        };
        confidence = confidence.add_factor("requirements_clarity".to_string(), 0.3, clarity_factor);

        // Factor 2: Constraints completeness (0.0-1.0)
        let constraints_factor = if !request.requirements.constraints.is_empty() {
            0.85
        } else {
            0.6
        };
        confidence = confidence.add_factor(
            "constraints_completeness".to_string(),
            0.3,
            constraints_factor,
        );

        // Factor 3: Context availability (0.0-1.0)
        let context_factor = if request.requirements.context.len() > 50 {
            0.9
        } else {
            0.7
        };
        confidence = confidence.add_factor("context_availability".to_string(), 0.4, context_factor);

        confidence.calculate_from_factors();
        confidence
    }
}

impl PhaseHandler for AnalysisHandler {
    fn handle(&self, message: &Message) -> ProtocolResult<Message> {
        if message.phase() != "analysis" {
            return Err(ProtocolError::RoutingError(format!(
                "AnalysisHandler cannot handle phase: {}",
                message.phase()
            )));
        }

        match message.message_type() {
            "AnalysisRequest" => {
                // Parse the request
                let request: AnalysisRequest = serde_json::from_value(message.content.clone())
                    .map_err(|e| ProtocolError::InvalidMessageFormat(e.to_string()))?;

                // Calculate confidence
                let confidence_score = self.calculate_analysis_confidence(&request);

                // Create a response
                let analysis = Analysis {
                    summary: "Analysis completed successfully".to_string(),
                    insights: vec!["Key insight 1".to_string(), "Key insight 2".to_string()],
                    recommendations: vec![
                        "Recommendation 1".to_string(),
                        "Recommendation 2".to_string(),
                    ],
                    risks: vec!["Risk 1".to_string()],
                };

                let response = AnalysisResponse {
                    analysis,
                    confidence: confidence_score.score(),
                };

                let response_message = Message::new(
                    "AnalysisResponse".to_string(),
                    "analysis".to_string(),
                    message.request_id().to_string(),
                    serde_json::to_value(&response)
                        .map_err(|e| ProtocolError::SerializationError(e.to_string()))?,
                    message.metadata.clone(),
                );

                Ok(response_message)
            },
            _ => Err(ProtocolError::UnknownMessageType(format!(
                "AnalysisHandler does not support: {}",
                message.message_type()
            ))),
        }
    }

    fn phase(&self) -> &str {
        "analysis"
    }

    fn supports_message_type(&self, message_type: &str) -> bool {
        message_type == "AnalysisRequest"
    }
}

/// Handler for clarification phase
pub struct ClarificationHandler;

impl ClarificationHandler {
    /// Creates a new clarification handler
    pub fn new() -> Self {
        Self
    }
}

impl Default for ClarificationHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl ClarificationHandler {
    /// Calculates confidence for clarification response
    fn calculate_clarification_confidence(
        &self,
        request: &ClarificationRequest,
    ) -> ConfidenceScore {
        let mut confidence =
            ConfidenceScore::new(0.0, "Clarification confidence assessment".to_string());

        // Factor 1: Ambiguity count (fewer ambiguities = higher confidence)
        let ambiguity_factor = if request.ambiguities.len() <= 3 {
            0.95
        } else {
            0.75
        };
        confidence = confidence.add_factor("ambiguity_count".to_string(), 0.3, ambiguity_factor);

        // Factor 2: Options availability (more options = higher confidence)
        let avg_options = request
            .ambiguities
            .iter()
            .map(|a| a.options.len() as f64)
            .sum::<f64>()
            / request.ambiguities.len().max(1) as f64;
        let options_factor = (avg_options / 5.0).min(1.0);
        confidence = confidence.add_factor("options_availability".to_string(), 0.4, options_factor);

        // Factor 3: Topic description quality
        let avg_desc_len = request
            .ambiguities
            .iter()
            .map(|a| a.description.len() as f64)
            .sum::<f64>()
            / request.ambiguities.len().max(1) as f64;
        let description_factor = if avg_desc_len > 50.0 { 0.9 } else { 0.7 };
        confidence =
            confidence.add_factor("description_quality".to_string(), 0.3, description_factor);

        confidence.calculate_from_factors();
        confidence
    }
}

impl PhaseHandler for ClarificationHandler {
    fn handle(&self, message: &Message) -> ProtocolResult<Message> {
        if message.phase() != "clarification" {
            return Err(ProtocolError::RoutingError(format!(
                "ClarificationHandler cannot handle phase: {}",
                message.phase()
            )));
        }

        match message.message_type() {
            "ClarificationRequest" => {
                // Parse the request
                let request: ClarificationRequest = serde_json::from_value(message.content.clone())
                    .map_err(|e| ProtocolError::InvalidMessageFormat(e.to_string()))?;

                // Calculate confidence
                let confidence_score = self.calculate_clarification_confidence(&request);

                // Create a response
                let clarifications = vec![Clarification {
                    topic: "Topic 1".to_string(),
                    resolution: "Resolution for topic 1".to_string(),
                    rationale: "Rationale for resolution".to_string(),
                }];

                let response = ClarificationResponse {
                    clarifications,
                    confidence: confidence_score.score(),
                };

                let response_message = Message::new(
                    "ClarificationResponse".to_string(),
                    "clarification".to_string(),
                    message.request_id().to_string(),
                    serde_json::to_value(&response)
                        .map_err(|e| ProtocolError::SerializationError(e.to_string()))?,
                    message.metadata.clone(),
                );

                Ok(response_message)
            },
            _ => Err(ProtocolError::UnknownMessageType(format!(
                "ClarificationHandler does not support: {}",
                message.message_type()
            ))),
        }
    }

    fn phase(&self) -> &str {
        "clarification"
    }

    fn supports_message_type(&self, message_type: &str) -> bool {
        message_type == "ClarificationRequest"
    }
}

/// Handler for refinement phase
pub struct RefinementHandler;

impl RefinementHandler {
    /// Creates a new refinement handler
    pub fn new() -> Self {
        Self
    }
}

impl Default for RefinementHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl RefinementHandler {
    /// Calculates confidence for refinement response
    fn calculate_refinement_confidence(&self, request: &RefinementRequest) -> ConfidenceScore {
        let mut confidence =
            ConfidenceScore::new(0.0, "Refinement confidence assessment".to_string());

        // Factor 1: Artifact content quality
        let content_factor = if request.artifact.content.len() > 200 {
            0.9
        } else {
            0.7
        };
        confidence = confidence.add_factor("artifact_quality".to_string(), 0.35, content_factor);

        // Factor 2: Refinement goals clarity
        let goals_factor = if !request.refinement_goals.is_empty()
            && request.refinement_goals.iter().all(|g| g.len() > 10)
        {
            0.9
        } else {
            0.75
        };
        confidence = confidence.add_factor("goals_clarity".to_string(), 0.35, goals_factor);

        // Factor 3: Context availability
        let context_factor = if request.artifact.context.len() > 50 {
            0.85
        } else {
            0.65
        };
        confidence = confidence.add_factor("context_availability".to_string(), 0.3, context_factor);

        confidence.calculate_from_factors();
        confidence
    }
}

impl PhaseHandler for RefinementHandler {
    fn handle(&self, message: &Message) -> ProtocolResult<Message> {
        if message.phase() != "refinement" {
            return Err(ProtocolError::RoutingError(format!(
                "RefinementHandler cannot handle phase: {}",
                message.phase()
            )));
        }

        match message.message_type() {
            "RefinementRequest" => {
                // Parse the request
                let request: RefinementRequest = serde_json::from_value(message.content.clone())
                    .map_err(|e| ProtocolError::InvalidMessageFormat(e.to_string()))?;

                // Calculate confidence
                let confidence_score = self.calculate_refinement_confidence(&request);

                // Create a response
                let refined_artifact = RefinedArtifact {
                    artifact_type: request.artifact.artifact_type.clone(),
                    content: format!("Refined: {}", request.artifact.content),
                    language: request.artifact.language.clone(),
                    changes: vec![
                        "Applied refinement goal 1".to_string(),
                        "Applied refinement goal 2".to_string(),
                    ],
                };

                let response = RefinementResponse {
                    refined_artifact,
                    confidence: confidence_score.score(),
                };

                let response_message = Message::new(
                    "RefinementResponse".to_string(),
                    "refinement".to_string(),
                    message.request_id().to_string(),
                    serde_json::to_value(&response)
                        .map_err(|e| ProtocolError::SerializationError(e.to_string()))?,
                    message.metadata.clone(),
                );

                Ok(response_message)
            },
            _ => Err(ProtocolError::UnknownMessageType(format!(
                "RefinementHandler does not support: {}",
                message.message_type()
            ))),
        }
    }

    fn phase(&self) -> &str {
        "refinement"
    }

    fn supports_message_type(&self, message_type: &str) -> bool {
        message_type == "RefinementRequest"
    }
}

/// Handler for validation phase
pub struct ValidationHandler;

impl ValidationHandler {
    /// Creates a new validation handler
    pub fn new() -> Self {
        Self
    }
}

impl Default for ValidationHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl ValidationHandler {
    /// Calculates confidence for validation response
    fn calculate_validation_confidence(&self, request: &ValidationRequest) -> ConfidenceScore {
        let mut confidence =
            ConfidenceScore::new(0.0, "Validation confidence assessment".to_string());

        // Factor 1: Artifact completeness
        let artifact_factor = if request.artifact.content.len() > 300 {
            0.95
        } else {
            0.75
        };
        confidence =
            confidence.add_factor("artifact_completeness".to_string(), 0.35, artifact_factor);

        // Factor 2: Requirements clarity
        let requirements_factor = if request.requirements.description.len() > 100
            && !request.requirements.acceptance_criteria.is_empty()
        {
            0.9
        } else {
            0.7
        };
        confidence = confidence.add_factor(
            "requirements_clarity".to_string(),
            0.35,
            requirements_factor,
        );

        // Factor 3: Acceptance criteria specificity
        let criteria_factor = if request
            .requirements
            .acceptance_criteria
            .iter()
            .all(|c| c.len() > 20)
        {
            0.9
        } else {
            0.75
        };
        confidence =
            confidence.add_factor("criteria_specificity".to_string(), 0.3, criteria_factor);

        confidence.calculate_from_factors();
        confidence
    }
}

impl PhaseHandler for ValidationHandler {
    fn handle(&self, message: &Message) -> ProtocolResult<Message> {
        if message.phase() != "validation" {
            return Err(ProtocolError::RoutingError(format!(
                "ValidationHandler cannot handle phase: {}",
                message.phase()
            )));
        }

        match message.message_type() {
            "ValidationRequest" => {
                // Parse the request
                let request: ValidationRequest = serde_json::from_value(message.content.clone())
                    .map_err(|e| ProtocolError::InvalidMessageFormat(e.to_string()))?;

                // Calculate confidence
                let confidence_score = self.calculate_validation_confidence(&request);

                // Create a response
                let validation = Validation {
                    is_valid: true,
                    issues: vec![],
                    suggestions: vec!["Consider adding more error handling".to_string()],
                };

                let response = ValidationResponse {
                    validation,
                    confidence: confidence_score.score(),
                };

                let response_message = Message::new(
                    "ValidationResponse".to_string(),
                    "validation".to_string(),
                    message.request_id().to_string(),
                    serde_json::to_value(&response)
                        .map_err(|e| ProtocolError::SerializationError(e.to_string()))?,
                    message.metadata.clone(),
                );

                Ok(response_message)
            },
            _ => Err(ProtocolError::UnknownMessageType(format!(
                "ValidationHandler does not support: {}",
                message.message_type()
            ))),
        }
    }

    fn phase(&self) -> &str {
        "validation"
    }

    fn supports_message_type(&self, message_type: &str) -> bool {
        message_type == "ValidationRequest"
    }
}
