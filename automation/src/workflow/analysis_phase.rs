//! Analysis Phase Handler
//!
//! Implements the Analysis phase of the workflow where AI analyzes developer intent
//! and extracts domain logic. This is the second phase in the 7-phase workflow.
//!
//! Implements Requirements:
//! - Requirement 20: Multi-Step AI-Automation Collaboration
//! - Requirement 68: AI Responsibilities (intent interpretation, domain logic extraction)
//! - Requirement 111: Analysis Phase Handler

use crate::workflow::{
    PhaseContext, PhaseHandler, PhaseOutput, WorkflowPhase, WorkflowResult, WorkflowError,
    AIPayload,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use uuid::Uuid;

/// Analysis result containing extracted intent and domain logic
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisResult {
    /// Unique identifier for this analysis
    pub analysis_id: String,

    /// Extracted developer intent
    pub intent: String,

    /// Extracted domain logic
    pub domain_logic: DomainLogic,

    /// Identified assumptions
    pub assumptions: Vec<Assumption>,

    /// Confidence score (0.0 to 1.0)
    pub confidence: f64,

    /// Clarification questions if confidence is low
    pub clarification_questions: Vec<String>,

    /// Whether approval is required
    pub requires_approval: bool,

    /// Approval reason if required
    pub approval_reason: Option<String>,
}

impl AnalysisResult {
    /// Create a new analysis result
    pub fn new(intent: String, domain_logic: DomainLogic) -> Self {
        AnalysisResult {
            analysis_id: Uuid::new_v4().to_string(),
            intent,
            domain_logic,
            assumptions: Vec::new(),
            confidence: 0.5,
            clarification_questions: Vec::new(),
            requires_approval: false,
            approval_reason: None,
        }
    }

    /// Add an assumption
    pub fn add_assumption(mut self, assumption: Assumption) -> Self {
        self.assumptions.push(assumption);
        self
    }

    /// Set confidence score
    pub fn with_confidence(mut self, confidence: f64) -> Self {
        self.confidence = confidence.clamp(0.0, 1.0);
        self
    }

    /// Add clarification question
    pub fn add_clarification_question(mut self, question: String) -> Self {
        self.clarification_questions.push(question);
        self
    }

    /// Mark as requiring approval
    pub fn with_approval_required(mut self, reason: String) -> Self {
        self.requires_approval = true;
        self.approval_reason = Some(reason);
        self
    }

    /// Convert to protocol message payload
    pub fn to_ai_payload(&self) -> AIPayload {
        AIPayload::new()
            .with_intent(self.intent.clone())
            .with_domain_logic(serde_json::to_string(&self.domain_logic).unwrap_or_default())
            .with_assumptions(
                self.assumptions
                    .iter()
                    .map(|a| a.description.clone())
                    .collect(),
            )
            .with_confidence(self.confidence)
            .with_questions(self.clarification_questions.clone())
            .with_approval_required(
                self.approval_reason
                    .clone()
                    .unwrap_or_else(|| "Analysis requires approval".to_string()),
            )
    }
}

/// Extracted domain logic from developer input
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainLogic {
    /// Identified domain entities
    pub entities: Vec<DomainEntity>,

    /// Identified domain events
    pub events: Vec<DomainEvent>,

    /// Identified domain operations
    pub operations: Vec<DomainOperation>,

    /// Identified relationships between entities
    pub relationships: Vec<EntityRelationship>,

    /// Domain vocabulary (ubiquitous language)
    pub vocabulary: HashMap<String, String>,
}

impl DomainLogic {
    /// Create new domain logic
    pub fn new() -> Self {
        DomainLogic {
            entities: Vec::new(),
            events: Vec::new(),
            operations: Vec::new(),
            relationships: Vec::new(),
            vocabulary: HashMap::new(),
        }
    }

    /// Add an entity
    pub fn add_entity(mut self, entity: DomainEntity) -> Self {
        self.entities.push(entity);
        self
    }

    /// Add an event
    pub fn add_event(mut self, event: DomainEvent) -> Self {
        self.events.push(event);
        self
    }

    /// Add an operation
    pub fn add_operation(mut self, operation: DomainOperation) -> Self {
        self.operations.push(operation);
        self
    }

    /// Add a relationship
    pub fn add_relationship(mut self, relationship: EntityRelationship) -> Self {
        self.relationships.push(relationship);
        self
    }

    /// Add vocabulary term
    pub fn add_vocabulary(mut self, term: String, definition: String) -> Self {
        self.vocabulary.insert(term, definition);
        self
    }
}

impl Default for DomainLogic {
    fn default() -> Self {
        Self::new()
    }
}

/// A domain entity extracted from developer input
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainEntity {
    /// Entity name
    pub name: String,

    /// Entity description
    pub description: String,

    /// Entity attributes
    pub attributes: Vec<EntityAttribute>,

    /// Whether this is an aggregate root
    pub is_aggregate_root: bool,
}

impl DomainEntity {
    /// Create a new domain entity
    pub fn new(name: String, description: String) -> Self {
        DomainEntity {
            name,
            description,
            attributes: Vec::new(),
            is_aggregate_root: false,
        }
    }

    /// Add an attribute
    pub fn add_attribute(mut self, attribute: EntityAttribute) -> Self {
        self.attributes.push(attribute);
        self
    }

    /// Mark as aggregate root
    pub fn as_aggregate_root(mut self) -> Self {
        self.is_aggregate_root = true;
        self
    }
}

/// An attribute of a domain entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityAttribute {
    /// Attribute name
    pub name: String,

    /// Attribute type
    pub attribute_type: String,

    /// Whether attribute is required
    pub required: bool,

    /// Attribute description
    pub description: Option<String>,
}

impl EntityAttribute {
    /// Create a new entity attribute
    pub fn new(name: String, attribute_type: String, required: bool) -> Self {
        EntityAttribute {
            name,
            attribute_type,
            required,
            description: None,
        }
    }

    /// Set description
    pub fn with_description(mut self, description: String) -> Self {
        self.description = Some(description);
        self
    }
}

/// A domain event extracted from developer input
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainEvent {
    /// Event name
    pub name: String,

    /// Event description
    pub description: String,

    /// Entity that triggers this event
    pub triggered_by: String,

    /// Entities affected by this event
    pub affects: Vec<String>,
}

impl DomainEvent {
    /// Create a new domain event
    pub fn new(name: String, description: String, triggered_by: String) -> Self {
        DomainEvent {
            name,
            description,
            triggered_by,
            affects: Vec::new(),
        }
    }

    /// Add affected entity
    pub fn affects(mut self, entity: String) -> Self {
        self.affects.push(entity);
        self
    }
}

/// A domain operation extracted from developer input
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainOperation {
    /// Operation name
    pub name: String,

    /// Operation description
    pub description: String,

    /// Input parameters
    pub inputs: Vec<OperationParameter>,

    /// Output/return type
    pub output: Option<String>,

    /// Entities involved in this operation
    pub entities_involved: Vec<String>,
}

impl DomainOperation {
    /// Create a new domain operation
    pub fn new(name: String, description: String) -> Self {
        DomainOperation {
            name,
            description,
            inputs: Vec::new(),
            output: None,
            entities_involved: Vec::new(),
        }
    }

    /// Add input parameter
    pub fn add_input(mut self, parameter: OperationParameter) -> Self {
        self.inputs.push(parameter);
        self
    }

    /// Set output type
    pub fn with_output(mut self, output: String) -> Self {
        self.output = Some(output);
        self
    }

    /// Add involved entity
    pub fn involves_entity(mut self, entity: String) -> Self {
        self.entities_involved.push(entity);
        self
    }
}

/// A parameter for a domain operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationParameter {
    /// Parameter name
    pub name: String,

    /// Parameter type
    pub param_type: String,

    /// Whether parameter is required
    pub required: bool,
}

impl OperationParameter {
    /// Create a new operation parameter
    pub fn new(name: String, param_type: String, required: bool) -> Self {
        OperationParameter {
            name,
            param_type,
            required,
        }
    }
}

/// A relationship between domain entities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityRelationship {
    /// Source entity
    pub from_entity: String,

    /// Target entity
    pub to_entity: String,

    /// Relationship type (e.g., "has_many", "has_one", "belongs_to")
    pub relationship_type: String,

    /// Cardinality (e.g., "1:1", "1:N", "N:M")
    pub cardinality: String,

    /// Relationship description
    pub description: Option<String>,
}

impl EntityRelationship {
    /// Create a new entity relationship
    pub fn new(
        from_entity: String,
        to_entity: String,
        relationship_type: String,
        cardinality: String,
    ) -> Self {
        EntityRelationship {
            from_entity,
            to_entity,
            relationship_type,
            cardinality,
            description: None,
        }
    }

    /// Set description
    pub fn with_description(mut self, description: String) -> Self {
        self.description = Some(description);
        self
    }
}

/// An assumption identified during analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Assumption {
    /// Assumption description
    pub description: String,

    /// Risk level of this assumption (low, medium, high)
    pub risk_level: String,

    /// Whether this assumption needs clarification
    pub needs_clarification: bool,
}

impl Assumption {
    /// Create a new assumption
    pub fn new(description: String, risk_level: String) -> Self {
        Assumption {
            description,
            risk_level,
            needs_clarification: false,
        }
    }

    /// Mark as needing clarification
    pub fn needs_clarification(mut self) -> Self {
        self.needs_clarification = true;
        self
    }
}

/// Intent extractor for parsing developer input
pub struct IntentExtractor;

impl IntentExtractor {
    /// Extract intent from developer input
    pub fn extract(input: &str) -> String {
        // Simple intent extraction: take first sentence or key phrase
        let trimmed = input.trim();
        if let Some(period_pos) = trimmed.find('.') {
            trimmed[..period_pos].to_string()
        } else if let Some(question_pos) = trimmed.find('?') {
            trimmed[..question_pos].to_string()
        } else {
            trimmed.to_string()
        }
    }
}

/// Domain logic extractor for identifying entities, events, and operations
pub struct DomainLogicExtractor;

impl DomainLogicExtractor {
    /// Extract domain logic from developer input
    pub fn extract(input: &str) -> DomainLogic {
        let mut domain_logic = DomainLogic::new();

        // Simple extraction: look for common keywords
        let lower_input = input.to_lowercase();

        // Extract entities (look for "entity", "model", "object" keywords)
        if lower_input.contains("user") {
            domain_logic = domain_logic.add_entity(
                DomainEntity::new("User".to_string(), "User entity".to_string())
                    .add_attribute(EntityAttribute::new(
                        "id".to_string(),
                        "UUID".to_string(),
                        true,
                    ))
                    .add_attribute(EntityAttribute::new(
                        "email".to_string(),
                        "String".to_string(),
                        true,
                    ))
                    .as_aggregate_root(),
            );
        }

        if lower_input.contains("order") {
            domain_logic = domain_logic.add_entity(
                DomainEntity::new("Order".to_string(), "Order entity".to_string())
                    .add_attribute(EntityAttribute::new(
                        "id".to_string(),
                        "UUID".to_string(),
                        true,
                    ))
                    .add_attribute(EntityAttribute::new(
                        "user_id".to_string(),
                        "UUID".to_string(),
                        true,
                    ))
                    .as_aggregate_root(),
            );
        }

        // Extract events (look for "when", "after", "on" keywords)
        if lower_input.contains("created") || lower_input.contains("create") {
            domain_logic = domain_logic.add_event(
                DomainEvent::new(
                    "EntityCreated".to_string(),
                    "Entity was created".to_string(),
                    "System".to_string(),
                )
                .affects("User".to_string()),
            );
        }

        // Extract operations (look for "add", "create", "update", "delete" keywords)
        if lower_input.contains("create") {
            domain_logic = domain_logic.add_operation(
                DomainOperation::new(
                    "Create".to_string(),
                    "Create a new entity".to_string(),
                )
                .involves_entity("User".to_string()),
            );
        }

        domain_logic
    }
}

/// Assumption identifier for finding implicit assumptions
pub struct AssumptionIdentifier;

impl AssumptionIdentifier {
    /// Identify assumptions in developer input
    pub fn identify(input: &str) -> Vec<Assumption> {
        let mut assumptions = Vec::new();

        // Check for implicit assumptions
        if !input.contains("database") && !input.contains("storage") {
            assumptions.push(
                Assumption::new(
                    "No explicit database or storage mechanism specified".to_string(),
                    "medium".to_string(),
                )
                .needs_clarification(),
            );
        }

        if !input.contains("authentication") && !input.contains("auth") {
            assumptions.push(
                Assumption::new(
                    "No explicit authentication requirements specified".to_string(),
                    "high".to_string(),
                )
                .needs_clarification(),
            );
        }

        if !input.contains("error") && !input.contains("validation") {
            assumptions.push(
                Assumption::new(
                    "No explicit error handling or validation requirements specified".to_string(),
                    "medium".to_string(),
                )
                .needs_clarification(),
            );
        }

        assumptions
    }
}

/// Confidence scorer for calculating analysis confidence
pub struct ConfidenceScorer;

impl ConfidenceScorer {
    /// Calculate confidence score for analysis
    pub fn calculate(
        input: &str,
        domain_logic: &DomainLogic,
        assumptions: &[Assumption],
    ) -> f64 {
        let mut score = 0.5; // Base score

        // Clarity score: longer, more detailed input = higher clarity
        let clarity_score = (input.len() as f64 / 500.0).min(1.0);
        score += clarity_score * 0.2;

        // Completeness score: more entities and operations = more complete
        let completeness_score =
            ((domain_logic.entities.len() + domain_logic.operations.len()) as f64 / 10.0).min(1.0);
        score += completeness_score * 0.2;

        // Assumption risk score: fewer high-risk assumptions = higher confidence
        let high_risk_assumptions = assumptions
            .iter()
            .filter(|a| a.risk_level == "high")
            .count();
        let assumption_score = 1.0 - (high_risk_assumptions as f64 / 5.0).min(1.0);
        score += assumption_score * 0.2;

        // Consistency score: relationships and vocabulary = more consistent
        let consistency_score =
            ((domain_logic.relationships.len() + domain_logic.vocabulary.len()) as f64 / 10.0)
                .min(1.0);
        score += consistency_score * 0.2;

        // Normalize to 0.0-1.0 range
        score.clamp(0.0, 1.0)
    }
}

/// Analysis Phase Handler
pub struct AnalysisPhaseHandler {
    /// Current analysis result
    current_analysis: Option<AnalysisResult>,

    /// Confidence threshold for requiring clarification
    confidence_threshold: f64,
}

impl AnalysisPhaseHandler {
    /// Create a new analysis phase handler
    pub fn new() -> Self {
        AnalysisPhaseHandler {
            current_analysis: None,
            confidence_threshold: 0.7,
        }
    }

    /// Set confidence threshold
    pub fn with_confidence_threshold(mut self, threshold: f64) -> Self {
        self.confidence_threshold = threshold.clamp(0.0, 1.0);
        self
    }

    /// Perform analysis on developer input
    fn perform_analysis(&self, developer_input: &str) -> WorkflowResult<AnalysisResult> {
        // Extract intent
        let intent = IntentExtractor::extract(developer_input);

        // Extract domain logic
        let domain_logic = DomainLogicExtractor::extract(developer_input);

        // Identify assumptions
        let assumptions = AssumptionIdentifier::identify(developer_input);

        // Calculate confidence
        let confidence = ConfidenceScorer::calculate(developer_input, &domain_logic, &assumptions);

        // Create analysis result
        let mut analysis = AnalysisResult::new(intent, domain_logic);
        analysis = analysis.with_confidence(confidence);

        // Add assumptions
        for assumption in assumptions {
            analysis = analysis.add_assumption(assumption);
        }

        // Determine if clarification is needed
        if confidence < self.confidence_threshold {
            analysis = analysis.add_clarification_question(
                "Could you provide more details about the entities and their relationships?"
                    .to_string(),
            );
            analysis = analysis.add_clarification_question(
                "What are the key business operations that need to be supported?"
                    .to_string(),
            );
            analysis = analysis.add_clarification_question(
                "Are there any specific compliance or security requirements?"
                    .to_string(),
            );
            analysis = analysis.with_approval_required(
                format!(
                    "Analysis confidence ({:.1}%) below threshold ({:.1}%)",
                    confidence * 100.0,
                    self.confidence_threshold * 100.0
                ),
            );
        }

        Ok(analysis)
    }
}

impl Default for AnalysisPhaseHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl PhaseHandler for AnalysisPhaseHandler {
    fn phase(&self) -> WorkflowPhase {
        WorkflowPhase::Analysis
    }

    fn execute(&mut self, context: &PhaseContext) -> WorkflowResult<PhaseOutput> {
        // Get developer input from previous phase output
        let developer_input = context
            .previous_output
            .as_ref()
            .and_then(|output| {
                output
                    .data
                    .get("developer_input")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
            })
            .ok_or_else(|| {
                WorkflowError::PhaseExecutionFailed {
                    phase: "Analysis".to_string(),
                    reason: "No developer input found in previous phase output".to_string(),
                }
            })?;

        // Perform analysis
        let analysis = self.perform_analysis(&developer_input)?;

        // Store analysis result
        self.current_analysis = Some(analysis.clone());

        // Create phase output
        let mut output = PhaseOutput::new(WorkflowPhase::Analysis);

        // Add analysis data to output
        output = output.with_data(
            "analysis_id".to_string(),
            Value::String(analysis.analysis_id.clone()),
        );
        output = output.with_data(
            "intent".to_string(),
            Value::String(analysis.intent.clone()),
        );
        output = output.with_data(
            "domain_logic".to_string(),
            serde_json::to_value(&analysis.domain_logic)
                .unwrap_or(Value::Null),
        );
        output = output.with_data(
            "assumptions".to_string(),
            serde_json::to_value(&analysis.assumptions)
                .unwrap_or(Value::Null),
        );
        output = output.with_data(
            "confidence".to_string(),
            Value::Number(
                serde_json::Number::from_f64(analysis.confidence)
                    .unwrap_or(serde_json::Number::from(0)),
            ),
        );

        // Add messages
        output = output.with_message(format!(
            "Analysis complete with confidence: {:.1}%",
            analysis.confidence * 100.0
        ));

        // Set approval requirement if needed
        if analysis.requires_approval {
            output = output.with_approval_required(
                analysis
                    .approval_reason
                    .clone()
                    .unwrap_or_else(|| "Analysis requires approval".to_string()),
            );
        }

        Ok(output)
    }

    fn description(&self) -> String {
        "Analysis Phase: Extract intent and domain logic from developer input".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_intent_extraction() {
        let input = "Create a user management system. It should handle user registration and authentication.";
        let intent = IntentExtractor::extract(input);
        assert!(!intent.is_empty());
        assert!(intent.contains("user"));
    }

    #[test]
    fn test_domain_logic_extraction() {
        let input = "Create a user management system with orders";
        let domain_logic = DomainLogicExtractor::extract(input);
        assert!(!domain_logic.entities.is_empty());
    }

    #[test]
    fn test_assumption_identification() {
        let input = "Create a user entity";
        let assumptions = AssumptionIdentifier::identify(input);
        assert!(!assumptions.is_empty());
    }

    #[test]
    fn test_confidence_scoring() {
        let input = "Create a comprehensive user management system with authentication, authorization, and audit logging";
        let domain_logic = DomainLogic::new();
        let assumptions = vec![];
        let confidence = ConfidenceScorer::calculate(input, &domain_logic, &assumptions);
        assert!(confidence > 0.0 && confidence <= 1.0);
    }

    #[test]
    fn test_analysis_result_creation() {
        let domain_logic = DomainLogic::new();
        let analysis = AnalysisResult::new("Create user entity".to_string(), domain_logic)
            .with_confidence(0.85)
            .add_clarification_question("What are the user attributes?".to_string());

        assert_eq!(analysis.intent, "Create user entity");
        assert_eq!(analysis.confidence, 0.85);
        assert_eq!(analysis.clarification_questions.len(), 1);
    }

    #[test]
    fn test_domain_entity_creation() {
        let entity = DomainEntity::new("User".to_string(), "User entity".to_string())
            .add_attribute(EntityAttribute::new(
                "id".to_string(),
                "UUID".to_string(),
                true,
            ))
            .as_aggregate_root();

        assert_eq!(entity.name, "User");
        assert_eq!(entity.attributes.len(), 1);
        assert!(entity.is_aggregate_root);
    }

    #[test]
    fn test_analysis_phase_handler() {
        let handler = AnalysisPhaseHandler::new().with_confidence_threshold(0.7);
        assert_eq!(handler.phase(), WorkflowPhase::Analysis);
        assert_eq!(handler.confidence_threshold, 0.7);
    }
}

