//! Pattern consumption module for handling pattern retrieval, validation, and buffering
//!
//! This module provides functionality for consuming patterns from the Pattern Extraction
//! component, validating them, and buffering them for proposal generation.

use crate::learning::pattern_analyzer::Pattern;
use super::error::ImprovementProposalResult;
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
    fn consume_and_validate(&self, patterns: Vec<Pattern>) -> ImprovementProposalResult<ConsumptionStatistics>;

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
    fn consume_and_validate(&self, patterns: Vec<Pattern>) -> ImprovementProposalResult<ConsumptionStatistics> {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::learning::pattern_analyzer::PatternType;

    #[test]
    fn test_consume_and_validate_valid_patterns() {
        let consumer = DefaultPatternConsumer::new();

        let patterns = vec![Pattern::new(
            PatternType::Naming,
            "camelCase",
            "Use camelCase for variable names",
            0.85,
            vec!["project1".to_string(), "project2".to_string()],
            "let myVariable = 42;",
        )];

        let stats = consumer.consume_and_validate(patterns).unwrap();
        assert_eq!(stats.total_consumed, 1);
        assert_eq!(stats.buffered_count, 1);
        assert_eq!(stats.rejected_count, 0);
    }

    #[test]
    fn test_consume_and_validate_invalid_patterns() {
        let consumer = DefaultPatternConsumer::new();

        // Create a pattern with invalid confidence
        let mut pattern = Pattern::new(
            PatternType::Naming,
            "camelCase",
            "Use camelCase for variable names",
            0.85,
            vec!["project1".to_string()],
            "let myVariable = 42;",
        );
        pattern.confidence = 1.5; // Invalid: > 1.0

        let stats = consumer.consume_and_validate(vec![pattern]).unwrap();
        assert_eq!(stats.total_consumed, 1);
        assert_eq!(stats.buffered_count, 0);
        assert_eq!(stats.rejected_count, 1);
    }

    #[test]
    fn test_get_next_batch() {
        let consumer = DefaultPatternConsumer::new();

        let patterns = vec![
            Pattern::new(
                PatternType::Naming,
                "camelCase",
                "Use camelCase for variable names",
                0.85,
                vec!["project1".to_string()],
                "let myVariable = 42;",
            ),
            Pattern::new(
                PatternType::Naming,
                "snake_case",
                "Use snake_case for constants",
                0.80,
                vec!["project1".to_string()],
                "const MY_CONSTANT = 42;",
            ),
            Pattern::new(
                PatternType::Naming,
                "PascalCase",
                "Use PascalCase for classes",
                0.82,
                vec!["project1".to_string()],
                "class MyClass {}",
            ),
        ];

        consumer.consume_and_validate(patterns).unwrap();

        let batch = consumer.get_next_batch(2).unwrap();
        assert_eq!(batch.len(), 2);

        let stats = consumer.get_statistics().unwrap();
        assert_eq!(stats.processed_count, 2);
        assert_eq!(stats.buffered_count, 1);
    }

    #[test]
    fn test_get_all_buffered() {
        let consumer = DefaultPatternConsumer::new();

        let patterns = vec![
            Pattern::new(
                PatternType::Naming,
                "camelCase",
                "Use camelCase for variable names",
                0.85,
                vec!["project1".to_string()],
                "let myVariable = 42;",
            ),
            Pattern::new(
                PatternType::Naming,
                "snake_case",
                "Use snake_case for constants",
                0.80,
                vec!["project1".to_string()],
                "const MY_CONSTANT = 42;",
            ),
        ];

        consumer.consume_and_validate(patterns).unwrap();

        let buffered = consumer.get_all_buffered().unwrap();
        assert_eq!(buffered.len(), 2);
    }

    #[test]
    fn test_clear_buffer() {
        let consumer = DefaultPatternConsumer::new();

        let patterns = vec![Pattern::new(
            PatternType::Naming,
            "camelCase",
            "Use camelCase for variable names",
            0.85,
            vec!["project1".to_string()],
            "let myVariable = 42;",
        )];

        consumer.consume_and_validate(patterns).unwrap();
        consumer.clear_buffer().unwrap();

        let stats = consumer.get_statistics().unwrap();
        assert_eq!(stats.buffered_count, 0);
    }

    #[test]
    fn test_validate_pattern_with_empty_name() {
        let mut pattern = Pattern::new(
            PatternType::Naming,
            "test",
            "Test pattern",
            0.85,
            vec!["project1".to_string()],
            "example",
        );
        pattern.name = String::new();

        assert!(!DefaultPatternConsumer::validate_pattern(&pattern));
    }

    #[test]
    fn test_validate_pattern_with_no_projects() {
        let mut pattern = Pattern::new(
            PatternType::Naming,
            "test",
            "Test pattern",
            0.85,
            vec!["project1".to_string()],
            "example",
        );
        pattern.projects.clear();

        assert!(!DefaultPatternConsumer::validate_pattern(&pattern));
    }
}
