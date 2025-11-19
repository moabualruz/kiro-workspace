//! Proposal generation trigger for handling pattern extraction completion events
//!
//! This module provides functionality for triggering batch proposal generation
//! when pattern extraction completes, with error handling and recovery.

use crate::learning::pattern_analyzer::Pattern;
use super::error::ImprovementProposalResult;
use super::models::ImprovementProposal;
use super::pattern_consumption::{PatternConsumer, DefaultPatternConsumer};
use std::sync::Arc;

/// Trigger event for proposal generation
#[derive(Debug, Clone)]
pub enum TriggerEvent {
    /// Pattern extraction completed
    PatternExtractionCompleted {
        /// Patterns extracted
        patterns: Vec<Pattern>,
        /// Number of patterns extracted
        pattern_count: usize,
    },
    /// Manual trigger for proposal generation
    Manual {
        /// Patterns to process
        patterns: Vec<Pattern>,
    },
}

/// Proposal generation trigger statistics
#[derive(Debug, Clone)]
pub struct TriggerStatistics {
    /// Total patterns received
    pub total_patterns: usize,
    /// Patterns meeting confidence threshold
    pub high_confidence_patterns: usize,
    /// Proposals generated
    pub proposals_generated: usize,
    /// Generation errors
    pub generation_errors: usize,
}

/// Proposal generation trigger for handling extraction completion events
pub trait ProposalGenerationTrigger {
    /// Trigger batch proposal generation on pattern extraction completion
    ///
    /// Called when pattern extraction completes to initiate batch proposal generation
    /// for all high-confidence patterns. Handles pattern consumption, filtering, and
    /// proposal generation with error recovery.
    ///
    /// # Arguments
    ///
    /// * `event` - Trigger event containing patterns
    ///
    /// # Returns
    ///
    /// Result containing generated proposals and statistics
    fn trigger_on_extraction_completion(
        &self,
        event: TriggerEvent,
    ) -> ImprovementProposalResult<(Vec<ImprovementProposal>, TriggerStatistics)>;

    /// Get trigger statistics
    ///
    /// Retrieves statistics about trigger events and proposal generation.
    ///
    /// # Returns
    ///
    /// Result containing trigger statistics
    fn get_statistics(&self) -> ImprovementProposalResult<TriggerStatistics>;

    /// Reset trigger statistics
    ///
    /// Clears all accumulated statistics.
    ///
    /// # Returns
    ///
    /// Result indicating success or failure
    fn reset_statistics(&self) -> ImprovementProposalResult<()>;
}

/// Default implementation of ProposalGenerationTrigger
pub struct DefaultProposalGenerationTrigger {
    /// Pattern consumer for handling pattern consumption
    consumer: Arc<dyn PatternConsumer>,
    /// Statistics tracking
    stats: Arc<std::sync::Mutex<TriggerStatistics>>,
}

impl DefaultProposalGenerationTrigger {
    /// Create a new proposal generation trigger
    pub fn new() -> Self {
        Self {
            consumer: Arc::new(DefaultPatternConsumer::new()),
            stats: Arc::new(std::sync::Mutex::new(TriggerStatistics {
                total_patterns: 0,
                high_confidence_patterns: 0,
                proposals_generated: 0,
                generation_errors: 0,
            })),
        }
    }

    /// Create a new trigger with custom pattern consumer
    pub fn with_consumer(consumer: Arc<dyn PatternConsumer>) -> Self {
        Self {
            consumer,
            stats: Arc::new(std::sync::Mutex::new(TriggerStatistics {
                total_patterns: 0,
                high_confidence_patterns: 0,
                proposals_generated: 0,
                generation_errors: 0,
            })),
        }
    }

    /// Filter patterns by confidence and frequency thresholds
    fn filter_high_confidence_patterns(patterns: Vec<Pattern>) -> Vec<Pattern> {
        patterns
            .into_iter()
            .filter(|p| {
                // Pattern must have confidence >= 0.8 and appear in at least 3 projects
                p.confidence >= 0.8 && p.projects.len() >= 3
            })
            .collect()
    }

    /// Generate proposal from pattern
    fn generate_proposal_from_pattern(pattern: &Pattern) -> ImprovementProposalResult<ImprovementProposal> {
        let proposal = ImprovementProposal::new(
            format!("prop-{}", uuid::Uuid::new_v4()),
            pattern.name.clone(),
            format!("Implement pattern: {}", pattern.description),
            pattern.description.clone(),
            format!("workspace/standards/{}", pattern.name.to_lowercase()),
            super::models::ResourceType::Standard,
            pattern.example.clone(),
            format!(
                "Standardize {} across {} projects with {:.1}% confidence",
                pattern.name,
                pattern.projects.len(),
                pattern.confidence * 100.0
            ),
            pattern.confidence,
            pattern.projects.len(),
            "system".to_string(),
        );

        if !proposal.is_complete() {
            return Err(super::error::ImprovementProposalError::generation_failed(
                "Generated proposal is incomplete",
            ));
        }

        Ok(proposal)
    }
}

impl Default for DefaultProposalGenerationTrigger {
    fn default() -> Self {
        Self::new()
    }
}

impl ProposalGenerationTrigger for DefaultProposalGenerationTrigger {
    fn trigger_on_extraction_completion(
        &self,
        event: TriggerEvent,
    ) -> ImprovementProposalResult<(Vec<ImprovementProposal>, TriggerStatistics)> {
        let patterns = match event {
            TriggerEvent::PatternExtractionCompleted { patterns, .. } => patterns,
            TriggerEvent::Manual { patterns } => patterns,
        };

        let total_patterns = patterns.len();

        // Consume and validate patterns
        self.consumer.consume_and_validate(patterns.clone())?;

        // Filter by confidence and frequency thresholds
        let high_confidence = Self::filter_high_confidence_patterns(patterns);
        let high_confidence_count = high_confidence.len();

        // Generate proposals from high-confidence patterns
        let mut proposals = Vec::new();
        let mut generation_errors = 0;

        for pattern in high_confidence {
            match Self::generate_proposal_from_pattern(&pattern) {
                Ok(proposal) => proposals.push(proposal),
                Err(_) => generation_errors += 1,
            }
        }

        // Update statistics
        let mut stats = self.stats.lock().map_err(|e| {
            super::error::ImprovementProposalError::internal(format!(
                "Failed to acquire stats lock: {}",
                e
            ))
        })?;

        stats.total_patterns += total_patterns;
        stats.high_confidence_patterns += high_confidence_count;
        stats.proposals_generated += proposals.len();
        stats.generation_errors += generation_errors;

        let result_stats = stats.clone();

        Ok((proposals, result_stats))
    }

    fn get_statistics(&self) -> ImprovementProposalResult<TriggerStatistics> {
        let stats = self.stats.lock().map_err(|e| {
            super::error::ImprovementProposalError::internal(format!(
                "Failed to acquire stats lock: {}",
                e
            ))
        })?;

        Ok(stats.clone())
    }

    fn reset_statistics(&self) -> ImprovementProposalResult<()> {
        let mut stats = self.stats.lock().map_err(|e| {
            super::error::ImprovementProposalError::internal(format!(
                "Failed to acquire stats lock: {}",
                e
            ))
        })?;

        stats.total_patterns = 0;
        stats.high_confidence_patterns = 0;
        stats.proposals_generated = 0;
        stats.generation_errors = 0;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::learning::pattern_analyzer::PatternType;

    #[test]
    fn test_trigger_on_extraction_completed() {
        let trigger = DefaultProposalGenerationTrigger::new();

        let patterns = vec![Pattern::new(
            PatternType::Naming,
            "camelCase",
            "Use camelCase for variable names",
            0.85,
            vec!["project1".to_string(), "project2".to_string(), "project3".to_string()],
            "let myVariable = 42;",
        )];

        let event = TriggerEvent::PatternExtractionCompleted {
            patterns: patterns.clone(),
            pattern_count: 1,
        };

        let (proposals, stats) = trigger.trigger_on_extraction_completion(event).unwrap();

        assert_eq!(proposals.len(), 1);
        assert_eq!(stats.total_patterns, 1);
        assert_eq!(stats.high_confidence_patterns, 1);
        assert_eq!(stats.proposals_generated, 1);
    }

    #[test]
    fn test_trigger_manual_event() {
        let trigger = DefaultProposalGenerationTrigger::new();

        let patterns = vec![Pattern::new(
            PatternType::Naming,
            "camelCase",
            "Use camelCase for variable names",
            0.85,
            vec!["project1".to_string(), "project2".to_string(), "project3".to_string()],
            "let myVariable = 42;",
        )];

        let event = TriggerEvent::Manual {
            patterns: patterns.clone(),
        };

        let (proposals, _stats) = trigger.trigger_on_extraction_completion(event).unwrap();

        assert_eq!(proposals.len(), 1);
    }

    #[test]
    fn test_filter_low_confidence_patterns() {
        let trigger = DefaultProposalGenerationTrigger::new();

        let patterns = vec![Pattern::new(
            PatternType::Naming,
            "camelCase",
            "Use camelCase for variable names",
            0.5, // Low confidence
            vec!["project1".to_string()], // Only 1 project
            "let myVariable = 42;",
        )];

        let event = TriggerEvent::PatternExtractionCompleted {
            patterns: patterns.clone(),
            pattern_count: 1,
        };

        let (proposals, stats) = trigger.trigger_on_extraction_completion(event).unwrap();

        assert_eq!(proposals.len(), 0);
        assert_eq!(stats.high_confidence_patterns, 0);
    }

    #[test]
    fn test_filter_insufficient_projects() {
        let trigger = DefaultProposalGenerationTrigger::new();

        let patterns = vec![Pattern::new(
            PatternType::Naming,
            "camelCase",
            "Use camelCase for variable names",
            0.85,
            vec!["project1".to_string()], // Only 1 project (need 3+)
            "let myVariable = 42;",
        )];

        let event = TriggerEvent::PatternExtractionCompleted {
            patterns: patterns.clone(),
            pattern_count: 1,
        };

        let (proposals, stats) = trigger.trigger_on_extraction_completion(event).unwrap();

        assert_eq!(proposals.len(), 0);
        assert_eq!(stats.high_confidence_patterns, 0);
    }

    #[test]
    fn test_get_statistics() {
        let trigger = DefaultProposalGenerationTrigger::new();

        let patterns = vec![Pattern::new(
            PatternType::Naming,
            "camelCase",
            "Use camelCase for variable names",
            0.85,
            vec!["project1".to_string(), "project2".to_string(), "project3".to_string()],
            "let myVariable = 42;",
        )];

        let event = TriggerEvent::PatternExtractionCompleted {
            patterns: patterns.clone(),
            pattern_count: 1,
        };

        trigger.trigger_on_extraction_completion(event).unwrap();

        let stats = trigger.get_statistics().unwrap();
        assert_eq!(stats.total_patterns, 1);
        assert_eq!(stats.proposals_generated, 1);
    }

    #[test]
    fn test_reset_statistics() {
        let trigger = DefaultProposalGenerationTrigger::new();

        let patterns = vec![Pattern::new(
            PatternType::Naming,
            "camelCase",
            "Use camelCase for variable names",
            0.85,
            vec!["project1".to_string(), "project2".to_string(), "project3".to_string()],
            "let myVariable = 42;",
        )];

        let event = TriggerEvent::PatternExtractionCompleted {
            patterns: patterns.clone(),
            pattern_count: 1,
        };

        trigger.trigger_on_extraction_completion(event).unwrap();
        trigger.reset_statistics().unwrap();

        let stats = trigger.get_statistics().unwrap();
        assert_eq!(stats.total_patterns, 0);
        assert_eq!(stats.proposals_generated, 0);
    }

    #[test]
    fn test_multiple_patterns() {
        let trigger = DefaultProposalGenerationTrigger::new();

        let patterns = vec![
            Pattern::new(
                PatternType::Naming,
                "camelCase",
                "Use camelCase for variable names",
                0.85,
                vec!["project1".to_string(), "project2".to_string(), "project3".to_string()],
                "let myVariable = 42;",
            ),
            Pattern::new(
                PatternType::Naming,
                "snake_case",
                "Use snake_case for constants",
                0.82,
                vec!["project1".to_string(), "project2".to_string(), "project3".to_string()],
                "const MY_CONSTANT = 42;",
            ),
            Pattern::new(
                PatternType::Naming,
                "PascalCase",
                "Use PascalCase for classes",
                0.5, // Low confidence
                vec!["project1".to_string()],
                "class MyClass {}",
            ),
        ];

        let event = TriggerEvent::PatternExtractionCompleted {
            patterns: patterns.clone(),
            pattern_count: 3,
        };

        let (proposals, stats) = trigger.trigger_on_extraction_completion(event).unwrap();

        assert_eq!(proposals.len(), 2); // Only 2 high-confidence patterns
        assert_eq!(stats.total_patterns, 3);
        assert_eq!(stats.high_confidence_patterns, 2);
    }
}
