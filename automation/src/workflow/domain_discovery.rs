#![allow(clippy::manual_clamp)]

//! Domain Discovery Mode
//!
//! Implements interactive domain discovery sessions for extracting domain models,
//! glossaries, and event definitions from business requirements.
//!
//! Implements Requirements:
//! - Requirement 58: Domain Discovery and Event Storming
//! - Requirement 70: Research-First Implementation
//! - Requirement 29: Business Document Collection

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Error type for domain discovery operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DomainDiscoveryError {
    /// Invalid glossary term
    InvalidTerm(String),
    /// Entity not found
    EntityNotFound(String),
    /// Event not found
    EventNotFound(String),
    /// Relationship validation failed
    InvalidRelationship(String),
    /// Attribute validation failed
    InvalidAttribute(String),
    /// Session error
    SessionError(String),
    /// Parsing error
    ParseError(String),
}

impl std::fmt::Display for DomainDiscoveryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DomainDiscoveryError::InvalidTerm(msg) => write!(f, "Invalid term: {}", msg),
            DomainDiscoveryError::EntityNotFound(name) => write!(f, "Entity not found: {}", name),
            DomainDiscoveryError::EventNotFound(name) => write!(f, "Event not found: {}", name),
            DomainDiscoveryError::InvalidRelationship(msg) => {
                write!(f, "Invalid relationship: {}", msg)
            }
            DomainDiscoveryError::InvalidAttribute(msg) => write!(f, "Invalid attribute: {}", msg),
            DomainDiscoveryError::SessionError(msg) => write!(f, "Session error: {}", msg),
            DomainDiscoveryError::ParseError(msg) => write!(f, "Parse error: {}", msg),
        }
    }
}

impl std::error::Error for DomainDiscoveryError {}

pub type DomainDiscoveryResult<T> = Result<T, DomainDiscoveryError>;

/// A glossary term with definition and relationships
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GlossaryTerm {
    /// Term name
    pub term: String,
    /// Definition of the term
    pub definition: String,
    /// Alternative names for the term
    pub synonyms: Vec<String>,
    /// Related terms
    pub related_terms: Vec<String>,
    /// Examples of usage
    pub examples: Vec<String>,
}

impl GlossaryTerm {
    /// Create a new glossary term
    pub fn new(term: String, definition: String) -> Self {
        GlossaryTerm {
            term,
            definition,
            synonyms: Vec::new(),
            related_terms: Vec::new(),
            examples: Vec::new(),
        }
    }

    /// Add a synonym
    pub fn add_synonym(&mut self, synonym: String) {
        if !self.synonyms.contains(&synonym) {
            self.synonyms.push(synonym);
        }
    }

    /// Add a related term
    pub fn add_related_term(&mut self, term: String) {
        if !self.related_terms.contains(&term) {
            self.related_terms.push(term);
        }
    }

    /// Add an example
    pub fn add_example(&mut self, example: String) {
        self.examples.push(example);
    }
}

/// Entity attribute definition
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EntityAttribute {
    /// Attribute name
    pub name: String,
    /// Attribute type
    pub attribute_type: String,
    /// Whether attribute is required
    pub required: bool,
    /// Attribute description
    pub description: Option<String>,
    /// Default value if any
    pub default_value: Option<String>,
}

impl EntityAttribute {
    /// Create a new entity attribute
    pub fn new(name: String, attribute_type: String, required: bool) -> Self {
        EntityAttribute {
            name,
            attribute_type,
            required,
            description: None,
            default_value: None,
        }
    }

    /// Set description
    pub fn with_description(mut self, description: String) -> Self {
        self.description = Some(description);
        self
    }

    /// Set default value
    pub fn with_default(mut self, default_value: String) -> Self {
        self.default_value = Some(default_value);
        self
    }
}

/// Relationship between entities
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum RelationshipType {
    /// One-to-one relationship
    OneToOne,
    /// One-to-many relationship
    OneToMany,
    /// Many-to-one relationship
    ManyToOne,
    /// Many-to-many relationship
    ManyToMany,
}

impl std::fmt::Display for RelationshipType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RelationshipType::OneToOne => write!(f, "1:1"),
            RelationshipType::OneToMany => write!(f, "1:N"),
            RelationshipType::ManyToOne => write!(f, "N:1"),
            RelationshipType::ManyToMany => write!(f, "N:N"),
        }
    }
}

/// Entity relationship definition
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EntityRelationship {
    /// Target entity name
    pub target_entity: String,
    /// Relationship type
    pub relationship_type: RelationshipType,
    /// Relationship description
    pub description: Option<String>,
}

impl EntityRelationship {
    /// Create a new entity relationship
    pub fn new(target_entity: String, relationship_type: RelationshipType) -> Self {
        EntityRelationship {
            target_entity,
            relationship_type,
            description: None,
        }
    }

    /// Set description
    pub fn with_description(mut self, description: String) -> Self {
        self.description = Some(description);
        self
    }
}

/// Proposed entity from domain discovery
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProposedEntity {
    /// Entity name
    pub name: String,
    /// Entity description
    pub description: String,
    /// Entity attributes
    pub attributes: Vec<EntityAttribute>,
    /// Entity relationships
    pub relationships: Vec<EntityRelationship>,
    /// Confidence score (0.0 to 1.0)
    pub confidence: f64,
}

impl ProposedEntity {
    /// Create a new proposed entity
    pub fn new(name: String, description: String) -> Self {
        ProposedEntity {
            name,
            description,
            attributes: Vec::new(),
            relationships: Vec::new(),
            confidence: 0.8,
        }
    }

    /// Add an attribute
    pub fn add_attribute(&mut self, attribute: EntityAttribute) {
        self.attributes.push(attribute);
    }

    /// Add a relationship
    pub fn add_relationship(&mut self, relationship: EntityRelationship) {
        self.relationships.push(relationship);
    }

    /// Set confidence score
    pub fn set_confidence(&mut self, confidence: f64) {
        self.confidence = confidence.max(0.0).min(1.0);
    }
}

/// Event payload field
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EventPayloadField {
    /// Field name
    pub name: String,
    /// Field type
    pub field_type: String,
    /// Field description
    pub description: Option<String>,
}

impl EventPayloadField {
    /// Create a new event payload field
    pub fn new(name: String, field_type: String) -> Self {
        EventPayloadField {
            name,
            field_type,
            description: None,
        }
    }

    /// Set description
    pub fn with_description(mut self, description: String) -> Self {
        self.description = Some(description);
        self
    }
}

/// Proposed domain event from discovery
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProposedEvent {
    /// Event name (past tense)
    pub name: String,
    /// Event description
    pub description: String,
    /// Aggregate that produces this event
    pub aggregate: String,
    /// Event payload fields
    pub payload: Vec<EventPayloadField>,
    /// What triggers this event
    pub triggers: Vec<String>,
    /// Consequences of this event
    pub consequences: Vec<String>,
    /// Confidence score (0.0 to 1.0)
    pub confidence: f64,
}

impl ProposedEvent {
    /// Create a new proposed event
    pub fn new(name: String, description: String, aggregate: String) -> Self {
        ProposedEvent {
            name,
            description,
            aggregate,
            payload: Vec::new(),
            triggers: Vec::new(),
            consequences: Vec::new(),
            confidence: 0.8,
        }
    }

    /// Add a payload field
    pub fn add_payload_field(&mut self, field: EventPayloadField) {
        self.payload.push(field);
    }

    /// Add a trigger
    pub fn add_trigger(&mut self, trigger: String) {
        self.triggers.push(trigger);
    }

    /// Add a consequence
    pub fn add_consequence(&mut self, consequence: String) {
        self.consequences.push(consequence);
    }

    /// Set confidence score
    pub fn set_confidence(&mut self, confidence: f64) {
        self.confidence = confidence.max(0.0).min(1.0);
    }
}

/// Domain discovery session
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainDiscoverySession {
    /// Session ID
    pub session_id: String,
    /// Project name
    pub project_name: String,
    /// Glossary terms discovered
    pub glossary: HashMap<String, GlossaryTerm>,
    /// Proposed entities
    pub proposed_entities: HashMap<String, ProposedEntity>,
    /// Proposed events
    pub proposed_events: HashMap<String, ProposedEvent>,
    /// Session status
    pub status: SessionStatus,
    /// Session metadata
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Session status
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum SessionStatus {
    /// Session is active
    Active,
    /// Session is paused
    Paused,
    /// Session is completed
    Completed,
    /// Session is cancelled
    Cancelled,
}

impl DomainDiscoverySession {
    /// Create a new domain discovery session
    pub fn new(project_name: String) -> Self {
        DomainDiscoverySession {
            session_id: uuid::Uuid::new_v4().to_string(),
            project_name,
            glossary: HashMap::new(),
            proposed_entities: HashMap::new(),
            proposed_events: HashMap::new(),
            status: SessionStatus::Active,
            metadata: HashMap::new(),
        }
    }

    /// Add a glossary term
    pub fn add_glossary_term(&mut self, term: GlossaryTerm) -> DomainDiscoveryResult<()> {
        if term.term.is_empty() {
            return Err(DomainDiscoveryError::InvalidTerm(
                "Term name cannot be empty".to_string(),
            ));
        }
        self.glossary.insert(term.term.clone(), term);
        Ok(())
    }

    /// Get a glossary term
    pub fn get_glossary_term(&self, term: &str) -> Option<&GlossaryTerm> {
        self.glossary.get(term)
    }

    /// Add a proposed entity
    pub fn add_proposed_entity(&mut self, entity: ProposedEntity) -> DomainDiscoveryResult<()> {
        if entity.name.is_empty() {
            return Err(DomainDiscoveryError::InvalidTerm(
                "Entity name cannot be empty".to_string(),
            ));
        }
        self.proposed_entities.insert(entity.name.clone(), entity);
        Ok(())
    }

    /// Get a proposed entity
    pub fn get_proposed_entity(&self, name: &str) -> Option<&ProposedEntity> {
        self.proposed_entities.get(name)
    }

    /// Add a proposed event
    pub fn add_proposed_event(&mut self, event: ProposedEvent) -> DomainDiscoveryResult<()> {
        if event.name.is_empty() {
            return Err(DomainDiscoveryError::InvalidTerm(
                "Event name cannot be empty".to_string(),
            ));
        }
        self.proposed_events.insert(event.name.clone(), event);
        Ok(())
    }

    /// Get a proposed event
    pub fn get_proposed_event(&self, name: &str) -> Option<&ProposedEvent> {
        self.proposed_events.get(name)
    }

    /// Pause the session
    pub fn pause(&mut self) {
        self.status = SessionStatus::Paused;
    }

    /// Resume the session
    pub fn resume(&mut self) {
        if self.status == SessionStatus::Paused {
            self.status = SessionStatus::Active;
        }
    }

    /// Complete the session
    pub fn complete(&mut self) {
        self.status = SessionStatus::Completed;
    }

    /// Cancel the session
    pub fn cancel(&mut self) {
        self.status = SessionStatus::Cancelled;
    }

    /// Get session summary
    pub fn get_summary(&self) -> SessionSummary {
        SessionSummary {
            session_id: self.session_id.clone(),
            project_name: self.project_name.clone(),
            glossary_terms_count: self.glossary.len(),
            proposed_entities_count: self.proposed_entities.len(),
            proposed_events_count: self.proposed_events.len(),
            status: self.status,
        }
    }
}

/// Session summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionSummary {
    /// Session ID
    pub session_id: String,
    /// Project name
    pub project_name: String,
    /// Number of glossary terms
    pub glossary_terms_count: usize,
    /// Number of proposed entities
    pub proposed_entities_count: usize,
    /// Number of proposed events
    pub proposed_events_count: usize,
    /// Session status
    pub status: SessionStatus,
}

/// Domain discovery question for interactive session
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveryQuestion {
    /// Question ID
    pub question_id: String,
    /// Question text
    pub question: String,
    /// Question type
    pub question_type: QuestionType,
    /// Context for the question
    pub context: HashMap<String, String>,
}

/// Type of discovery question
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum QuestionType {
    /// Glossary term definition
    GlossaryDefinition,
    /// Entity attribute
    EntityAttribute,
    /// Entity relationship
    EntityRelationship,
    /// Event trigger
    EventTrigger,
    /// Event consequence
    EventConsequence,
    /// Validation question
    Validation,
}

impl DiscoveryQuestion {
    /// Create a new discovery question
    pub fn new(question: String, question_type: QuestionType) -> Self {
        DiscoveryQuestion {
            question_id: uuid::Uuid::new_v4().to_string(),
            question,
            question_type,
            context: HashMap::new(),
        }
    }

    /// Add context
    pub fn add_context(&mut self, key: String, value: String) {
        self.context.insert(key, value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_glossary_term_creation() {
        let mut term = GlossaryTerm::new(
            "Order".to_string(),
            "A customer purchase request".to_string(),
        );
        term.add_synonym("Purchase".to_string());
        term.add_related_term("Customer".to_string());
        term.add_example("Customer places an order".to_string());

        assert_eq!(term.term, "Order");
        assert_eq!(term.synonyms.len(), 1);
        assert_eq!(term.related_terms.len(), 1);
        assert_eq!(term.examples.len(), 1);
    }

    #[test]
    fn test_entity_attribute_creation() {
        let attr = EntityAttribute::new("id".to_string(), "UUID".to_string(), true)
            .with_description("Unique identifier".to_string());

        assert_eq!(attr.name, "id");
        assert_eq!(attr.attribute_type, "UUID");
        assert!(attr.required);
        assert_eq!(attr.description, Some("Unique identifier".to_string()));
    }

    #[test]
    fn test_proposed_entity_creation() {
        let mut entity =
            ProposedEntity::new("Order".to_string(), "A customer purchase".to_string());
        entity.add_attribute(EntityAttribute::new(
            "id".to_string(),
            "UUID".to_string(),
            true,
        ));
        entity.add_relationship(EntityRelationship::new(
            "Customer".to_string(),
            RelationshipType::ManyToOne,
        ));

        assert_eq!(entity.name, "Order");
        assert_eq!(entity.attributes.len(), 1);
        assert_eq!(entity.relationships.len(), 1);
    }

    #[test]
    fn test_proposed_event_creation() {
        let mut event = ProposedEvent::new(
            "OrderCreated".to_string(),
            "Triggered when order is created".to_string(),
            "Order".to_string(),
        );
        event.add_payload_field(EventPayloadField::new(
            "order_id".to_string(),
            "UUID".to_string(),
        ));
        event.add_trigger("Customer submits order".to_string());
        event.add_consequence("Order status set to PENDING".to_string());

        assert_eq!(event.name, "OrderCreated");
        assert_eq!(event.payload.len(), 1);
        assert_eq!(event.triggers.len(), 1);
        assert_eq!(event.consequences.len(), 1);
    }

    #[test]
    fn test_domain_discovery_session() {
        let mut session = DomainDiscoverySession::new("test-project".to_string());

        let term = GlossaryTerm::new("Order".to_string(), "A purchase request".to_string());
        session.add_glossary_term(term).unwrap();

        let entity = ProposedEntity::new("Order".to_string(), "Order entity".to_string());
        session.add_proposed_entity(entity).unwrap();

        let event = ProposedEvent::new(
            "OrderCreated".to_string(),
            "Order created".to_string(),
            "Order".to_string(),
        );
        session.add_proposed_event(event).unwrap();

        assert_eq!(session.glossary.len(), 1);
        assert_eq!(session.proposed_entities.len(), 1);
        assert_eq!(session.proposed_events.len(), 1);
        assert_eq!(session.status, SessionStatus::Active);
    }

    #[test]
    fn test_session_status_transitions() {
        let mut session = DomainDiscoverySession::new("test-project".to_string());

        assert_eq!(session.status, SessionStatus::Active);

        session.pause();
        assert_eq!(session.status, SessionStatus::Paused);

        session.resume();
        assert_eq!(session.status, SessionStatus::Active);

        session.complete();
        assert_eq!(session.status, SessionStatus::Completed);
    }

    #[test]
    fn test_session_summary() {
        let mut session = DomainDiscoverySession::new("test-project".to_string());

        let term = GlossaryTerm::new("Order".to_string(), "A purchase request".to_string());
        session.add_glossary_term(term).unwrap();

        let summary = session.get_summary();
        assert_eq!(summary.glossary_terms_count, 1);
        assert_eq!(summary.proposed_entities_count, 0);
        assert_eq!(summary.proposed_events_count, 0);
    }

    #[test]
    fn test_relationship_type_display() {
        assert_eq!(RelationshipType::OneToOne.to_string(), "1:1");
        assert_eq!(RelationshipType::OneToMany.to_string(), "1:N");
        assert_eq!(RelationshipType::ManyToOne.to_string(), "N:1");
        assert_eq!(RelationshipType::ManyToMany.to_string(), "N:N");
    }
}
