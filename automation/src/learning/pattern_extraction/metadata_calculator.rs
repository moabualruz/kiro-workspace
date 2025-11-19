//! Metadata calculation for extracted patterns
//!
//! This module provides functionality to calculate frequency, confidence, and consistency
//! metrics for extracted patterns.

use async_trait::async_trait;
use crate::learning::pattern_extraction::models::ExtractedPattern;
use crate::learning::pattern_extraction::traits::MetadataCalculator;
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

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use crate::learning::pattern_extraction::models::{PatternType, CodeLocation};

    fn create_test_pattern(id: &str, description: &str) -> ExtractedPattern {
        ExtractedPattern {
            id: id.to_string(),
            pattern_type: PatternType::Naming,
            description: description.to_string(),
            source_file: "test.rs".to_string(),
            source_location: CodeLocation {
                line: 1,
                column: 1,
                end_line: 1,
                end_column: 10,
            },
            frequency: 1,
            confidence: 0.0,
            metadata: serde_json::json!({}),
            extracted_at: Utc::now(),
            language: "rust".to_string(),
        }
    }

    #[tokio::test]
    async fn test_frequency_calculation_single_pattern() {
        let calculator = DefaultMetadataCalculator;
        let pattern = create_test_pattern("p1", "PascalCase");
        let history = vec![];

        let frequency = calculator.calculate_frequency(&pattern, &history).await.unwrap();
        assert_eq!(frequency, 1);
    }

    #[tokio::test]
    async fn test_frequency_calculation_with_matching_history() {
        let calculator = DefaultMetadataCalculator;
        let pattern = create_test_pattern("p1", "PascalCase");
        let history = vec![
            create_test_pattern("p2", "PascalCase"),
            create_test_pattern("p3", "PascalCase"),
            create_test_pattern("p4", "camelCase"),
        ];

        let frequency = calculator.calculate_frequency(&pattern, &history).await.unwrap();
        // Should count: current pattern (1) + 2 matching in history = 3
        assert_eq!(frequency, 3);
    }

    #[tokio::test]
    async fn test_frequency_calculation_no_matching_history() {
        let calculator = DefaultMetadataCalculator;
        let pattern = create_test_pattern("p1", "PascalCase");
        let history = vec![
            create_test_pattern("p2", "camelCase"),
            create_test_pattern("p3", "snake_case"),
        ];

        let frequency = calculator.calculate_frequency(&pattern, &history).await.unwrap();
        // Should count only current pattern = 1
        assert_eq!(frequency, 1);
    }

    #[tokio::test]
    async fn test_confidence_single_observation() {
        let calculator = DefaultMetadataCalculator;
        let pattern = create_test_pattern("p1", "PascalCase");
        let history = vec![];

        let confidence = calculator.calculate_confidence(&pattern, &history).await.unwrap();
        // Single observation should have confidence = 0.2
        assert!(confidence >= 0.19 && confidence <= 0.21);
    }

    #[tokio::test]
    async fn test_confidence_five_observations() {
        let calculator = DefaultMetadataCalculator;
        let pattern = create_test_pattern("p1", "PascalCase");
        let history = vec![
            create_test_pattern("p2", "PascalCase"),
            create_test_pattern("p3", "PascalCase"),
            create_test_pattern("p4", "PascalCase"),
            create_test_pattern("p5", "PascalCase"),
        ];

        let confidence = calculator.calculate_confidence(&pattern, &history).await.unwrap();
        // Five observations should have confidence >= 0.8
        assert!(confidence >= 0.8);
    }

    #[tokio::test]
    async fn test_confidence_range() {
        let calculator = DefaultMetadataCalculator;
        let pattern = create_test_pattern("p1", "PascalCase");

        // Test with empty history
        let confidence = calculator.calculate_confidence(&pattern, &vec![]).await.unwrap();
        assert!(confidence >= 0.0 && confidence <= 1.0);

        // Test with many observations
        let history: Vec<_> = (0..100)
            .map(|i| create_test_pattern(&format!("p{}", i), "PascalCase"))
            .collect();
        let confidence = calculator.calculate_confidence(&pattern, &history).await.unwrap();
        assert!(confidence >= 0.0 && confidence <= 1.0);
    }

    #[tokio::test]
    async fn test_consistency_empty_history() {
        let calculator = DefaultMetadataCalculator;
        let history = vec![];

        let consistency = calculator.calculate_consistency(&history).await.unwrap();
        // Empty history should have perfect consistency
        assert_eq!(consistency, 1.0);
    }

    #[tokio::test]
    async fn test_consistency_all_matching() {
        let calculator = DefaultMetadataCalculator;
        let history = vec![
            create_test_pattern("p1", "PascalCase"),
            create_test_pattern("p2", "PascalCase"),
            create_test_pattern("p3", "PascalCase"),
        ];

        let consistency = calculator.calculate_consistency(&history).await.unwrap();
        // All matching should have consistency = 1.0
        assert_eq!(consistency, 1.0);
    }

    #[tokio::test]
    async fn test_consistency_partial_matching() {
        let calculator = DefaultMetadataCalculator;
        let history = vec![
            create_test_pattern("p1", "PascalCase"),
            create_test_pattern("p2", "PascalCase"),
            create_test_pattern("p3", "camelCase"),
            create_test_pattern("p4", "camelCase"),
        ];

        let consistency = calculator.calculate_consistency(&history).await.unwrap();
        // 2 out of 4 match = 0.5 consistency
        assert!((consistency - 0.5).abs() < 0.01);
    }

    #[tokio::test]
    async fn test_consistency_no_matching() {
        let calculator = DefaultMetadataCalculator;
        let history = vec![
            create_test_pattern("p1", "camelCase"),
            create_test_pattern("p2", "snake_case"),
            create_test_pattern("p3", "kebab-case"),
        ];

        let consistency = calculator.calculate_consistency(&history).await.unwrap();
        // Only first pattern matches itself, so 1/3 = 0.333...
        assert!((consistency - 0.333).abs() < 0.01);
    }

    #[tokio::test]
    async fn test_confidence_increases_with_frequency() {
        let calculator = DefaultMetadataCalculator;
        let pattern = create_test_pattern("p1", "PascalCase");

        // Test confidence with increasing frequency
        let mut prev_confidence = 0.0;
        for count in 1..=10 {
            let history: Vec<_> = (0..count - 1)
                .map(|i| create_test_pattern(&format!("p{}", i), "PascalCase"))
                .collect();
            let confidence = calculator.calculate_confidence(&pattern, &history).await.unwrap();
            // Confidence should generally increase with frequency
            assert!(confidence >= prev_confidence || (confidence - prev_confidence).abs() < 0.01);
            prev_confidence = confidence;
        }
    }

    #[tokio::test]
    async fn test_confidence_affected_by_consistency() {
        let calculator = DefaultMetadataCalculator;
        let pattern = create_test_pattern("p1", "PascalCase");

        // High consistency case
        let high_consistency_history: Vec<_> = (0..4)
            .map(|i| create_test_pattern(&format!("p{}", i), "PascalCase"))
            .collect();
        let high_confidence = calculator
            .calculate_confidence(&pattern, &high_consistency_history)
            .await
            .unwrap();

        // Low consistency case (same frequency but different patterns)
        let low_consistency_history = vec![
            create_test_pattern("p1", "PascalCase"),
            create_test_pattern("p2", "camelCase"),
            create_test_pattern("p3", "snake_case"),
            create_test_pattern("p4", "kebab-case"),
        ];
        let low_confidence = calculator
            .calculate_confidence(&pattern, &low_consistency_history)
            .await
            .unwrap();

        // High consistency should result in higher confidence
        assert!(high_confidence > low_confidence);
    }
}
