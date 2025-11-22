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

