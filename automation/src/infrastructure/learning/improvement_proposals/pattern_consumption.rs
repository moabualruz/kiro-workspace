//! Pattern consumption module for handling pattern retrieval, validation, and buffering
//!
//! This module provides functionality for consuming patterns from the Pattern Extraction
//! component, validating them, and buffering them for proposal generation.

use super::error::ImprovementProposalResult;
use crate::infrastructure::learning::pattern_analyzer::Pattern;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

/// Pattern consumption statistics
#[derive(Debug, Clone)]
pub struct ConsumptionStatistics {
    /// Total patterns consumed
    pub total_consumed: usize,
    /// Patterns currently in buffer
    pub buffered_count: usize,
    /// Patterns rejected due to validation
    pub rejected_count: usize,
    /// Patterns processed for proposal generation
    pub processed_count: usize,
}

/// Pattern consumer for handling pattern retrieval and validation
pub trait PatternConsumer {
    /// Consume and validate patterns from extraction
    ///
    /// Retrieves patterns from the Pattern Extraction component, validates them,
    /// and buffers them for proposal generation.
    ///
    /// # Arguments
    ///
    /// * `patterns` - Vector of extracted patterns to consume
    ///
    /// # Returns
    ///
    /// Result containing consumption statistics
    fn consume_and_validate(
        &self,
        patterns: Vec<Pattern>,
    ) -> ImprovementProposalResult<ConsumptionStatistics>;

    /// Get next batch of patterns for processing
    ///
    /// Retrieves the next batch of buffered patterns ready for proposal generation.
    ///
    /// # Arguments
    ///
    /// * `batch_size` - Maximum number of patterns to retrieve
    ///
    /// # Returns
    ///
    /// Result containing the batch of patterns
    fn get_next_batch(&self, batch_size: usize) -> ImprovementProposalResult<Vec<Pattern>>;

    /// Get all buffered patterns
    ///
    /// Retrieves all patterns currently in the buffer.
    ///
    /// # Returns
    ///
    /// Result containing all buffered patterns
    fn get_all_buffered(&self) -> ImprovementProposalResult<Vec<Pattern>>;

    /// Get consumption statistics
    ///
    /// Retrieves statistics about pattern consumption.
    ///
    /// # Returns
    ///
    /// Result containing consumption statistics
    fn get_statistics(&self) -> ImprovementProposalResult<ConsumptionStatistics>;

    /// Clear the pattern buffer
    ///
    /// Removes all buffered patterns.
    ///
    /// # Returns
    ///
    /// Result indicating success or failure
    fn clear_buffer(&self) -> ImprovementProposalResult<()>;
}

/// Default implementation of PatternConsumer
pub struct DefaultPatternConsumer {
    /// Buffer for storing validated patterns
    buffer: Arc<Mutex<VecDeque<Pattern>>>,
    /// Statistics tracking
    stats: Arc<Mutex<ConsumptionStatistics>>,
}

impl DefaultPatternConsumer {
    /// Create a new pattern consumer
    pub fn new() -> Self {
        Self {
            buffer: Arc::new(Mutex::new(VecDeque::new())),
            stats: Arc::new(Mutex::new(ConsumptionStatistics {
                total_consumed: 0,
                buffered_count: 0,
                rejected_count: 0,
                processed_count: 0,
            })),
        }
    }

    /// Validate a single pattern
    fn validate_pattern(pattern: &Pattern) -> bool {
        // Pattern must have:
        // 1. Valid confidence score (0.0 to 1.0)
        // 2. Non-empty name
        // 3. Non-empty description
        // 4. At least one project
        // 5. Non-empty example

        pattern.confidence >= 0.0
            && pattern.confidence <= 1.0
            && !pattern.name.is_empty()
            && !pattern.description.is_empty()
            && !pattern.projects.is_empty()
            && !pattern.example.is_empty()
    }
}

impl Default for DefaultPatternConsumer {
    fn default() -> Self {
        Self::new()
    }
}

impl PatternConsumer for DefaultPatternConsumer {
    fn consume_and_validate(
        &self,
        patterns: Vec<Pattern>,
    ) -> ImprovementProposalResult<ConsumptionStatistics> {
        let mut buffer = self.buffer.lock().map_err(|e| {
            super::error::ImprovementProposalError::internal(format!(
                "Failed to acquire buffer lock: {}",
                e
            ))
        })?;

        let mut stats = self.stats.lock().map_err(|e| {
            super::error::ImprovementProposalError::internal(format!(
                "Failed to acquire stats lock: {}",
                e
            ))
        })?;

        let mut valid_count = 0;
        let mut rejected_count = 0;

        for pattern in patterns {
            if Self::validate_pattern(&pattern) {
                buffer.push_back(pattern);
                valid_count += 1;
            } else {
                rejected_count += 1;
            }
        }

        stats.total_consumed += valid_count + rejected_count;
        stats.buffered_count = buffer.len();
        stats.rejected_count += rejected_count;

        Ok(stats.clone())
    }

    fn get_next_batch(&self, batch_size: usize) -> ImprovementProposalResult<Vec<Pattern>> {
        let mut buffer = self.buffer.lock().map_err(|e| {
            super::error::ImprovementProposalError::internal(format!(
                "Failed to acquire buffer lock: {}",
                e
            ))
        })?;

        let mut batch = Vec::new();
        for _ in 0..batch_size {
            if let Some(pattern) = buffer.pop_front() {
                batch.push(pattern);
            } else {
                break;
            }
        }

        // Update statistics
        let mut stats = self.stats.lock().map_err(|e| {
            super::error::ImprovementProposalError::internal(format!(
                "Failed to acquire stats lock: {}",
                e
            ))
        })?;

        stats.processed_count += batch.len();
        stats.buffered_count = buffer.len();

        Ok(batch)
    }

    fn get_all_buffered(&self) -> ImprovementProposalResult<Vec<Pattern>> {
        let buffer = self.buffer.lock().map_err(|e| {
            super::error::ImprovementProposalError::internal(format!(
                "Failed to acquire buffer lock: {}",
                e
            ))
        })?;

        Ok(buffer.iter().cloned().collect())
    }

    fn get_statistics(&self) -> ImprovementProposalResult<ConsumptionStatistics> {
        let stats = self.stats.lock().map_err(|e| {
            super::error::ImprovementProposalError::internal(format!(
                "Failed to acquire stats lock: {}",
                e
            ))
        })?;

        Ok(stats.clone())
    }

    fn clear_buffer(&self) -> ImprovementProposalResult<()> {
        let mut buffer = self.buffer.lock().map_err(|e| {
            super::error::ImprovementProposalError::internal(format!(
                "Failed to acquire buffer lock: {}",
                e
            ))
        })?;

        buffer.clear();

        let mut stats = self.stats.lock().map_err(|e| {
            super::error::ImprovementProposalError::internal(format!(
                "Failed to acquire stats lock: {}",
                e
            ))
        })?;

        stats.buffered_count = 0;

        Ok(())
    }
}
