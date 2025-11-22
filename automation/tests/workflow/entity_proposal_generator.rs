#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generator_creation() {
        let generator = EntityProposalGenerator::new();
        assert_eq!(generator.entities.len(), 0);
        assert_eq!(generator.relationships.len(), 0);
    }

    #[test]
    fn test_propose_entity() {
        let mut generator = EntityProposalGenerator::new();
        let entity = ProposedEntity::new("Order".to_string(), "Order entity".to_string());

        generator.propose_entity(entity).unwrap();
        assert_eq!(generator.entities.len(), 1);
        assert_eq!(generator.statistics.entities_proposed, 1);
    }

    #[test]
    fn test_add_attribute() {
        let mut generator = EntityProposalGenerator::new();
        let entity = ProposedEntity::new("Order".to_string(), "Order entity".to_string());
        generator.propose_entity(entity).unwrap();

        let attr = EntityAttribute::new("id".to_string(), "UUID".to_string(), true);
        generator.add_attribute("Order", attr).unwrap();

        let updated = generator.get_entity("Order").unwrap();
        assert_eq!(updated.attributes.len(), 1);
    }

    #[test]
    fn test_add_relationship() {
        let mut generator = EntityProposalGenerator::new();
        let order = ProposedEntity::new("Order".to_string(), "Order entity".to_string());
        let customer = ProposedEntity::new("Customer".to_string(), "Customer entity".to_string());

        generator.propose_entity(order).unwrap();
        generator.propose_entity(customer).unwrap();

        let rel = EntityRelationship::new("Customer".to_string(), RelationshipType::ManyToOne);
        generator.add_relationship("Order", rel).unwrap();

        assert_eq!(generator.relationships.len(), 1);
        assert_eq!(generator.statistics.relationships_identified, 1);
    }

    #[test]
    fn test_validate_relationships() {
        let mut generator = EntityProposalGenerator::new();
        let entity = ProposedEntity::new("Order".to_string(), "Order entity".to_string());
        generator.propose_entity(entity).unwrap();

        let rel =
            EntityRelationship::new("UndefinedEntity".to_string(), RelationshipType::ManyToOne);
        generator.add_relationship("Order", rel).unwrap();

        let issues = generator.validate_relationships();
        assert_eq!(issues.len(), 1);
        assert_eq!(
            issues[0].issue_type,
            RelationshipIssueType::TargetEntityNotFound
        );
    }

    #[test]
    fn test_to_markdown() {
        let mut generator = EntityProposalGenerator::new();
        let mut entity = ProposedEntity::new("Order".to_string(), "Order entity".to_string());
        entity.add_attribute(EntityAttribute::new(
            "id".to_string(),
            "UUID".to_string(),
            true,
        ));

        generator.propose_entity(entity).unwrap();

        let markdown = generator.to_markdown();
        assert!(markdown.contains("# Proposed Entities"));
        assert!(markdown.contains("## Order"));
        assert!(markdown.contains("### Attributes"));
    }

    #[test]
    fn test_generate_summary() {
        let mut generator = EntityProposalGenerator::new();
        let entity = ProposedEntity::new("Order".to_string(), "Order entity".to_string());
        generator.propose_entity(entity).unwrap();

        let summary = generator.generate_summary();
        assert_eq!(summary.total_entities, 1);
    }
}

