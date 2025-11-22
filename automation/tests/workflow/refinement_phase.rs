#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_refinement_result_creation() {
        let domain_logic = DomainLogic::new();
        let refinement = RefinementResult::new(domain_logic)
            .with_confidence(0.85)
            .with_approval_required("Refinement requires approval".to_string());

        assert_eq!(refinement.confidence, 0.85);
        assert!(refinement.requires_approval);
    }

    #[test]
    fn test_validation_results() {
        let mut results = ValidationResults::new();
        results = results.add_passed_rule("naming_convention".to_string());
        results = results.add_passed_rule("entity_structure".to_string());

        assert_eq!(results.passed_rules.len(), 2);
        assert!(results.is_valid());
    }

    #[test]
    fn test_domain_conflict_creation() {
        let conflict = DomainConflict::new(
            ConflictType::NamingConflict,
            "Entity name conflicts with existing entity".to_string(),
        )
        .add_affected_component("User".to_string())
        .with_severity(4);

        assert_eq!(conflict.conflict_type, ConflictType::NamingConflict);
        assert_eq!(conflict.severity, 4);
    }

    #[test]
    fn test_transparency_info() {
        let mut transparency = TransparencyInfo::new();
        transparency = transparency.add_inference(Inference::new(
            "User entity has email attribute".to_string(),
            "Clarification mentioned user email".to_string(),
            0.95,
        ));
        transparency =
            transparency.add_validated_assumption("Database storage is required".to_string());

        assert_eq!(transparency.inferences.len(), 1);
        assert_eq!(transparency.validated_assumptions.len(), 1);
    }

    #[test]
    fn test_refinement_phase_handler() {
        let handler = RefinementPhaseHandler::new()
            .add_workspace_rule(
                "naming_convention".to_string(),
                "Entities must use PascalCase".to_string(),
            )
            .add_architectural_rule(
                "entity_structure".to_string(),
                "Entities must have id attribute".to_string(),
            );

        assert_eq!(handler.phase(), WorkflowPhase::Refinement);
        assert_eq!(handler.workspace_rules.len(), 1);
        assert_eq!(handler.architectural_rules.len(), 1);
    }
}

#[cfg(test)]
mod refinement_tests {
    use super::*;

    #[test]
    fn test_domain_model_refiner() {
        let domain_logic = DomainLogic::new();
        let mut answers = HashMap::new();
        answers.insert("q1".to_string(), "user management".to_string());

        let (refined, refinements) = DomainModelRefiner::refine(domain_logic, &answers);

        assert!(!refined.entities.is_empty());
        assert!(!refinements.is_empty());
    }

    #[test]
    fn test_rule_validator() {
        let mut domain_logic = DomainLogic::new();
        domain_logic = domain_logic.add_entity(
            DomainEntity::new("User".to_string(), "User entity".to_string())
                .add_attribute(EntityAttribute::new(
                    "id".to_string(),
                    "UUID".to_string(),
                    true,
                ))
                .as_aggregate_root(),
        );

        let workspace_rules = HashMap::new();
        let results = RuleValidator::validate(&domain_logic, &workspace_rules);

        assert!(results.is_valid());
    }

    #[test]
    fn test_conflict_detector() {
        let domain_logic = DomainLogic::new();
        let conflicts = ConflictDetector::detect(&domain_logic, None);

        assert!(conflicts.is_empty());
    }

    #[test]
    fn test_confidence_calculator() {
        let validation_results = ValidationResults::new();
        let conflicts = vec![];

        let confidence = ConfidenceCalculator::calculate(0.7, &validation_results, &conflicts, 2);

        assert!(confidence > 0.0 && confidence <= 1.0);
    }
}

