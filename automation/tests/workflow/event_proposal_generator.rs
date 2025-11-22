#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generator_creation() {
        let generator = EventProposalGenerator::new();
        assert_eq!(generator.events.len(), 0);
        assert_eq!(generator.dependencies.len(), 0);
    }

    #[test]
    fn test_propose_event() {
        let mut generator = EventProposalGenerator::new();
        let event = ProposedEvent::new(
            "OrderCreated".to_string(),
            "Order created".to_string(),
            "Order".to_string(),
        );

        generator.propose_event(event).unwrap();
        assert_eq!(generator.events.len(), 1);
        assert_eq!(generator.statistics.events_proposed, 1);
    }

    #[test]
    fn test_add_payload_field() {
        let mut generator = EventProposalGenerator::new();
        let event = ProposedEvent::new(
            "OrderCreated".to_string(),
            "Order created".to_string(),
            "Order".to_string(),
        );
        generator.propose_event(event).unwrap();

        let field = EventPayloadField::new("order_id".to_string(), "UUID".to_string());
        generator.add_payload_field("OrderCreated", field).unwrap();

        let updated = generator.get_event("OrderCreated").unwrap();
        assert_eq!(updated.payload.len(), 1);
    }

    #[test]
    fn test_add_trigger() {
        let mut generator = EventProposalGenerator::new();
        let event = ProposedEvent::new(
            "OrderCreated".to_string(),
            "Order created".to_string(),
            "Order".to_string(),
        );
        generator.propose_event(event).unwrap();

        generator
            .add_trigger("OrderCreated", "Customer submits order".to_string())
            .unwrap();

        let updated = generator.get_event("OrderCreated").unwrap();
        assert_eq!(updated.triggers.len(), 1);
    }

    #[test]
    fn test_add_consequence() {
        let mut generator = EventProposalGenerator::new();
        let event = ProposedEvent::new(
            "OrderCreated".to_string(),
            "Order created".to_string(),
            "Order".to_string(),
        );
        generator.propose_event(event).unwrap();

        generator
            .add_consequence("OrderCreated", "Order status set to PENDING".to_string())
            .unwrap();

        let updated = generator.get_event("OrderCreated").unwrap();
        assert_eq!(updated.consequences.len(), 1);
    }

    #[test]
    fn test_add_dependency() {
        let mut generator = EventProposalGenerator::new();
        let event1 = ProposedEvent::new(
            "OrderCreated".to_string(),
            "Order created".to_string(),
            "Order".to_string(),
        );
        let event2 = ProposedEvent::new(
            "PaymentProcessed".to_string(),
            "Payment processed".to_string(),
            "Payment".to_string(),
        );

        generator.propose_event(event1).unwrap();
        generator.propose_event(event2).unwrap();

        generator
            .add_dependency(
                "OrderCreated".to_string(),
                "PaymentProcessed".to_string(),
                DependencyType::TriggeredBy,
            )
            .unwrap();

        assert_eq!(generator.dependencies.len(), 1);
    }

    #[test]
    fn test_to_markdown() {
        let mut generator = EventProposalGenerator::new();
        let mut event = ProposedEvent::new(
            "OrderCreated".to_string(),
            "Order created".to_string(),
            "Order".to_string(),
        );
        event.add_payload_field(EventPayloadField::new(
            "order_id".to_string(),
            "UUID".to_string(),
        ));

        generator.propose_event(event).unwrap();

        let markdown = generator.to_markdown();
        assert!(markdown.contains("# Proposed Events"));
        assert!(markdown.contains("## OrderCreated"));
        assert!(markdown.contains("### Payload"));
    }

    #[test]
    fn test_generate_summary() {
        let mut generator = EventProposalGenerator::new();
        let event = ProposedEvent::new(
            "OrderCreated".to_string(),
            "Order created".to_string(),
            "Order".to_string(),
        );
        generator.propose_event(event).unwrap();

        let summary = generator.generate_summary();
        assert_eq!(summary.total_events, 1);
    }
}

