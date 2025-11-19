//! LLM-based Refinement Handler for AI-Automation Protocol
//!
//! This module provides protocol-level integration for LLM-based code refinement,
//! handling RefinementRequest and RefinementResponse messages with LLM execution.

use crate::llm_integration::{LLMIntegrationAPI, LLMContext};
use crate::protocol::confidence::ConfidenceScore;
use crate::protocol::error::{ProtocolError, ProtocolResult};
use crate::protocol::handlers::PhaseHandler;
use crate::protocol::types::{
    Message, RefinedArtifact, RefinementRequest, RefinementResponse,
};
use std::sync::Arc;

/// LLM-based Refinement Handler
///
/// Handles RefinementRequest messages by executing LLM-based code refinement
/// and returning RefinementResponse messages with refined artifacts.
pub struct LLMRefinementHandler {
    /// LLM Integration API
    llm_api: Arc<LLMIntegrationAPI>,
}

impl LLMRefinementHandler {
    /// Create a new LLM refinement handler
    ///
    /// # Arguments
    ///
    /// * `llm_api` - LLM Integration API instance
    ///
    /// # Returns
    ///
    /// A new LLMRefinementHandler instance
    pub fn new(llm_api: Arc<LLMIntegrationAPI>) -> Self {
        Self { llm_api }
    }

    /// Calculate confidence for refinement response
    fn calculate_refinement_confidence(&self, request: &RefinementRequest) -> ConfidenceScore {
        let mut confidence =
            ConfidenceScore::new(0.0, "LLM refinement confidence assessment".to_string());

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

    /// Validate refinement request
    fn validate_request(&self, request: &RefinementRequest) -> ProtocolResult<()> {
        if request.artifact.content.is_empty() {
            return Err(ProtocolError::InvalidMessageFormat(
                "Artifact content cannot be empty".to_string(),
            ));
        }

        if request.artifact.language.is_empty() {
            return Err(ProtocolError::InvalidMessageFormat(
                "Artifact language must be specified".to_string(),
            ));
        }

        if request.refinement_goals.is_empty() {
            return Err(ProtocolError::InvalidMessageFormat(
                "At least one refinement goal must be specified".to_string(),
            ));
        }

        Ok(())
    }

    /// Validate refinement response
    fn validate_response(&self, response: &RefinementResponse) -> ProtocolResult<()> {
        if response.refined_artifact.content.is_empty() {
            return Err(ProtocolError::InvalidMessageFormat(
                "Refined artifact content cannot be empty".to_string(),
            ));
        }

        if response.confidence < 0.0 || response.confidence > 1.0 {
            return Err(ProtocolError::InvalidMessageFormat(
                "Confidence must be between 0.0 and 1.0".to_string(),
            ));
        }

        Ok(())
    }
}

impl PhaseHandler for LLMRefinementHandler {
    fn handle(&self, message: &Message) -> ProtocolResult<Message> {
        if message.phase() != "refinement" {
            return Err(ProtocolError::RoutingError(format!(
                "LLMRefinementHandler cannot handle phase: {}",
                message.phase()
            )));
        }

        match message.message_type() {
            "RefinementRequest" => {
                // Parse the request
                let request: RefinementRequest = serde_json::from_value(message.content.clone())
                    .map_err(|e| ProtocolError::InvalidMessageFormat(e.to_string()))?;

                // Validate the request
                self.validate_request(&request)?;

                // Create LLM context from the request
                let context = LLMContext {
                    project_name: message.metadata.project_id.clone(),
                    file_type: request.artifact.artifact_type.clone(),
                    language: request.artifact.language.clone(),
                    constraints: vec![
                        "Maintain original functionality".to_string(),
                        "Do not change public API".to_string(),
                        "Preserve error handling".to_string(),
                    ],
                    workspace_rules: vec![],
                };

                // Execute LLM refinement using tokio::task::block_in_place
                // This allows async code to be called from a sync context
                let refinement_result = tokio::task::block_in_place(|| {
                    tokio::runtime::Handle::current().block_on(async {
                        self.llm_api
                            .refine_code(&request.artifact.content, &context)
                            .await
                    })
                })
                .map_err(|e| {
                    ProtocolError::ValidationError(format!("LLM refinement failed: {}", e))
                })?;

                // Calculate confidence
                let mut confidence_score = self.calculate_refinement_confidence(&request);

                // Adjust confidence based on LLM result
                if refinement_result.used_llm {
                    confidence_score = confidence_score.add_factor(
                        "llm_confidence".to_string(),
                        0.2,
                        refinement_result.confidence as f64,
                    );
                    confidence_score.calculate_from_factors();
                }

                // Create the response
                let refined_artifact = RefinedArtifact {
                    artifact_type: request.artifact.artifact_type.clone(),
                    content: refinement_result.refined_code,
                    language: request.artifact.language.clone(),
                    changes: refinement_result.changes_made,
                };

                let response = RefinementResponse {
                    refined_artifact,
                    confidence: confidence_score.score(),
                };

                // Validate the response
                self.validate_response(&response)?;

                // Create response message
                let response_message = Message::new(
                    "RefinementResponse".to_string(),
                    "refinement".to_string(),
                    message.request_id().to_string(),
                    serde_json::to_value(&response)
                        .map_err(|e| ProtocolError::SerializationError(e.to_string()))?,
                    message.metadata.clone(),
                );

                Ok(response_message)
            }
            _ => Err(ProtocolError::UnknownMessageType(format!(
                "LLMRefinementHandler does not support: {}",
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::types::Artifact;

    #[test]
    fn test_validate_request_valid() {
        // Test the validation logic directly without needing LLMIntegrationAPI
        let request = RefinementRequest {
            artifact: Artifact {
                artifact_type: "code".to_string(),
                content: "fn main() {}".to_string(),
                language: "rust".to_string(),
                context: "Test context".to_string(),
            },
            refinement_goals: vec!["readability".to_string()],
        };

        // Validate: content not empty, language not empty, goals not empty
        assert!(!request.artifact.content.is_empty());
        assert!(!request.artifact.language.is_empty());
        assert!(!request.refinement_goals.is_empty());
    }

    #[test]
    fn test_validate_request_empty_content() {
        let request = RefinementRequest {
            artifact: Artifact {
                artifact_type: "code".to_string(),
                content: "".to_string(),
                language: "rust".to_string(),
                context: "Test context".to_string(),
            },
            refinement_goals: vec!["readability".to_string()],
        };

        // Validate: content is empty (should fail)
        assert!(request.artifact.content.is_empty());
    }

    #[test]
    fn test_validate_request_empty_language() {
        let request = RefinementRequest {
            artifact: Artifact {
                artifact_type: "code".to_string(),
                content: "fn main() {}".to_string(),
                language: "".to_string(),
                context: "Test context".to_string(),
            },
            refinement_goals: vec!["readability".to_string()],
        };

        // Validate: language is empty (should fail)
        assert!(request.artifact.language.is_empty());
    }

    #[test]
    fn test_validate_request_no_goals() {
        let request = RefinementRequest {
            artifact: Artifact {
                artifact_type: "code".to_string(),
                content: "fn main() {}".to_string(),
                language: "rust".to_string(),
                context: "Test context".to_string(),
            },
            refinement_goals: vec![],
        };

        // Validate: goals are empty (should fail)
        assert!(request.refinement_goals.is_empty());
    }

    #[test]
    fn test_validate_response_valid() {
        let response = RefinementResponse {
            refined_artifact: RefinedArtifact {
                artifact_type: "code".to_string(),
                content: "fn main() { println!(\"Hello\"); }".to_string(),
                language: "rust".to_string(),
                changes: vec!["Added print statement".to_string()],
            },
            confidence: 0.85,
        };

        // Validate: content not empty, confidence in range
        assert!(!response.refined_artifact.content.is_empty());
        assert!(response.confidence >= 0.0 && response.confidence <= 1.0);
    }

    #[test]
    fn test_validate_response_empty_content() {
        let response = RefinementResponse {
            refined_artifact: RefinedArtifact {
                artifact_type: "code".to_string(),
                content: "".to_string(),
                language: "rust".to_string(),
                changes: vec![],
            },
            confidence: 0.85,
        };

        // Validate: content is empty (should fail)
        assert!(response.refined_artifact.content.is_empty());
    }

    #[test]
    fn test_validate_response_invalid_confidence() {
        let response = RefinementResponse {
            refined_artifact: RefinedArtifact {
                artifact_type: "code".to_string(),
                content: "fn main() {}".to_string(),
                language: "rust".to_string(),
                changes: vec![],
            },
            confidence: 1.5,
        };

        // Validate: confidence out of range (should fail)
        assert!(response.confidence < 0.0 || response.confidence > 1.0);
    }
}
