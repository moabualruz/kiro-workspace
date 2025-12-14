#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::workspace::WorkspaceType;

    #[test]
    fn test_boilerplate_impact_assessment_creation() {
        let impact = BoilerplateImpactAssessment::new(
            0.8,
            BoilerplateRiskLevel::Medium,
            0.9,
            0.5,
            5,
            10,
            true,
            true,
        );

        assert_eq!(impact.scope, 0.8);
        assert_eq!(impact.risk, BoilerplateRiskLevel::Medium);
        assert_eq!(impact.benefit, 0.9);
        assert_eq!(impact.affected_projects, 5);
        assert!(impact.requires_migration_guide);
        assert!(impact.maintains_backward_compatibility);
    }

    #[test]
    fn test_boilerplate_impact_assessment_score() {
        let impact = BoilerplateImpactAssessment::new(
            0.9,
            BoilerplateRiskLevel::Low,
            0.95,
            0.2,
            5,
            10,
            false,
            true,
        );
        let score = impact.overall_score();

        assert!(score > 0.5);
        assert!(impact.is_high_impact());
    }

    #[test]
    fn test_boilerplate_improvement_proposal_creation() {
        let impact = BoilerplateImpactAssessment::new(
            0.9,
            BoilerplateRiskLevel::Low,
            0.95,
            0.2,
            5,
            10,
            false,
            true,
        );
        let proposal = BoilerplateImprovementProposal::new(
            "test_boil_imp_1",
            BoilerplateImprovementType::FolderStructure,
            "test_boilerplate",
            "Update boilerplate structure",
            "Improves consistency",
            0.85,
            impact,
            vec!["pattern1".to_string()],
            "Revert to previous version",
        );

        assert_eq!(proposal.id, "test_boil_imp_1");
        assert_eq!(
            proposal.improvement_type,
            BoilerplateImprovementType::FolderStructure
        );
        assert!(proposal.is_high_confidence());
        assert!(proposal.is_recommended());
    }

    #[test]
    fn test_boilerplate_proposal_validator() {
        let impact = BoilerplateImpactAssessment::new(
            0.8,
            BoilerplateRiskLevel::Low,
            0.9,
            0.3,
            5,
            10,
            false,
            true,
        );
        let proposal = BoilerplateImprovementProposal::new(
            "test_boil_imp_1",
            BoilerplateImprovementType::FolderStructure,
            "test_boilerplate",
            "Update boilerplate structure",
            "Improves consistency",
            0.85,
            impact,
            vec!["pattern1".to_string()],
            "Revert to previous version",
        );

        let validation = BoilerplateProposalValidator::validate(&proposal).unwrap();
        assert!(validation.passed());
    }

    #[test]
    fn test_boilerplate_proposal_validator_low_confidence() {
        let impact = BoilerplateImpactAssessment::new(
            0.8,
            BoilerplateRiskLevel::Low,
            0.9,
            0.3,
            5,
            10,
            false,
            true,
        );
        let proposal = BoilerplateImprovementProposal::new(
            "test_boil_imp_1",
            BoilerplateImprovementType::FolderStructure,
            "test_boilerplate",
            "Update boilerplate structure",
            "Improves consistency",
            0.5, // Low confidence for boilerplate
            impact,
            vec!["pattern1".to_string()],
            "Revert to previous version",
        );

        let validation = BoilerplateProposalValidator::validate(&proposal).unwrap();
        assert!(!validation.passed());
        assert!(!validation.issues.is_empty());
    }

    #[test]
    fn test_boilerplate_risk_level_ordering() {
        assert!(BoilerplateRiskLevel::Low < BoilerplateRiskLevel::Medium);
        assert!(BoilerplateRiskLevel::Medium < BoilerplateRiskLevel::High);
        assert!(BoilerplateRiskLevel::High < BoilerplateRiskLevel::Critical);
    }

    #[test]
    fn test_boilerplate_improver_creation() {
        let identity = WorkspaceIdentity::personal("test-workspace");
        let improver = BoilerplateImprover::new(identity);
        // Just verify it creates without error
        assert_eq!(
            improver.workspace_identity.workspace_type,
            WorkspaceType::Personal
        );
    }
}

