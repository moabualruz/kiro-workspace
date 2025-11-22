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

