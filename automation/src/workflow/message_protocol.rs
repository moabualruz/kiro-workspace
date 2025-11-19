//! AI-Automation Message Protocol
//!
//! Defines the message protocol for communication between AI and Automation components.
//! Includes message types, serialization/deserialization, validation, and routing.

use crate::workflow::WorkflowPhase;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use uuid::Uuid;

/// Message protocol version
pub const MESSAGE_PROTOCOL_VERSION: &str = "1.0";

/// Unique identifier for a message
pub type MessageId = String;

/// Unique identifier for correlating related messages
pub type CorrelationId = String;

/// Message type enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash)]
#[serde(rename_all = "snake_case")]
pub enum MessageType {
    /// AI → Automation: Analysis complete
    AnalysisComplete,

    /// AI → Automation: Clarification needed
    ClarificationNeeded,

    /// AI → Automation: Refinement complete
    RefinementComplete,

    /// AI → Automation: Validation result
    ValidationResult,

    /// Automation → AI: Request analysis
    RequestAnalysis,

    /// Automation → AI: Request clarification
    RequestClarification,

    /// Automation → AI: Request refinement
    RequestRefinement,

    /// Automation → AI: Request validation
    RequestValidation,
}

impl std::fmt::Display for MessageType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MessageType::AnalysisComplete => write!(f, "AnalysisComplete"),
            MessageType::ClarificationNeeded => write!(f, "ClarificationNeeded"),
            MessageType::RefinementComplete => write!(f, "RefinementComplete"),
            MessageType::ValidationResult => write!(f, "ValidationResult"),
            MessageType::RequestAnalysis => write!(f, "RequestAnalysis"),
            MessageType::RequestClarification => write!(f, "RequestClarification"),
            MessageType::RequestRefinement => write!(f, "RequestRefinement"),
            MessageType::RequestValidation => write!(f, "RequestValidation"),
        }
    }
}

/// Message metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageMetadata {
    /// Unique message identifier
    pub message_id: MessageId,

    /// Correlation ID for tracking related messages
    pub correlation_id: CorrelationId,

    /// Protocol version
    pub version: String,

    /// Message creation timestamp
    pub timestamp: DateTime<Utc>,

    /// Sender identifier (AI or Automation)
    pub sender: String,

    /// Receiver identifier (AI or Automation)
    pub receiver: String,
}

impl MessageMetadata {
    /// Create new message metadata
    pub fn new(sender: String, receiver: String) -> Self {
        MessageMetadata {
            message_id: Uuid::new_v4().to_string(),
            correlation_id: Uuid::new_v4().to_string(),
            version: MESSAGE_PROTOCOL_VERSION.to_string(),
            timestamp: Utc::now(),
            sender,
            receiver,
        }
    }

    /// Create metadata with correlation ID
    pub fn with_correlation(
        sender: String,
        receiver: String,
        correlation_id: CorrelationId,
    ) -> Self {
        MessageMetadata {
            message_id: Uuid::new_v4().to_string(),
            correlation_id,
            version: MESSAGE_PROTOCOL_VERSION.to_string(),
            timestamp: Utc::now(),
            sender,
            receiver,
        }
    }
}

impl Default for MessageMetadata {
    fn default() -> Self {
        MessageMetadata {
            message_id: Uuid::new_v4().to_string(),
            correlation_id: Uuid::new_v4().to_string(),
            version: MESSAGE_PROTOCOL_VERSION.to_string(),
            timestamp: Utc::now(),
            sender: "unknown".to_string(),
            receiver: "unknown".to_string(),
        }
    }
}

/// Message payload for AI → Automation messages
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AIPayload {
    /// Extracted developer intent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intent: Option<String>,

    /// Extracted domain logic
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_logic: Option<String>,

    /// Clarification questions
    #[serde(skip_serializing_if = "Option::is_none")]
    pub questions: Option<Vec<String>>,

    /// Assumptions made by AI
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assumptions: Option<Vec<String>>,

    /// Recommendations from AI
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recommendations: Option<Vec<String>>,

    /// Validation errors
    #[serde(skip_serializing_if = "Option::is_none")]
    pub validation_errors: Option<Vec<String>>,

    /// Validation warnings
    #[serde(skip_serializing_if = "Option::is_none")]
    pub validation_warnings: Option<Vec<String>>,

    /// Confidence score (0.0 to 1.0)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confidence: Option<f64>,

    /// Whether approval is required
    pub requires_approval: bool,

    /// Reason for approval requirement
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approval_reason: Option<String>,

    /// Additional structured data
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

impl AIPayload {
    /// Create new AI payload
    pub fn new() -> Self {
        AIPayload {
            intent: None,
            domain_logic: None,
            questions: None,
            assumptions: None,
            recommendations: None,
            validation_errors: None,
            validation_warnings: None,
            confidence: None,
            requires_approval: false,
            approval_reason: None,
            extra: HashMap::new(),
        }
    }

    /// Set intent
    pub fn with_intent(mut self, intent: String) -> Self {
        self.intent = Some(intent);
        self
    }

    /// Set domain logic
    pub fn with_domain_logic(mut self, logic: String) -> Self {
        self.domain_logic = Some(logic);
        self
    }

    /// Set questions
    pub fn with_questions(mut self, questions: Vec<String>) -> Self {
        self.questions = Some(questions);
        self
    }

    /// Set assumptions
    pub fn with_assumptions(mut self, assumptions: Vec<String>) -> Self {
        self.assumptions = Some(assumptions);
        self
    }

    /// Set recommendations
    pub fn with_recommendations(mut self, recommendations: Vec<String>) -> Self {
        self.recommendations = Some(recommendations);
        self
    }

    /// Set validation errors
    pub fn with_validation_errors(mut self, errors: Vec<String>) -> Self {
        self.validation_errors = Some(errors);
        self
    }

    /// Set validation warnings
    pub fn with_validation_warnings(mut self, warnings: Vec<String>) -> Self {
        self.validation_warnings = Some(warnings);
        self
    }

    /// Set confidence
    pub fn with_confidence(mut self, confidence: f64) -> Self {
        self.confidence = Some(confidence);
        self
    }

    /// Mark as requiring approval
    pub fn with_approval_required(mut self, reason: String) -> Self {
        self.requires_approval = true;
        self.approval_reason = Some(reason);
        self
    }

    /// Add extra field
    pub fn with_extra(mut self, key: String, value: Value) -> Self {
        self.extra.insert(key, value);
        self
    }
}

impl Default for AIPayload {
    fn default() -> Self {
        Self::new()
    }
}

/// Message payload for Automation → AI messages
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutomationPayload {
    /// Raw developer input
    #[serde(skip_serializing_if = "Option::is_none")]
    pub developer_input: Option<String>,

    /// Clarification answers
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clarification_answers: Option<HashMap<String, String>>,

    /// Generated code or artifacts
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generated_code: Option<String>,

    /// Metadata snapshot
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Value>,

    /// Context information
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context: Option<Value>,

    /// Additional structured data
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

impl AutomationPayload {
    /// Create new Automation payload
    pub fn new() -> Self {
        AutomationPayload {
            developer_input: None,
            clarification_answers: None,
            generated_code: None,
            metadata: None,
            context: None,
            extra: HashMap::new(),
        }
    }

    /// Set developer input
    pub fn with_developer_input(mut self, input: String) -> Self {
        self.developer_input = Some(input);
        self
    }

    /// Set clarification answers
    pub fn with_clarification_answers(mut self, answers: HashMap<String, String>) -> Self {
        self.clarification_answers = Some(answers);
        self
    }

    /// Set generated code
    pub fn with_generated_code(mut self, code: String) -> Self {
        self.generated_code = Some(code);
        self
    }

    /// Set metadata
    pub fn with_metadata(mut self, metadata: Value) -> Self {
        self.metadata = Some(metadata);
        self
    }

    /// Set context
    pub fn with_context(mut self, context: Value) -> Self {
        self.context = Some(context);
        self
    }

    /// Add extra field
    pub fn with_extra(mut self, key: String, value: Value) -> Self {
        self.extra.insert(key, value);
        self
    }
}

impl Default for AutomationPayload {
    fn default() -> Self {
        Self::new()
    }
}

/// Constraints for message processing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageConstraints {
    /// Workspace rules
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workspace_rules: Option<Vec<String>>,

    /// Steering rules
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steering_rules: Option<Vec<String>>,

    /// Compliance requirements
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compliance_requirements: Option<Vec<String>>,

    /// Additional constraints
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

impl MessageConstraints {
    /// Create new constraints
    pub fn new() -> Self {
        MessageConstraints {
            workspace_rules: None,
            steering_rules: None,
            compliance_requirements: None,
            extra: HashMap::new(),
        }
    }

    /// Set workspace rules
    pub fn with_workspace_rules(mut self, rules: Vec<String>) -> Self {
        self.workspace_rules = Some(rules);
        self
    }

    /// Set steering rules
    pub fn with_steering_rules(mut self, rules: Vec<String>) -> Self {
        self.steering_rules = Some(rules);
        self
    }

    /// Set compliance requirements
    pub fn with_compliance_requirements(mut self, requirements: Vec<String>) -> Self {
        self.compliance_requirements = Some(requirements);
        self
    }

    /// Add extra field
    pub fn with_extra(mut self, key: String, value: Value) -> Self {
        self.extra.insert(key, value);
        self
    }
}

impl Default for MessageConstraints {
    fn default() -> Self {
        Self::new()
    }
}

/// Protocol message for AI-Automation communication
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtocolMessage {
    /// Message type
    pub message_type: MessageType,

    /// Workflow phase
    pub phase: WorkflowPhase,

    /// Message metadata
    pub metadata: MessageMetadata,

    /// AI payload (for AI → Automation messages)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ai_payload: Option<AIPayload>,

    /// Automation payload (for Automation → AI messages)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub automation_payload: Option<AutomationPayload>,

    /// Message constraints
    #[serde(skip_serializing_if = "Option::is_none")]
    pub constraints: Option<MessageConstraints>,
}

impl ProtocolMessage {
    /// Create new protocol message from AI
    pub fn from_ai(
        message_type: MessageType,
        phase: WorkflowPhase,
        sender: String,
        receiver: String,
    ) -> Self {
        ProtocolMessage {
            message_type,
            phase,
            metadata: MessageMetadata::new(sender, receiver),
            ai_payload: Some(AIPayload::new()),
            automation_payload: None,
            constraints: None,
        }
    }

    /// Create new protocol message from Automation
    pub fn from_automation(
        message_type: MessageType,
        phase: WorkflowPhase,
        sender: String,
        receiver: String,
    ) -> Self {
        ProtocolMessage {
            message_type,
            phase,
            metadata: MessageMetadata::new(sender, receiver),
            ai_payload: None,
            automation_payload: Some(AutomationPayload::new()),
            constraints: None,
        }
    }

    /// Set AI payload
    pub fn with_ai_payload(mut self, payload: AIPayload) -> Self {
        self.ai_payload = Some(payload);
        self
    }

    /// Set Automation payload
    pub fn with_automation_payload(mut self, payload: AutomationPayload) -> Self {
        self.automation_payload = Some(payload);
        self
    }

    /// Set constraints
    pub fn with_constraints(mut self, constraints: MessageConstraints) -> Self {
        self.constraints = Some(constraints);
        self
    }

    /// Set correlation ID
    pub fn with_correlation_id(mut self, correlation_id: CorrelationId) -> Self {
        self.metadata.correlation_id = correlation_id;
        self
    }

    /// Serialize message to JSON
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }

    /// Serialize message to JSON with pretty printing
    pub fn to_json_pretty(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    /// Deserialize message from JSON
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }
}

/// Message validation error
#[derive(Debug, Clone)]
pub struct MessageValidationError {
    /// Error message
    pub message: String,

    /// Field that failed validation
    pub field: Option<String>,
}

impl MessageValidationError {
    /// Create new validation error
    pub fn new(message: String) -> Self {
        MessageValidationError {
            message,
            field: None,
        }
    }

    /// Create validation error with field
    pub fn with_field(message: String, field: String) -> Self {
        MessageValidationError {
            message,
            field: Some(field),
        }
    }
}

impl std::fmt::Display for MessageValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(field) = &self.field {
            write!(f, "{}: {}", field, self.message)
        } else {
            write!(f, "{}", self.message)
        }
    }
}

impl std::error::Error for MessageValidationError {}

/// Message validator
pub struct MessageValidator;

impl MessageValidator {
    /// Validate protocol message
    pub fn validate(message: &ProtocolMessage) -> Result<(), Vec<MessageValidationError>> {
        let mut errors = Vec::new();

        // Validate metadata
        if message.metadata.message_id.is_empty() {
            errors.push(MessageValidationError::with_field(
                "Message ID cannot be empty".to_string(),
                "metadata.message_id".to_string(),
            ));
        }

        if message.metadata.correlation_id.is_empty() {
            errors.push(MessageValidationError::with_field(
                "Correlation ID cannot be empty".to_string(),
                "metadata.correlation_id".to_string(),
            ));
        }

        if message.metadata.sender.is_empty() {
            errors.push(MessageValidationError::with_field(
                "Sender cannot be empty".to_string(),
                "metadata.sender".to_string(),
            ));
        }

        if message.metadata.receiver.is_empty() {
            errors.push(MessageValidationError::with_field(
                "Receiver cannot be empty".to_string(),
                "metadata.receiver".to_string(),
            ));
        }

        // Validate payload presence
        if message.ai_payload.is_none() && message.automation_payload.is_none() {
            errors.push(MessageValidationError::new(
                "Message must have either AI or Automation payload".to_string(),
            ));
        }

        // Validate AI payload if present
        if let Some(ai_payload) = &message.ai_payload {
            if let Some(confidence) = ai_payload.confidence {
                if !(0.0..=1.0).contains(&confidence) {
                    errors.push(MessageValidationError::with_field(
                        "Confidence must be between 0.0 and 1.0".to_string(),
                        "ai_payload.confidence".to_string(),
                    ));
                }
            }
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}

/// Message router for dispatching messages to handlers
pub type MessageHandler = Box<dyn Fn(&ProtocolMessage) -> Result<(), String> + Send + Sync>;

pub struct MessageRouter {
    handlers: HashMap<MessageType, MessageHandler>,
}

impl MessageRouter {
    /// Create new message router
    pub fn new() -> Self {
        MessageRouter {
            handlers: HashMap::new(),
        }
    }

    /// Register handler for message type
    pub fn register(&mut self, message_type: MessageType, handler: MessageHandler) {
        self.handlers.insert(message_type, handler);
    }

    /// Route message to appropriate handler
    pub fn route(&self, message: &ProtocolMessage) -> Result<(), String> {
        match self.handlers.get(&message.message_type) {
            Some(handler) => handler(message),
            None => Err(format!(
                "No handler registered for message type: {}",
                message.message_type
            )),
        }
    }
}

impl Default for MessageRouter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_message_metadata_creation() {
        let metadata = MessageMetadata::new("AI".to_string(), "Automation".to_string());

        assert!(!metadata.message_id.is_empty());
        assert!(!metadata.correlation_id.is_empty());
        assert_eq!(metadata.version, MESSAGE_PROTOCOL_VERSION);
        assert_eq!(metadata.sender, "AI");
        assert_eq!(metadata.receiver, "Automation");
    }

    #[test]
    fn test_ai_payload_creation() {
        let payload = AIPayload::new()
            .with_intent("Add User entity".to_string())
            .with_confidence(0.95);

        assert_eq!(payload.intent, Some("Add User entity".to_string()));
        assert_eq!(payload.confidence, Some(0.95));
    }

    #[test]
    fn test_protocol_message_serialization() {
        let message = ProtocolMessage::from_ai(
            MessageType::AnalysisComplete,
            WorkflowPhase::Analysis,
            "AI".to_string(),
            "Automation".to_string(),
        );

        let json = message.to_json().expect("Failed to serialize");
        // MessageType is serialized as snake_case due to #[serde(rename_all = "snake_case")]
        assert!(json.contains("analysis_complete"));
        assert!(json.contains("analysis"));
    }

    #[test]
    fn test_protocol_message_deserialization() {
        let original = ProtocolMessage::from_ai(
            MessageType::AnalysisComplete,
            WorkflowPhase::Analysis,
            "AI".to_string(),
            "Automation".to_string(),
        );

        let json = original.to_json().expect("Failed to serialize");
        let deserialized = ProtocolMessage::from_json(&json).expect("Failed to deserialize");

        assert_eq!(deserialized.message_type, MessageType::AnalysisComplete);
        assert_eq!(deserialized.metadata.sender, "AI");
        assert_eq!(deserialized.metadata.receiver, "Automation");
    }

    #[test]
    fn test_message_validation_success() {
        let message = ProtocolMessage::from_ai(
            MessageType::AnalysisComplete,
            WorkflowPhase::Analysis,
            "AI".to_string(),
            "Automation".to_string(),
        );

        assert!(MessageValidator::validate(&message).is_ok());
    }

    #[test]
    fn test_message_validation_failure() {
        let mut message = ProtocolMessage::from_ai(
            MessageType::AnalysisComplete,
            WorkflowPhase::Analysis,
            "AI".to_string(),
            "Automation".to_string(),
        );

        message.metadata.sender = String::new();
        message.ai_payload = None;
        message.automation_payload = None;

        let result = MessageValidator::validate(&message);
        assert!(result.is_err());
        let errors = result.unwrap_err();
        assert!(!errors.is_empty());
    }

    #[test]
    fn test_message_router() {
        let mut router = MessageRouter::new();

        let handler: MessageHandler = Box::new(|msg| {
            if msg.message_type == MessageType::AnalysisComplete {
                Ok(())
            } else {
                Err("Wrong message type".to_string())
            }
        });

        router.register(MessageType::AnalysisComplete, handler);

        let message = ProtocolMessage::from_ai(
            MessageType::AnalysisComplete,
            WorkflowPhase::Analysis,
            "AI".to_string(),
            "Automation".to_string(),
        );

        assert!(router.route(&message).is_ok());
    }

    #[test]
    fn test_confidence_validation() {
        let mut message = ProtocolMessage::from_ai(
            MessageType::AnalysisComplete,
            WorkflowPhase::Analysis,
            "AI".to_string(),
            "Automation".to_string(),
        );

        if let Some(ref mut payload) = message.ai_payload {
            payload.confidence = Some(1.5); // Invalid: > 1.0
        }

        let result = MessageValidator::validate(&message);
        assert!(result.is_err());
    }
}
