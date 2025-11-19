//! Proposal Generation Component for Improvement Proposals
//!
//! This component creates improvement proposals from pattern analysis results,
//! including rationale generation, impact estimation, and proposal storage.

use super::{ImprovementProposal, ImprovementProposalResult, ResourceType, ImprovementProposalError};
use std::collections::HashMap;
use uuid::Uuid;

/// Trait for proposal generation and storage
pub trait ProposalGenerator {
    /// Generate improvement proposal from pattern analysis
    fn generate_proposal(
        &self,
        pattern_id: &str,
        description: &str,
        rationale: &str,
        affected_resource: &str,
        resource_type: ResourceType,
        proposed_changes: &str,
        expected_impact: &str,
        pattern_confidence: f64,
        pattern_frequency: usize,
    ) -> ImprovementProposalResult<ImprovementProposal>;

    /// Store proposal in pending state
    fn store_proposal(
        &self,
        proposal: ImprovementProposal,
    ) -> ImprovementProposalResult<String>;

    /// List all pending proposals
    fn list_pending_proposals(&self) -> ImprovementProposalResult<Vec<ImprovementProposal>>;

    /// Get proposal details by ID
    fn get_proposal_details(&self, proposal_id: &str) -> ImprovementProposalResult<ImprovementProposal>;

    /// Generate human-readable rationale from pattern evidence
    fn generate_rationale(
        &self,
        pattern_id: &str,
        description: &str,
        confidence: f64,
        frequency: usize,
    ) -> String;

    /// Extract evidence from pattern for rationale
    fn extract_evidence(
        &self,
        pattern_id: &str,
        frequency: usize,
        confidence: f64,
    ) -> String;

    /// Format rationale for display
    fn format_rationale(&self, evidence: &str, description: &str) -> String;

    /// Estimate expected impact of applying the improvement
    fn estimate_impact(
        &self,
        frequency: usize,
        confidence: f64,
    ) -> String;

    /// Assess impact severity based on confidence and frequency
    fn assess_impact_severity(
        &self,
        confidence: f64,
        frequency: usize,
    ) -> ImpactSeverity;

    /// Generate impact description
    fn generate_impact_description(
        &self,
        severity: ImpactSeverity,
        frequency: usize,
        confidence: f64,
    ) -> String;
}

/// Impact severity levels
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImpactSeverity {
    /// Low impact (affects few projects or low confidence)
    Low,
    /// Medium impact (moderate frequency and confidence)
    Medium,
    /// High impact (affects many projects with high confidence)
    High,
}

/// Default implementation of ProposalGenerator with in-memory storage
pub struct DefaultProposalGenerator {
    /// In-memory storage for proposals
    proposals: std::sync::Arc<std::sync::Mutex<HashMap<String, ImprovementProposal>>>,
}

impl DefaultProposalGenerator {
    /// Create a new proposal generator
    pub fn new() -> Self {
        Self {
            proposals: std::sync::Arc::new(std::sync::Mutex::new(HashMap::new())),
        }
    }

    /// Get the number of stored proposals
    pub fn proposal_count(&self) -> usize {
        self.proposals.lock().unwrap().len()
    }

    /// Clear all stored proposals (for testing)
    pub fn clear(&self) {
        self.proposals.lock().unwrap().clear();
    }
}

impl Default for DefaultProposalGenerator {
    fn default() -> Self {
        Self::new()
    }
}

impl ProposalGenerator for DefaultProposalGenerator {
    fn generate_proposal(
        &self,
        pattern_id: &str,
        description: &str,
        rationale: &str,
        affected_resource: &str,
        resource_type: ResourceType,
        proposed_changes: &str,
        expected_impact: &str,
        pattern_confidence: f64,
        pattern_frequency: usize,
    ) -> ImprovementProposalResult<ImprovementProposal> {
        // Validate inputs
        if pattern_id.is_empty() {
            return Err(ImprovementProposalError::generation_failed(
                "Pattern ID cannot be empty",
            ));
        }

        if description.is_empty() {
            return Err(ImprovementProposalError::generation_failed(
                "Description cannot be empty",
            ));
        }

        if rationale.is_empty() {
            return Err(ImprovementProposalError::generation_failed(
                "Rationale cannot be empty",
            ));
        }

        if affected_resource.is_empty() {
            return Err(ImprovementProposalError::generation_failed(
                "Affected resource cannot be empty",
            ));
        }

        if proposed_changes.is_empty() {
            return Err(ImprovementProposalError::generation_failed(
                "Proposed changes cannot be empty",
            ));
        }

        if expected_impact.is_empty() {
            return Err(ImprovementProposalError::generation_failed(
                "Expected impact cannot be empty",
            ));
        }

        if pattern_confidence < 0.0 || pattern_confidence > 1.0 {
            return Err(ImprovementProposalError::generation_failed(
                "Pattern confidence must be between 0.0 and 1.0",
            ));
        }

        if pattern_frequency == 0 {
            return Err(ImprovementProposalError::generation_failed(
                "Pattern frequency must be greater than 0",
            ));
        }

        // Create proposal
        let proposal = ImprovementProposal::new(
            Uuid::new_v4().to_string(),
            pattern_id.to_string(),
            description.to_string(),
            rationale.to_string(),
            affected_resource.to_string(),
            resource_type,
            proposed_changes.to_string(),
            expected_impact.to_string(),
            pattern_confidence,
            pattern_frequency,
            "system".to_string(),
        );

        Ok(proposal)
    }

    fn store_proposal(
        &self,
        proposal: ImprovementProposal,
    ) -> ImprovementProposalResult<String> {
        // Validate proposal before storing
        use crate::learning::improvement_proposals::ProposalValidator;
        ProposalValidator::validate_proposal(&proposal)?;

        let proposal_id = proposal.id.clone();

        // Store in memory with error recovery
        let mut proposals = self
            .proposals
            .lock()
            .map_err(|e| {
                ImprovementProposalError::storage_failed(format!(
                    "Failed to acquire lock for proposal storage: {}",
                    e
                ))
            })?;

        // Check if proposal already exists
        if proposals.contains_key(&proposal_id) {
            return Err(ImprovementProposalError::storage_failed(format!(
                "Proposal with ID {} already exists",
                proposal_id
            )));
        }

        proposals.insert(proposal_id.clone(), proposal);

        Ok(proposal_id)
    }

    fn list_pending_proposals(&self) -> ImprovementProposalResult<Vec<ImprovementProposal>> {
        let proposals = self.proposals.lock().unwrap();
        let pending: Vec<ImprovementProposal> = proposals
            .values()
            .filter(|p| p.status == super::ProposalStatus::Pending)
            .cloned()
            .collect();

        Ok(pending)
    }

    fn get_proposal_details(&self, proposal_id: &str) -> ImprovementProposalResult<ImprovementProposal> {
        let proposals = self.proposals.lock().unwrap();
        proposals
            .get(proposal_id)
            .cloned()
            .ok_or_else(|| ImprovementProposalError::proposal_not_found(proposal_id))
    }

    fn generate_rationale(
        &self,
        pattern_id: &str,
        description: &str,
        confidence: f64,
        frequency: usize,
    ) -> String {
        let evidence = self.extract_evidence(pattern_id, frequency, confidence);
        self.format_rationale(&evidence, description)
    }

    fn extract_evidence(
        &self,
        pattern_id: &str,
        frequency: usize,
        confidence: f64,
    ) -> String {
        let confidence_percentage = (confidence * 100.0) as i32;
        format!(
            "Pattern '{}' identified with {}% confidence across {} occurrences",
            pattern_id, confidence_percentage, frequency
        )
    }

    fn format_rationale(&self, evidence: &str, description: &str) -> String {
        format!("{}. {}", evidence, description)
    }

    fn estimate_impact(
        &self,
        frequency: usize,
        confidence: f64,
    ) -> String {
        let severity = self.assess_impact_severity(confidence, frequency);
        self.generate_impact_description(severity, frequency, confidence)
    }

    fn assess_impact_severity(
        &self,
        confidence: f64,
        frequency: usize,
    ) -> ImpactSeverity {
        // High impact: high confidence (>= 0.85) and high frequency (>= 5)
        if confidence >= 0.85 && frequency >= 5 {
            ImpactSeverity::High
        }
        // Low impact: low confidence (< 0.80) or low frequency (< 3)
        else if confidence < 0.80 || frequency < 3 {
            ImpactSeverity::Low
        }
        // Medium impact: everything else
        else {
            ImpactSeverity::Medium
        }
    }

    fn generate_impact_description(
        &self,
        severity: ImpactSeverity,
        frequency: usize,
        confidence: f64,
    ) -> String {
        let confidence_percentage = (confidence * 100.0) as i32;
        let severity_text = match severity {
            ImpactSeverity::High => "significantly improve",
            ImpactSeverity::Medium => "moderately improve",
            ImpactSeverity::Low => "slightly improve",
        };

        format!(
            "Applying this improvement will {} code quality across {} projects with {}% confidence. \
             This change is expected to have a {} impact on future code generation.",
            severity_text,
            frequency,
            confidence_percentage,
            match severity {
                ImpactSeverity::High => "high",
                ImpactSeverity::Medium => "medium",
                ImpactSeverity::Low => "low",
            }
        )
    }
}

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
