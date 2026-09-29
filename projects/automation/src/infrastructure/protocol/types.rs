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
            "ClarificationResponse" | "clarificationresponse" => {
                Some(AIMessageType::ClarificationResponse)
            },
            "RefinementResponse" | "refinementresponse" => Some(AIMessageType::RefinementResponse),
            "ValidationResponse" | "validationresponse" => Some(AIMessageType::ValidationResponse),
            "DisagreementNotification" | "disagreementnotification" => {
                Some(AIMessageType::DisagreementNotification)
            },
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
    Analysis,
    /// Request for clarification
    Clarification,
    /// Request for refinement
    Refinement,
    /// Request for validation
    Validation,
    /// Request for approval
    Approval,
}

impl fmt::Display for AutomationMessageType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AutomationMessageType::Analysis => write!(f, "Analysis"),
            AutomationMessageType::Clarification => write!(f, "Clarification"),
            AutomationMessageType::Refinement => write!(f, "Refinement"),
            AutomationMessageType::Validation => write!(f, "Validation"),
            AutomationMessageType::Approval => write!(f, "Approval"),
        }
    }
}

impl AutomationMessageType {
    /// Returns all Automation message types
    pub fn all() -> &'static [AutomationMessageType] {
        &[
            AutomationMessageType::Analysis,
            AutomationMessageType::Clarification,
            AutomationMessageType::Refinement,
            AutomationMessageType::Validation,
            AutomationMessageType::Approval,
        ]
    }

    /// Parses a string into an AutomationMessageType (case-insensitive)
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "Analysis" | "analysis" | "AnalysisRequest" | "analysisrequest" => {
                Some(AutomationMessageType::Analysis)
            },
            "Clarification" | "clarification" | "ClarificationRequest" | "clarificationrequest" => {
                Some(AutomationMessageType::Clarification)
            },
            "Refinement" | "refinement" | "RefinementRequest" | "refinementrequest" => {
                Some(AutomationMessageType::Refinement)
            },
            "Validation" | "validation" | "ValidationRequest" | "validationrequest" => {
                Some(AutomationMessageType::Validation)
            },
            "Approval" | "approval" | "ApprovalRequest" | "approvalrequest" => {
                Some(AutomationMessageType::Approval)
            },
            _ => None,
        }
    }

    /// Returns valid message types for a given phase
    pub fn valid_for_phase(phase: WorkflowPhase) -> &'static [AutomationMessageType] {
        match phase {
            WorkflowPhase::Analysis => &[AutomationMessageType::Analysis],
            WorkflowPhase::Generation => &[AutomationMessageType::Approval],
            WorkflowPhase::Refinement => &[AutomationMessageType::Refinement],
            WorkflowPhase::Validation => &[AutomationMessageType::Validation],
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
