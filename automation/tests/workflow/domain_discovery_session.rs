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

