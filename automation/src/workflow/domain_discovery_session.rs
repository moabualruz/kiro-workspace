//! Interactive Domain Discovery Session Handler
//!
//! Manages interactive domain discovery sessions with AI-Automation collaboration.
//! Guides developers through glossary extraction, entity discovery, and event discovery.

use super::domain_discovery::*;
use crate::workflow::message_protocol::{ProtocolMessage, MessageType, MessageMetadata, AIPayload};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Domain discovery session handler
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainDiscoverySessionHandler {
    /// Current session
    pub session: DomainDiscoverySession,
    /// Session history
    pub history: Vec<SessionEvent>,
    /// Current phase
    pub current_phase: DiscoveryPhase,
}

/// Discovery phase
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum DiscoveryPhase {
    /// Loading business documents
    LoadingDocuments,
    /// Initial analysis
    InitialAnalysis,
    /// Building glossary
    GlossaryBuilding,
    /// Entity discovery
    EntityDiscovery,
    /// Event discovery
    EventDiscovery,
    /// Finalization
    Finalization,
    /// Completed
    Completed,
}

/// Session event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionEvent {
    /// Event ID
    pub event_id: String,
    /// Event type
    pub event_type: SessionEventType,
    /// Event timestamp
    pub timestamp: chrono::DateTime<chrono::Utc>,
    /// Event details
    pub details: HashMap<String, String>,
}

/// Session event type
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum SessionEventType {
    /// Session started
    SessionStarted,
    /// Document loaded
    DocumentLoaded,
    /// Glossary term added
    GlossaryTermAdded,
    /// Entity proposed
    EntityProposed,
    /// Event proposed
    EventProposed,
    /// Question asked
    QuestionAsked,
    /// Answer provided
    AnswerProvided,
    /// Phase changed
    PhaseChanged,
    /// Session paused
    SessionPaused,
    /// Session resumed
    SessionResumed,
    /// Session completed
    SessionCompleted,
}

impl DomainDiscoverySessionHandler {
    /// Create a new session handler
    pub fn new(project_name: String) -> Self {
        let session = DomainDiscoverySession::new(project_name);
        let mut handler = DomainDiscoverySessionHandler {
            session,
            history: Vec::new(),
            current_phase: DiscoveryPhase::LoadingDocuments,
        };

        // Record session start
        handler.record_event(SessionEventType::SessionStarted, HashMap::new());
        handler
    }

    /// Record a session event
    fn record_event(&mut self, event_type: SessionEventType, details: HashMap<String, String>) {
        let event = SessionEvent {
            event_id: uuid::Uuid::new_v4().to_string(),
            event_type,
            timestamp: chrono::Utc::now(),
            details,
        };
        self.history.push(event);
    }

    /// Move to next phase
    pub fn next_phase(&mut self) -> DomainDiscoveryResult<()> {
        let new_phase = match self.current_phase {
            DiscoveryPhase::LoadingDocuments => DiscoveryPhase::InitialAnalysis,
            DiscoveryPhase::InitialAnalysis => DiscoveryPhase::GlossaryBuilding,
            DiscoveryPhase::GlossaryBuilding => DiscoveryPhase::EntityDiscovery,
            DiscoveryPhase::EntityDiscovery => DiscoveryPhase::EventDiscovery,
            DiscoveryPhase::EventDiscovery => DiscoveryPhase::Finalization,
            DiscoveryPhase::Finalization => DiscoveryPhase::Completed,
            DiscoveryPhase::Completed => {
                return Err(DomainDiscoveryError::SessionError(
                    "Session already completed".to_string(),
                ))
            }
        };

        self.current_phase = new_phase;
        let mut details = HashMap::new();
        details.insert("phase".to_string(), format!("{:?}", new_phase));
        self.record_event(SessionEventType::PhaseChanged, details);
        Ok(())
    }

    /// Add glossary term to session
    pub fn add_glossary_term(&mut self, term: GlossaryTerm) -> DomainDiscoveryResult<()> {
        self.session.add_glossary_term(term.clone())?;

        let mut details = HashMap::new();
        details.insert("term".to_string(), term.term);
        self.record_event(SessionEventType::GlossaryTermAdded, details);
        Ok(())
    }

    /// Add proposed entity to session
    pub fn add_proposed_entity(&mut self, entity: ProposedEntity) -> DomainDiscoveryResult<()> {
        self.session.add_proposed_entity(entity.clone())?;

        let mut details = HashMap::new();
        details.insert("entity".to_string(), entity.name);
        details.insert("confidence".to_string(), entity.confidence.to_string());
        self.record_event(SessionEventType::EntityProposed, details);
        Ok(())
    }

    /// Add proposed event to session
    pub fn add_proposed_event(&mut self, event: ProposedEvent) -> DomainDiscoveryResult<()> {
        self.session.add_proposed_event(event.clone())?;

        let mut details = HashMap::new();
        details.insert("event".to_string(), event.name);
        details.insert("confidence".to_string(), event.confidence.to_string());
        self.record_event(SessionEventType::EventProposed, details);
        Ok(())
    }

    /// Pause the session
    pub fn pause(&mut self) {
        self.session.pause();
        self.record_event(SessionEventType::SessionPaused, HashMap::new());
    }

    /// Resume the session
    pub fn resume(&mut self) {
        self.session.resume();
        self.record_event(SessionEventType::SessionResumed, HashMap::new());
    }

    /// Complete the session
    pub fn complete(&mut self) {
        self.session.complete();
        self.current_phase = DiscoveryPhase::Completed;
        self.record_event(SessionEventType::SessionCompleted, HashMap::new());
    }

    /// Generate AI question for current phase
    pub fn generate_question(&self) -> DomainDiscoveryResult<DiscoveryQuestion> {
        match self.current_phase {
            DiscoveryPhase::LoadingDocuments => {
                Ok(DiscoveryQuestion::new(
                    "What business documents would you like to provide for domain analysis?".to_string(),
                    QuestionType::Validation,
                ))
            }
            DiscoveryPhase::InitialAnalysis => {
                Ok(DiscoveryQuestion::new(
                    "What is the primary business domain for this project?".to_string(),
                    QuestionType::GlossaryDefinition,
                ))
            }
            DiscoveryPhase::GlossaryBuilding => {
                if self.session.glossary.is_empty() {
                    Ok(DiscoveryQuestion::new(
                        "What are the key domain terms we should define?".to_string(),
                        QuestionType::GlossaryDefinition,
                    ))
                } else {
                    Ok(DiscoveryQuestion::new(
                        "Are there any other important domain terms to define?".to_string(),
                        QuestionType::GlossaryDefinition,
                    ))
                }
            }
            DiscoveryPhase::EntityDiscovery => {
                if self.session.proposed_entities.is_empty() {
                    Ok(DiscoveryQuestion::new(
                        "What are the main entities in this domain?".to_string(),
                        QuestionType::EntityAttribute,
                    ))
                } else {
                    Ok(DiscoveryQuestion::new(
                        "What attributes should the next entity have?".to_string(),
                        QuestionType::EntityAttribute,
                    ))
                }
            }
            DiscoveryPhase::EventDiscovery => {
                if self.session.proposed_events.is_empty() {
                    Ok(DiscoveryQuestion::new(
                        "What are the key domain events that occur?".to_string(),
                        QuestionType::EventTrigger,
                    ))
                } else {
                    Ok(DiscoveryQuestion::new(
                        "What other events should we capture?".to_string(),
                        QuestionType::EventTrigger,
                    ))
                }
            }
            DiscoveryPhase::Finalization => {
                Ok(DiscoveryQuestion::new(
                    "Does the discovered domain model look complete and accurate?".to_string(),
                    QuestionType::Validation,
                ))
            }
            DiscoveryPhase::Completed => {
                Err(DomainDiscoveryError::SessionError(
                    "Session is completed".to_string(),
                ))
            }
        }
    }

    /// Get session status
    pub fn get_status(&self) -> SessionStatus {
        self.session.status
    }

    /// Get session summary
    pub fn get_summary(&self) -> SessionSummary {
        self.session.get_summary()
    }

    /// Export session to AI message
    pub fn to_ai_message(&self) -> ProtocolMessage {
        let payload = serde_json::json!({
            "session_id": self.session.session_id,
            "project_name": self.session.project_name,
            "phase": format!("{:?}", self.current_phase),
            "glossary_terms": self.session.glossary.len(),
            "proposed_entities": self.session.proposed_entities.len(),
            "proposed_events": self.session.proposed_events.len(),
            "status": format!("{:?}", self.session.status),
        });

        ProtocolMessage {
            message_type: MessageType::RequestAnalysis,
            phase: crate::workflow::phase::WorkflowPhase::Analysis,
            metadata: MessageMetadata::new(
                "automation".to_string(),
                "ai".to_string(),
            ),
            ai_payload: Some(AIPayload {
                intent: Some(format!("Analyze domain discovery session: {}", self.session.project_name)),
                domain_logic: Some(payload.to_string()),
                requires_approval: false,
                extra: std::collections::HashMap::new(),
                ..Default::default()
            }),
            automation_payload: None,
            constraints: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_session_handler_creation() {
        let handler = DomainDiscoverySessionHandler::new("test-project".to_string());
        assert_eq!(handler.current_phase, DiscoveryPhase::LoadingDocuments);
        assert_eq!(handler.session.status, SessionStatus::Active);
    }

    #[test]
    fn test_phase_transitions() {
        let mut handler = DomainDiscoverySessionHandler::new("test-project".to_string());
        
        assert_eq!(handler.current_phase, DiscoveryPhase::LoadingDocuments);
        handler.next_phase().unwrap();
        assert_eq!(handler.current_phase, DiscoveryPhase::InitialAnalysis);
        handler.next_phase().unwrap();
        assert_eq!(handler.current_phase, DiscoveryPhase::GlossaryBuilding);
    }

    #[test]
    fn test_add_glossary_term() {
        let mut handler = DomainDiscoverySessionHandler::new("test-project".to_string());
        let term = GlossaryTerm::new("Order".to_string(), "A purchase request".to_string());
        
        handler.add_glossary_term(term).unwrap();
        assert_eq!(handler.session.glossary.len(), 1);
        assert_eq!(handler.history.len(), 2); // Session started + term added
    }

    #[test]
    fn test_add_proposed_entity() {
        let mut handler = DomainDiscoverySessionHandler::new("test-project".to_string());
        let entity = ProposedEntity::new("Order".to_string(), "Order entity".to_string());
        
        handler.add_proposed_entity(entity).unwrap();
        assert_eq!(handler.session.proposed_entities.len(), 1);
    }

    #[test]
    fn test_add_proposed_event() {
        let mut handler = DomainDiscoverySessionHandler::new("test-project".to_string());
        let event = ProposedEvent::new(
            "OrderCreated".to_string(),
            "Order created".to_string(),
            "Order".to_string(),
        );
        
        handler.add_proposed_event(event).unwrap();
        assert_eq!(handler.session.proposed_events.len(), 1);
    }

    #[test]
    fn test_pause_resume() {
        let mut handler = DomainDiscoverySessionHandler::new("test-project".to_string());
        
        handler.pause();
        assert_eq!(handler.session.status, SessionStatus::Paused);
        
        handler.resume();
        assert_eq!(handler.session.status, SessionStatus::Active);
    }

    #[test]
    fn test_generate_question() {
        let handler = DomainDiscoverySessionHandler::new("test-project".to_string());
        let question = handler.generate_question().unwrap();
        
        assert!(!question.question.is_empty());
        assert_eq!(question.question_type, QuestionType::Validation);
    }
}
