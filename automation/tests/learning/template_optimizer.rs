#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_impact_assessment_creation() {
        let impact = ImpactAssessment::new(0.8, RiskLevel::Low, 0.9, 0.3, 5, 10);

        assert_eq!(impact.scope, 0.8);
        assert_eq!(impact.risk, RiskLevel::Low);
        assert_eq!(impact.benefit, 0.9);
        assert_eq!(impact.affected_projects, 5);
    }

    #[test]
    fn test_impact_assessment_score() {
        let impact = ImpactAssessment::new(0.9, RiskLevel::Low, 0.95, 0.2, 5, 10);
        let score = impact.overall_score();

        assert!(score > 0.5);
        assert!(impact.is_high_impact());
    }

    #[test]
    fn test_improvement_proposal_creation() {
        let impact = ImpactAssessment::new(0.9, RiskLevel::Low, 0.95, 0.2, 5, 10);
        let proposal = ImprovementProposal::new(
            "test_imp_1",
            ImprovementType::Template,
            "test_template",
            "Update template",
            "Improves consistency",
            0.85,
            impact,
            vec!["pattern1".to_string()],
            "Revert to previous version",
        );

        assert_eq!(proposal.id, "test_imp_1");
        assert_eq!(proposal.improvement_type, ImprovementType::Template);
        assert!(proposal.is_high_confidence());
        assert!(proposal.is_recommended());
    }

    #[test]
    fn test_proposal_validator() {
        let impact = ImpactAssessment::new(0.8, RiskLevel::Low, 0.9, 0.3, 5, 10);
        let proposal = ImprovementProposal::new(
            "test_imp_1",
            ImprovementType::Template,
            "test_template",
            "Update template",
            "Improves consistency",
            0.85,
            impact,
            vec!["pattern1".to_string()],
            "Revert to previous version",
        );

        let validation = ProposalValidator::validate(&proposal).unwrap();
        assert!(validation.passed());
    }

    #[test]
    fn test_proposal_validator_low_confidence() {
        let impact = ImpactAssessment::new(0.8, RiskLevel::Low, 0.9, 0.3, 5, 10);
        let proposal = ImprovementProposal::new(
            "test_imp_1",
            ImprovementType::Template,
            "test_template",
            "Update template",
            "Improves consistency",
            0.4, // Low confidence
            impact,
            vec!["pattern1".to_string()],
            "Revert to previous version",
        );

        let validation = ProposalValidator::validate(&proposal).unwrap();
        assert!(!validation.passed());
        assert!(!validation.issues.is_empty());
    }

    #[test]
    fn test_risk_level_ordering() {
        assert!(RiskLevel::Low < RiskLevel::Medium);
        assert!(RiskLevel::Medium < RiskLevel::High);
    }
}

