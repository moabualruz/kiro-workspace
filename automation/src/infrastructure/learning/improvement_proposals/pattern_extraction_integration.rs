//! Integration layer with Pattern Extraction component (M3-1)
//!
//! This module provides the integration interface between the Improvement Proposals feature
//! and the Pattern Extraction component. It defines the contract for consuming extracted
//! patterns and triggering proposal generation.

use crate::infrastructure::learning::pattern_analyzer::Pattern;
use super::error::ImprovementProposalResult;
use super::models::ImprovementProposal;

/// Integration contract with Pattern Extraction component
///
/// This trait defines the interface for consuming patterns from the Pattern Extraction
/// component (M3-1) and triggering proposal generation based on those patterns.
pub trait PatternExtractionIntegration {
    /// Consume patterns from Pattern Extraction component
    ///
    /// Retrieves extracted patterns from the Pattern Extraction component and prepares
    /// them for proposal generation. This method handles pattern validation and buffering.
    ///
    /// # Arguments
    ///
    /// * `patterns` - Vector of extracted patterns from Pattern Extraction
    ///
    /// # Returns
    ///
    /// Result containing the number of patterns consumed, or an error if consumption fails
    fn consume_patterns(&self, patterns: Vec<Pattern>) -> ImprovementProposalResult<usize>;

    /// Trigger proposal generation on pattern extraction completion
    ///
    /// Called when pattern extraction completes to initiate batch proposal generation
    /// for all high-confidence patterns. This method orchestrates the full workflow
    /// from pattern analysis through proposal generation.
    ///
    /// # Arguments
    ///
    /// * `patterns` - Vector of extracted patterns to process
    ///
    /// # Returns
    ///
    /// Result containing the generated proposals, or an error if generation fails
    fn trigger_proposal_generation(
        &self,
        patterns: Vec<Pattern>,
    ) -> ImprovementProposalResult<Vec<ImprovementProposal>>;

    /// Get buffered patterns waiting for processing
    ///
    /// Retrieves patterns that have been consumed but not yet processed for proposal
    /// generation. Useful for monitoring and debugging the integration.
    ///
    /// # Returns
    ///
    /// Result containing the buffered patterns
    fn get_buffered_patterns(&self) -> ImprovementProposalResult<Vec<Pattern>>;

    /// Clear the pattern buffer
    ///
    /// Removes all buffered patterns. Useful for resetting state or after successful
    /// proposal generation.
    ///
    /// # Returns
    ///
    /// Result indicating success or failure
    fn clear_pattern_buffer(&self) -> ImprovementProposalResult<()>;
}

/// Default implementation of PatternExtractionIntegration
///
/// This implementation provides the standard integration behavior for consuming
/// patterns and triggering proposal generation.
pub struct DefaultPatternExtractionIntegration {
    /// Buffer for storing consumed patterns
    pattern_buffer: std::sync::Arc<std::sync::Mutex<Vec<Pattern>>>,
}

impl DefaultPatternExtractionIntegration {
    /// Create a new integration instance
    pub fn new() -> Self {
        Self {
            pattern_buffer: std::sync::Arc::new(std::sync::Mutex::new(Vec::new())),
        }
    }
}

impl Default for DefaultPatternExtractionIntegration {
    fn default() -> Self {
        Self::new()
    }
}

impl PatternExtractionIntegration for DefaultPatternExtractionIntegration {
    fn consume_patterns(&self, patterns: Vec<Pattern>) -> ImprovementProposalResult<usize> {
        // Validate patterns
        let valid_patterns: Vec<Pattern> = patterns
            .into_iter()
            .filter(|p| {
                // Only consume patterns with valid confidence and frequency
                p.confidence >= 0.0 && p.confidence <= 1.0 && !p.projects.is_empty()
            })
            .collect();

        let count = valid_patterns.len();

        // Buffer the patterns
        let mut buffer = self.pattern_buffer.lock().map_err(|e| {
            super::error::ImprovementProposalError::internal(format!(
                "Failed to acquire pattern buffer lock: {}",
                e
            ))
        })?;

        buffer.extend(valid_patterns);

        Ok(count)
    }

    fn trigger_proposal_generation(
        &self,
        patterns: Vec<Pattern>,
    ) -> ImprovementProposalResult<Vec<ImprovementProposal>> {
        // First consume the patterns
        self.consume_patterns(patterns.clone())?;

        // Filter patterns by confidence and frequency thresholds
        let high_confidence_patterns: Vec<Pattern> = patterns
            .into_iter()
            .filter(|p| p.confidence >= 0.8 && p.projects.len() >= 3)
            .collect();

        if high_confidence_patterns.is_empty() {
            return Ok(Vec::new());
        }

        // Generate proposals from high-confidence patterns
        let mut proposals = Vec::new();

        for pattern in high_confidence_patterns {
            // Create a proposal from the pattern
            let proposal = ImprovementProposal::new(
                format!("prop-{}", uuid::Uuid::new_v4()),
                pattern.name.clone(),
                format!("Implement pattern: {}", pattern.description),
                pattern.description.clone(),
                format!("workspace/standards/{}", pattern.name.to_lowercase()),
                super::models::ResourceType::Standard,
                pattern.example.clone(),
                format!(
                    "Standardize {} across {} projects",
                    pattern.name,
                    pattern.projects.len()
                ),
                pattern.confidence,
                pattern.projects.len(),
                "system".to_string(),
            );

            proposals.push(proposal);
        }

        Ok(proposals)
    }

    fn get_buffered_patterns(&self) -> ImprovementProposalResult<Vec<Pattern>> {
        let buffer = self.pattern_buffer.lock().map_err(|e| {
            super::error::ImprovementProposalError::internal(format!(
                "Failed to acquire pattern buffer lock: {}",
                e
            ))
        })?;

        Ok(buffer.clone())
    }

    fn clear_pattern_buffer(&self) -> ImprovementProposalResult<()> {
        let mut buffer = self.pattern_buffer.lock().map_err(|e| {
            super::error::ImprovementProposalError::internal(format!(
                "Failed to acquire pattern buffer lock: {}",
                e
            ))
        })?;

        buffer.clear();
        Ok(())
    }
}

