//! Metadata calculation for extracted patterns
//!
//! This module provides functionality to calculate frequency, confidence, and consistency
//! metrics for extracted patterns.

use async_trait::async_trait;
use crate::infrastructure::learning::pattern_extraction::models::ExtractedPattern;
use crate::infrastructure::learning::pattern_extraction::traits::MetadataCalculator;
use anyhow::Result;

/// Default implementation of MetadataCalculator
pub struct DefaultMetadataCalculator;

#[async_trait]
impl MetadataCalculator for DefaultMetadataCalculator {
    /// Calculate frequency of a pattern
    ///
    /// Frequency is the count of times a pattern has been observed.
    /// It includes the current pattern plus all matching patterns in history.
    async fn calculate_frequency(
        &self,
        pattern: &ExtractedPattern,
        history: &[ExtractedPattern],
    ) -> Result<usize> {
        // Count current pattern (1) plus all matching patterns in history
        let matching_count = history
            .iter()
            .filter(|p| self.patterns_match(p, pattern))
            .count();

        Ok(matching_count + 1)
    }

    /// Calculate confidence score for a pattern
    ///
    /// Confidence is based on:
    /// - Frequency: how many times the pattern has been observed
    /// - Consistency: how reliably the pattern appears
    ///
    /// Rules:
    /// - Confidence is in range [0, 1]
    /// - Minimum 5 observations required for confidence ≥ 0.8
    /// - Single observation: confidence = 0.2
    /// - Confidence increases with frequency and consistency
    async fn calculate_confidence(
        &self,
        pattern: &ExtractedPattern,
        history: &[ExtractedPattern],
    ) -> Result<f64> {
        let frequency = self
            .calculate_frequency(pattern, history)
            .await?;

        let consistency = self.calculate_consistency(history).await?;

        // Base confidence on frequency
        let frequency_confidence = match frequency {
            0 => 0.0,
            1 => 0.2,
            2 => 0.4,
            3 => 0.5,
            4 => 0.65,
            5..=9 => 0.8,
            10..=19 => 0.85,
            20..=49 => 0.9,
            50..=99 => 0.95,
            _ => 0.99,
        };

        // Adjust confidence based on consistency
        let adjusted_confidence = frequency_confidence * consistency;

        // Ensure confidence is in valid range [0, 1]
        Ok(adjusted_confidence.max(0.0).min(1.0))
    }

    /// Calculate consistency of a pattern
    ///
    /// Consistency measures how reliably a pattern appears across multiple observations.
    /// It's calculated as the ratio of matching patterns to total patterns in history.
    ///
    /// - All patterns match: consistency = 1.0
    /// - No patterns match: consistency = 0.0
    /// - Partial matches: consistency = matches / total
    async fn calculate_consistency(&self, patterns: &[ExtractedPattern]) -> Result<f64> {
        if patterns.is_empty() {
            return Ok(1.0); // Perfect consistency with no history
        }

        // If we have patterns, check how many are identical
        // For simplicity, we check if all patterns have the same description and type
        let first = &patterns[0];
        let matching = patterns
            .iter()
            .filter(|p| p.pattern_type == first.pattern_type && p.description == first.description)
            .count();

        let consistency = matching as f64 / patterns.len() as f64;
        Ok(consistency)
    }
}

impl DefaultMetadataCalculator {
    /// Check if two patterns match (same type and description)
    fn patterns_match(&self, p1: &ExtractedPattern, p2: &ExtractedPattern) -> bool {
        p1.pattern_type == p2.pattern_type && p1.description == p2.description
    }
}

