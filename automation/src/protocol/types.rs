//! Core message types for AI-Automation Protocol
//!
//! Defines the fundamental data structures used for communication between
//! AI and Automation components.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Workflow phases in the AI-Automation protocol
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum WorkflowPhase {
    /// Analysis phase: AI analyzes requirements
    Analysis,
    /// Generation phase: Code generation
    Generation,
    /// Refinement phase: AI refines generated code
    Refinement,
    /// Validation phase: AI validates artifacts
    Validation,
}

impl fmt::Display for WorkflowPhase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WorkflowPhase::Analysis => write!(f, "Analysis"),
            WorkflowPhase::Generation => write!(f, "Generation"),
            WorkflowPhase::Refinement => write!(f, "Refinement"),
            WorkflowPhase::Validation => write!(f, "Validation"),
        }
    }
}

impl WorkflowPhase {
    /// Returns all workflow phases
    pub fn all() -> &'static [WorkflowPhase] {
        &[
            WorkflowPhase::Analysis,
            WorkflowPhase::Generation,
            WorkflowPhase::Refinement,
            WorkflowPhase::Validation,
        ]
    }

    /// Parses a string into a WorkflowPhase (case-insensitive)
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "analysis" => Some(WorkflowPhase::Analysis),
            "generation" => Some(WorkflowPhase::Generation),
            "refinement" => Some(WorkflowPhase::Refinement),
            "validation" => Some(WorkflowPhase::Validation),
            _ => None,
        }
    }
}

/// Message types sent by AI component
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum AIMessageType {
    /// Response to analysis request
    AnalysisResponse,
    /// Response to clarification request
    ClarificationResponse,
    /// Response to refinement request
    RefinementResponse,
    /// Response to validation request
    ValidationResponse,
    /// Notification of disagreement
    DisagreementNotification,
}

impl fmt::Display for AIMessageType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AIMessageType::AnalysisResponse => write!(f, "AnalysisResponse"),
            AIMessageType::ClarificationResponse => write!(f, "ClarificationResponse"),
            AIMessageType::RefinementResponse => write!(f, "RefinementResponse"),
            AIMessageType::ValidationResponse => write!(f, "ValidationResponse"),
            AIMessageType::DisagreementNotification => write!(f, "DisagreementNotification"),
        }
    }
}

impl AIMessageType {
    /// Returns all AI message types
    pub fn all() -> &'static [AIMessageType] {
        &[
            AIMessageType::AnalysisResponse,
            AIMessageType::ClarificationResponse,
            AIMessageType::RefinementResponse,
            AIMessageType::ValidationResponse,
            AIMessageType::DisagreementNotification,
        ]
    }

    /// Parses a string into an AIMessageType (case-insensitive)
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "AnalysisResponse" | "analysisresponse" => Some(AIMessageType::AnalysisResponse),
            "ClarificationResponse" | "clarificationresponse" => Some(AIMessageType::ClarificationResponse),
            "RefinementResponse" | "refinementresponse" => Some(AIMessageType::RefinementResponse),
            "ValidationResponse" | "validationresponse" => Some(AIMessageType::ValidationResponse),
            "DisagreementNotification" | "disagreementnotification" => Some(AIMessageType::DisagreementNotification),
            _ => None,
        }
    }

    /// Returns valid message types for a given phase
    pub fn valid_for_phase(phase: WorkflowPhase) -> &'static [AIMessageType] {
        match phase {
            WorkflowPhase::Analysis => &[AIMessageType::AnalysisResponse],
            WorkflowPhase::Generation => &[AIMessageType::AnalysisResponse],
            WorkflowPhase::Refinement => &[AIMessageType::RefinementResponse],
            WorkflowPhase::Validation => &[AIMessageType::ValidationResponse],
        }
    }
}

/// Message types sent by Automation component
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum AutomationMessageType {
    /// Request for analysis
    AnalysisRequest,
    /// Request for clarification
    ClarificationRequest,
    /// Request for refinement
    RefinementRequest,
    /// Request for validation
    ValidationRequest,
    /// Request for approval
    ApprovalRequest,
}

impl fmt::Display for AutomationMessageType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AutomationMessageType::AnalysisRequest => write!(f, "AnalysisRequest"),
            AutomationMessageType::ClarificationRequest => write!(f, "ClarificationRequest"),
            AutomationMessageType::RefinementRequest => write!(f, "RefinementRequest"),
            AutomationMessageType::ValidationRequest => write!(f, "ValidationRequest"),
            AutomationMessageType::ApprovalRequest => write!(f, "ApprovalRequest"),
        }
    }
}

impl AutomationMessageType {
    /// Returns all Automation message types
    pub fn all() -> &'static [AutomationMessageType] {
        &[
            AutomationMessageType::AnalysisRequest,
            AutomationMessageType::ClarificationRequest,
            AutomationMessageType::RefinementRequest,
            AutomationMessageType::ValidationRequest,
            AutomationMessageType::ApprovalRequest,
        ]
    }

    /// Parses a string into an AutomationMessageType (case-insensitive)
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "AnalysisRequest" | "analysisrequest" => Some(AutomationMessageType::AnalysisRequest),
            "ClarificationRequest" | "clarificationrequest" => Some(AutomationMessageType::ClarificationRequest),
            "RefinementRequest" | "refinementrequest" => Some(AutomationMessageType::RefinementRequest),
            "ValidationRequest" | "validationrequest" => Some(AutomationMessageType::ValidationRequest),
            "ApprovalRequest" | "approvalrequest" => Some(AutomationMessageType::ApprovalRequest),
            _ => None,
        }
    }

    /// Returns valid message types for a given phase
    pub fn valid_for_phase(phase: WorkflowPhase) -> &'static [AutomationMessageType] {
        match phase {
            WorkflowPhase::Analysis => &[AutomationMessageType::AnalysisRequest],
            WorkflowPhase::Generation => &[AutomationMessageType::ApprovalRequest],
            WorkflowPhase::Refinement => &[AutomationMessageType::RefinementRequest],
            WorkflowPhase::Validation => &[AutomationMessageType::ValidationRequest],
        }
    }
}

/// Represents a message exchanged between AI and Automation components
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    /// Type of message (e.g., "AnalysisRequest", "AnalysisResponse")
    pub message_type: String,

    /// Workflow phase (e.g., "analysis", "clarification", "refinement", "validation")
    pub phase: String,

    /// Unique identifier for request tracking
    pub request_id: String,

    /// ISO8601 timestamp
    pub timestamp: DateTime<Utc>,

    /// Phase-specific content
    pub content: serde_json::Value,

    /// Common metadata
    pub metadata: MessageMetadata,
}

/// Metadata common to all messages
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageMetadata {
    /// Project identifier
    pub project_id: String,

    /// User identifier
    pub user_id: String,

    /// Correlation ID for tracing
    pub correlation_id: String,

    /// Processing time in milliseconds
    pub processing_time: Option<u64>,

    /// AI model name
    pub model: Option<String>,

    /// Protocol version
    pub version: Option<String>,
}

/// Confidence score with reasoning and contributing factors
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfidenceScore {
    /// Score from 0.0 to 1.0
    pub score: f64,

    /// Reasoning for the confidence level
    pub reasoning: String,

    /// Contributing factors to the score
    pub factors: Vec<ConfidenceFactor>,
}

/// Individual factor contributing to confidence score
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfidenceFactor {
    /// Name of the factor
    pub name: String,

    /// Weight of this factor (0.0 to 1.0)
    pub weight: f64,

    /// Value of this factor (0.0 to 1.0)
    pub value: f64,
}

impl ConfidenceScore {
    /// Creates a new confidence score
    pub fn new(score: f64, reasoning: String) -> Self {
        Self {
            score: score.clamp(0.0, 1.0),
            reasoning,
            factors: Vec::new(),
        }
    }

    /// Adds a contributing factor
    pub fn add_factor(mut self, name: String, weight: f64, value: f64) -> Self {
        self.factors.push(ConfidenceFactor {
            name,
            weight: weight.clamp(0.0, 1.0),
            value: value.clamp(0.0, 1.0),
        });
        self
    }

    /// Calculates weighted average of factors
    pub fn calculate_from_factors(&mut self) {
        if self.factors.is_empty() {
            return;
        }

        let total_weight: f64 = self.factors.iter().map(|f| f.weight).sum();
        if total_weight == 0.0 {
            return;
        }

        let weighted_sum: f64 = self.factors.iter().map(|f| f.value * f.weight).sum();

        self.score = (weighted_sum / total_weight).clamp(0.0, 1.0);
    }
}

/// Analysis request message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisRequest {
    pub requirements: AnalysisRequirements,
}

/// Requirements for analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisRequirements {
    pub description: String,
    pub context: String,
    pub constraints: Vec<String>,
}

/// Analysis response message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisResponse {
    pub analysis: Analysis,
    pub confidence: f64,
}

/// Analysis results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Analysis {
    pub summary: String,
    pub insights: Vec<String>,
    pub recommendations: Vec<String>,
    pub risks: Vec<String>,
}

/// Clarification request message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClarificationRequest {
    pub ambiguities: Vec<Ambiguity>,
}

/// Ambiguous topic requiring clarification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ambiguity {
    pub topic: String,
    pub description: String,
    pub options: Vec<String>,
}

/// Clarification response message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClarificationResponse {
    pub clarifications: Vec<Clarification>,
    pub confidence: f64,
}

/// Clarification result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Clarification {
    pub topic: String,
    pub resolution: String,
    pub rationale: String,
}

/// Refinement request message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefinementRequest {
    pub artifact: Artifact,
    pub refinement_goals: Vec<String>,
}

/// Artifact to be refined
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Artifact {
    pub artifact_type: String, // "code", "design", "documentation"
    pub content: String,
    pub language: String,
    pub context: String,
}

/// Refinement response message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefinementResponse {
    pub refined_artifact: RefinedArtifact,
    pub confidence: f64,
}

/// Refined artifact with changes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefinedArtifact {
    pub artifact_type: String,
    pub content: String,
    pub language: String,
    pub changes: Vec<String>,
}

/// Validation request message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationRequest {
    pub artifact: Artifact,
    pub requirements: ValidationRequirements,
}

/// Requirements for validation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationRequirements {
    pub description: String,
    pub acceptance_criteria: Vec<String>,
}

/// Validation response message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResponse {
    pub validation: Validation,
    pub confidence: f64,
}

/// Validation results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Validation {
    pub is_valid: bool,
    pub issues: Vec<ValidationIssue>,
    pub suggestions: Vec<String>,
}

/// Individual validation issue
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationIssue {
    pub severity: String, // "error", "warning", "info"
    pub message: String,
    pub location: String,
}

impl Message {
    /// Creates a new message
    pub fn new(
        message_type: String,
        phase: String,
        request_id: String,
        content: serde_json::Value,
        metadata: MessageMetadata,
    ) -> Self {
        Self {
            message_type,
            phase,
            request_id,
            timestamp: Utc::now(),
            content,
            metadata,
        }
    }

    /// Gets the message type
    pub fn message_type(&self) -> &str {
        &self.message_type
    }

    /// Gets the phase
    pub fn phase(&self) -> &str {
        &self.phase
    }

    /// Gets the request ID
    pub fn request_id(&self) -> &str {
        &self.request_id
    }
}

impl MessageMetadata {
    /// Creates new metadata
    pub fn new(project_id: String, user_id: String, correlation_id: String) -> Self {
        Self {
            project_id,
            user_id,
            correlation_id,
            processing_time: None,
            model: None,
            version: None,
        }
    }

    /// Sets processing time
    pub fn with_processing_time(mut self, time_ms: u64) -> Self {
        self.processing_time = Some(time_ms);
        self
    }

    /// Sets model name
    pub fn with_model(mut self, model: String) -> Self {
        self.model = Some(model);
        self
    }

    /// Sets version
    pub fn with_version(mut self, version: String) -> Self {
        self.version = Some(version);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_workflow_phase_display() {
        assert_eq!(WorkflowPhase::Analysis.to_string(), "Analysis");
        assert_eq!(WorkflowPhase::Generation.to_string(), "Generation");
        assert_eq!(WorkflowPhase::Refinement.to_string(), "Refinement");
        assert_eq!(WorkflowPhase::Validation.to_string(), "Validation");
    }

    #[test]
    fn test_workflow_phase_from_str() {
        assert_eq!(WorkflowPhase::from_str("Analysis"), Some(WorkflowPhase::Analysis));
        assert_eq!(WorkflowPhase::from_str("Generation"), Some(WorkflowPhase::Generation));
        assert_eq!(WorkflowPhase::from_str("Refinement"), Some(WorkflowPhase::Refinement));
        assert_eq!(WorkflowPhase::from_str("Validation"), Some(WorkflowPhase::Validation));
        assert_eq!(WorkflowPhase::from_str("Invalid"), None);
    }

    #[test]
    fn test_workflow_phase_all() {
        let phases = WorkflowPhase::all();
        assert_eq!(phases.len(), 4);
        assert!(phases.contains(&WorkflowPhase::Analysis));
        assert!(phases.contains(&WorkflowPhase::Generation));
        assert!(phases.contains(&WorkflowPhase::Refinement));
        assert!(phases.contains(&WorkflowPhase::Validation));
    }

    #[test]
    fn test_ai_message_type_display() {
        assert_eq!(AIMessageType::AnalysisResponse.to_string(), "AnalysisResponse");
        assert_eq!(AIMessageType::ClarificationResponse.to_string(), "ClarificationResponse");
        assert_eq!(AIMessageType::RefinementResponse.to_string(), "RefinementResponse");
        assert_eq!(AIMessageType::ValidationResponse.to_string(), "ValidationResponse");
        assert_eq!(AIMessageType::DisagreementNotification.to_string(), "DisagreementNotification");
    }

    #[test]
    fn test_ai_message_type_from_str() {
        assert_eq!(AIMessageType::from_str("AnalysisResponse"), Some(AIMessageType::AnalysisResponse));
        assert_eq!(AIMessageType::from_str("ClarificationResponse"), Some(AIMessageType::ClarificationResponse));
        assert_eq!(AIMessageType::from_str("RefinementResponse"), Some(AIMessageType::RefinementResponse));
        assert_eq!(AIMessageType::from_str("ValidationResponse"), Some(AIMessageType::ValidationResponse));
        assert_eq!(AIMessageType::from_str("DisagreementNotification"), Some(AIMessageType::DisagreementNotification));
        assert_eq!(AIMessageType::from_str("Invalid"), None);
    }

    #[test]
    fn test_ai_message_type_valid_for_phase() {
        let analysis_types = AIMessageType::valid_for_phase(WorkflowPhase::Analysis);
        assert_eq!(analysis_types.len(), 1);
        assert!(analysis_types.contains(&AIMessageType::AnalysisResponse));

        let refinement_types = AIMessageType::valid_for_phase(WorkflowPhase::Refinement);
        assert_eq!(refinement_types.len(), 1);
        assert!(refinement_types.contains(&AIMessageType::RefinementResponse));

        let validation_types = AIMessageType::valid_for_phase(WorkflowPhase::Validation);
        assert_eq!(validation_types.len(), 1);
        assert!(validation_types.contains(&AIMessageType::ValidationResponse));
    }

    #[test]
    fn test_automation_message_type_display() {
        assert_eq!(AutomationMessageType::AnalysisRequest.to_string(), "AnalysisRequest");
        assert_eq!(AutomationMessageType::ClarificationRequest.to_string(), "ClarificationRequest");
        assert_eq!(AutomationMessageType::RefinementRequest.to_string(), "RefinementRequest");
        assert_eq!(AutomationMessageType::ValidationRequest.to_string(), "ValidationRequest");
        assert_eq!(AutomationMessageType::ApprovalRequest.to_string(), "ApprovalRequest");
    }

    #[test]
    fn test_automation_message_type_from_str() {
        assert_eq!(AutomationMessageType::from_str("AnalysisRequest"), Some(AutomationMessageType::AnalysisRequest));
        assert_eq!(AutomationMessageType::from_str("ClarificationRequest"), Some(AutomationMessageType::ClarificationRequest));
        assert_eq!(AutomationMessageType::from_str("RefinementRequest"), Some(AutomationMessageType::RefinementRequest));
        assert_eq!(AutomationMessageType::from_str("ValidationRequest"), Some(AutomationMessageType::ValidationRequest));
        assert_eq!(AutomationMessageType::from_str("ApprovalRequest"), Some(AutomationMessageType::ApprovalRequest));
        assert_eq!(AutomationMessageType::from_str("Invalid"), None);
    }

    #[test]
    fn test_automation_message_type_valid_for_phase() {
        let analysis_types = AutomationMessageType::valid_for_phase(WorkflowPhase::Analysis);
        assert_eq!(analysis_types.len(), 1);
        assert!(analysis_types.contains(&AutomationMessageType::AnalysisRequest));

        let generation_types = AutomationMessageType::valid_for_phase(WorkflowPhase::Generation);
        assert_eq!(generation_types.len(), 1);
        assert!(generation_types.contains(&AutomationMessageType::ApprovalRequest));

        let refinement_types = AutomationMessageType::valid_for_phase(WorkflowPhase::Refinement);
        assert_eq!(refinement_types.len(), 1);
        assert!(refinement_types.contains(&AutomationMessageType::RefinementRequest));

        let validation_types = AutomationMessageType::valid_for_phase(WorkflowPhase::Validation);
        assert_eq!(validation_types.len(), 1);
        assert!(validation_types.contains(&AutomationMessageType::ValidationRequest));
    }

    #[test]
    fn test_confidence_score_creation() {
        let score = ConfidenceScore::new(0.85, "High confidence".to_string());
        assert_eq!(score.score, 0.85);
        assert_eq!(score.reasoning, "High confidence");
        assert!(score.factors.is_empty());
    }

    #[test]
    fn test_confidence_score_clamping() {
        let score = ConfidenceScore::new(1.5, "Test".to_string());
        assert_eq!(score.score, 1.0);

        let score = ConfidenceScore::new(-0.5, "Test".to_string());
        assert_eq!(score.score, 0.0);
    }

    #[test]
    fn test_confidence_score_with_factors() {
        let mut score = ConfidenceScore::new(0.0, "Test".to_string())
            .add_factor("factor1".to_string(), 0.5, 0.8)
            .add_factor("factor2".to_string(), 0.5, 0.9);

        score.calculate_from_factors();
        assert!((score.score - 0.85).abs() < 0.01);
    }

    #[test]
    fn test_message_creation() {
        let metadata = MessageMetadata::new(
            "proj-1".to_string(),
            "user-1".to_string(),
            "corr-1".to_string(),
        );
        let message = Message::new(
            "AnalysisRequest".to_string(),
            "analysis".to_string(),
            "req-1".to_string(),
            serde_json::json!({}),
            metadata,
        );

        assert_eq!(message.message_type(), "AnalysisRequest");
        assert_eq!(message.phase(), "analysis");
        assert_eq!(message.request_id(), "req-1");
    }

    #[test]
    fn test_metadata_builder() {
        let metadata = MessageMetadata::new(
            "proj-1".to_string(),
            "user-1".to_string(),
            "corr-1".to_string(),
        )
        .with_processing_time(100)
        .with_model("gpt-4".to_string())
        .with_version("1.0".to_string());

        assert_eq!(metadata.processing_time, Some(100));
        assert_eq!(metadata.model, Some("gpt-4".to_string()));
        assert_eq!(metadata.version, Some("1.0".to_string()));
    }
}
