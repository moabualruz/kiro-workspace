#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_proposal_success() {
        let generator = DefaultProposalGenerator::new();

        let proposal = generator
            .generate_proposal(
                "pattern-1",
                "Add error handling",
                "Pattern shows missing error handling",
                "boilerplates/rust-axum",
                ResourceType::Boilerplate,
                "Add try-catch blocks",
                "Improved error handling",
                0.85,
                5,
            )
            .unwrap();

        assert!(!proposal.id.is_empty());
        assert_eq!(proposal.pattern_id, "pattern-1");
        assert_eq!(proposal.description, "Add error handling");
        assert!(proposal.is_complete());
    }

    #[test]
    fn test_generate_proposal_empty_pattern_id() {
        let generator = DefaultProposalGenerator::new();

        let result = generator.generate_proposal(
            "",
            "Add error handling",
            "Pattern shows missing error handling",
            "boilerplates/rust-axum",
            ResourceType::Boilerplate,
            "Add try-catch blocks",
            "Improved error handling",
            0.85,
            5,
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_generate_proposal_invalid_confidence() {
        let generator = DefaultProposalGenerator::new();

        let result = generator.generate_proposal(
            "pattern-1",
            "Add error handling",
            "Pattern shows missing error handling",
            "boilerplates/rust-axum",
            ResourceType::Boilerplate,
            "Add try-catch blocks",
            "Improved error handling",
            1.5, // Invalid
            5,
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_generate_proposal_zero_frequency() {
        let generator = DefaultProposalGenerator::new();

        let result = generator.generate_proposal(
            "pattern-1",
            "Add error handling",
            "Pattern shows missing error handling",
            "boilerplates/rust-axum",
            ResourceType::Boilerplate,
            "Add try-catch blocks",
            "Improved error handling",
            0.85,
            0, // Invalid
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_store_proposal_success() {
        let generator = DefaultProposalGenerator::new();

        let proposal = generator
            .generate_proposal(
                "pattern-1",
                "Add error handling",
                "Pattern shows missing error handling",
                "boilerplates/rust-axum",
                ResourceType::Boilerplate,
                "Add try-catch blocks",
                "Improved error handling",
                0.85,
                5,
            )
            .unwrap();

        let proposal_id = proposal.id.clone();
        let stored_id = generator.store_proposal(proposal).unwrap();

        assert_eq!(stored_id, proposal_id);
        assert_eq!(generator.proposal_count(), 1);
    }

    #[test]
    fn test_list_pending_proposals() {
        let generator = DefaultProposalGenerator::new();

        // Generate and store multiple proposals
        for i in 1..=3 {
            let proposal = generator
                .generate_proposal(
                    &format!("pattern-{}", i),
                    &format!("Proposal {}", i),
                    "Rationale",
                    "boilerplates/rust-axum",
                    ResourceType::Boilerplate,
                    "Changes",
                    "Impact",
                    0.85,
                    5,
                )
                .unwrap();

            generator.store_proposal(proposal).unwrap();
        }

        let pending = generator.list_pending_proposals().unwrap();

        assert_eq!(pending.len(), 3);
        assert!(pending.iter().all(|p| p.status == super::super::ProposalStatus::Pending));
    }

    #[test]
    fn test_get_proposal_details() {
        let generator = DefaultProposalGenerator::new();

        let proposal = generator
            .generate_proposal(
                "pattern-1",
                "Add error handling",
                "Pattern shows missing error handling",
                "boilerplates/rust-axum",
                ResourceType::Boilerplate,
                "Add try-catch blocks",
                "Improved error handling",
                0.85,
                5,
            )
            .unwrap();

        let proposal_id = proposal.id.clone();
        generator.store_proposal(proposal).unwrap();

        let retrieved = generator.get_proposal_details(&proposal_id).unwrap();

        assert_eq!(retrieved.id, proposal_id);
        assert_eq!(retrieved.pattern_id, "pattern-1");
    }

    #[test]
    fn test_get_proposal_details_not_found() {
        let generator = DefaultProposalGenerator::new();

        let result = generator.get_proposal_details("nonexistent");

        assert!(result.is_err());
    }

    #[test]
    fn test_multiple_proposals_storage() {
        let generator = DefaultProposalGenerator::new();

        // Store multiple proposals
        for i in 1..=5 {
            let proposal = generator
                .generate_proposal(
                    &format!("pattern-{}", i),
                    &format!("Proposal {}", i),
                    "Rationale",
                    "boilerplates/rust-axum",
                    ResourceType::Boilerplate,
                    "Changes",
                    "Impact",
                    0.80 + (i as f64 * 0.01),
                    3 + i,
                )
                .unwrap();

            generator.store_proposal(proposal).unwrap();
        }

        assert_eq!(generator.proposal_count(), 5);

        let pending = generator.list_pending_proposals().unwrap();
        assert_eq!(pending.len(), 5);
    }

    #[test]
    fn test_extract_evidence() {
        let generator = DefaultProposalGenerator::new();

        let evidence = generator.extract_evidence("pattern-1", 5, 0.85);

        assert!(evidence.contains("pattern-1"));
        assert!(evidence.contains("85%"));
        assert!(evidence.contains("5"));
    }

    #[test]
    fn test_format_rationale() {
        let generator = DefaultProposalGenerator::new();

        let evidence = "Pattern 'test' identified with 85% confidence across 5 occurrences";
        let description = "This is a test pattern";

        let rationale = generator.format_rationale(evidence, description);

        assert!(rationale.contains(evidence));
        assert!(rationale.contains(description));
    }

    #[test]
    fn test_generate_rationale() {
        let generator = DefaultProposalGenerator::new();

        let rationale = generator.generate_rationale("pattern-1", "Test description", 0.85, 5);

        assert!(rationale.contains("pattern-1"));
        assert!(rationale.contains("85%"));
        assert!(rationale.contains("5"));
        assert!(rationale.contains("Test description"));
    }

    #[test]
    fn test_generate_rationale_various_confidences() {
        let generator = DefaultProposalGenerator::new();

        let rationale_high = generator.generate_rationale("pattern-1", "Description", 0.95, 10);
        let rationale_medium = generator.generate_rationale("pattern-2", "Description", 0.80, 5);
        let rationale_low = generator.generate_rationale("pattern-3", "Description", 0.50, 3);

        assert!(rationale_high.contains("95%"));
        assert!(rationale_medium.contains("80%"));
        assert!(rationale_low.contains("50%"));
    }

    #[test]
    fn test_assess_impact_severity_high() {
        let generator = DefaultProposalGenerator::new();

        let severity = generator.assess_impact_severity(0.90, 8);

        assert_eq!(severity, ImpactSeverity::High);
    }

    #[test]
    fn test_assess_impact_severity_medium() {
        let generator = DefaultProposalGenerator::new();

        let severity = generator.assess_impact_severity(0.82, 4);

        assert_eq!(severity, ImpactSeverity::Medium);
    }

    #[test]
    fn test_assess_impact_severity_low_confidence() {
        let generator = DefaultProposalGenerator::new();

        let severity = generator.assess_impact_severity(0.70, 5);

        assert_eq!(severity, ImpactSeverity::Low);
    }

    #[test]
    fn test_assess_impact_severity_low_frequency() {
        let generator = DefaultProposalGenerator::new();

        let severity = generator.assess_impact_severity(0.90, 2);

        assert_eq!(severity, ImpactSeverity::Low);
    }

    #[test]
    fn test_generate_impact_description_high() {
        let generator = DefaultProposalGenerator::new();

        let description = generator.generate_impact_description(ImpactSeverity::High, 8, 0.90);

        assert!(description.contains("significantly improve"));
        assert!(description.contains("8 projects"));
        assert!(description.contains("90%"));
        assert!(description.contains("high"));
    }

    #[test]
    fn test_generate_impact_description_medium() {
        let generator = DefaultProposalGenerator::new();

        let description = generator.generate_impact_description(ImpactSeverity::Medium, 4, 0.82);

        assert!(description.contains("moderately improve"));
        assert!(description.contains("4 projects"));
        assert!(description.contains("82%"));
        assert!(description.contains("medium"));
    }

    #[test]
    fn test_generate_impact_description_low() {
        let generator = DefaultProposalGenerator::new();

        let description = generator.generate_impact_description(ImpactSeverity::Low, 2, 0.70);

        assert!(description.contains("slightly improve"));
        assert!(description.contains("2 projects"));
        assert!(description.contains("70%"));
        assert!(description.contains("low"));
    }

    #[test]
    fn test_estimate_impact_high() {
        let generator = DefaultProposalGenerator::new();

        let impact = generator.estimate_impact(8, 0.90);

        assert!(impact.contains("significantly improve"));
        assert!(impact.contains("high"));
    }

    #[test]
    fn test_estimate_impact_medium() {
        let generator = DefaultProposalGenerator::new();

        let impact = generator.estimate_impact(4, 0.82);

        assert!(impact.contains("moderately improve"));
        assert!(impact.contains("medium"));
    }

    #[test]
    fn test_estimate_impact_low() {
        let generator = DefaultProposalGenerator::new();

        let impact = generator.estimate_impact(2, 0.70);

        assert!(impact.contains("slightly improve"));
        assert!(impact.contains("low"));
    }

    #[test]
    fn test_store_proposal_duplicate_id() {
        let generator = DefaultProposalGenerator::new();

        let proposal1 = generator
            .generate_proposal(
                "pattern-1",
                "Add error handling",
                "Pattern shows missing error handling",
                "boilerplates/rust-axum",
                ResourceType::Boilerplate,
                "Add try-catch blocks",
                "Improved error handling",
                0.85,
                5,
            )
            .unwrap();

        // Store first proposal
        let id1 = proposal1.id.clone();
        generator.store_proposal(proposal1).unwrap();

        // Try to store another proposal with same ID
        let mut proposal2 = generator
            .generate_proposal(
                "pattern-2",
                "Add logging",
                "Pattern shows missing logging",
                "boilerplates/rust-axum",
                ResourceType::Boilerplate,
                "Add logging statements",
                "Improved logging",
                0.80,
                4,
            )
            .unwrap();

        // Force same ID for testing
        proposal2.id = id1.clone();

        let result = generator.store_proposal(proposal2);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("already exists"));
    }

    #[test]
    fn test_generate_proposal_all_empty_fields() {
        let generator = DefaultProposalGenerator::new();

        let result = generator.generate_proposal(
            "",
            "",
            "",
            "",
            ResourceType::Boilerplate,
            "",
            "",
            0.85,
            5,
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_generate_proposal_recovery_on_invalid_confidence() {
        let generator = DefaultProposalGenerator::new();

        // Test with confidence > 1.0
        let result = generator.generate_proposal(
            "pattern-1",
            "Add error handling",
            "Pattern shows missing error handling",
            "boilerplates/rust-axum",
            ResourceType::Boilerplate,
            "Add try-catch blocks",
            "Improved error handling",
            1.5,
            5,
        );

        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("confidence must be between"));
    }

    #[test]
    fn test_generate_proposal_recovery_on_zero_frequency() {
        let generator = DefaultProposalGenerator::new();

        let result = generator.generate_proposal(
            "pattern-1",
            "Add error handling",
            "Pattern shows missing error handling",
            "boilerplates/rust-axum",
            ResourceType::Boilerplate,
            "Add try-catch blocks",
            "Improved error handling",
            0.85,
            0,
        );

        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("frequency must be greater than 0"));
    }
}

