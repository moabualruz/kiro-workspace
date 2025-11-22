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
    }    pub fn clear(&self) {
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
        use crate::infrastructure::learning::improvement_proposals::ProposalValidator;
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

