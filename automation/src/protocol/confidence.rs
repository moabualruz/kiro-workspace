//! Confidence scoring for AI-Automation Protocol

use serde::{Deserialize, Serialize};

/// Confidence score with reasoning and factors
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfidenceScore {
    pub score: f64,
    pub reasoning: String,
    pub factors: Vec<ConfidenceFactor>,
}

/// Individual factor contributing to confidence
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfidenceFactor {
    pub name: String,
    pub weight: f64,
    pub value: f64,
}

impl ConfidenceScore {
    /// Creates a new confidence score
    pub fn new(score: f64, reasoning: String) -> Self {
        Self {
            score: score.clamp(0.0, 1.0),
            reasoning,
            factors: Vec::new(),
        }
    }

    /// Adds a contributing factor
    pub fn add_factor(mut self, name: String, weight: f64, value: f64) -> Self {
        self.factors.push(ConfidenceFactor {
            name,
            weight: weight.clamp(0.0, 1.0),
            value: value.clamp(0.0, 1.0),
        });
        self
    }

    /// Calculates weighted average of factors
    pub fn calculate_from_factors(&mut self) {
        if self.factors.is_empty() {
            return;
        }

        let total_weight: f64 = self.factors.iter().map(|f| f.weight).sum();
        if total_weight == 0.0 {
            return;
        }

        let weighted_sum: f64 = self.factors.iter().map(|f| f.value * f.weight).sum();

        self.score = (weighted_sum / total_weight).clamp(0.0, 1.0);
    }

    /// Gets the score
    pub fn score(&self) -> f64 {
        self.score
    }

    /// Gets the reasoning
    pub fn reasoning(&self) -> &str {
        &self.reasoning
    }

    /// Gets the factors
    pub fn factors(&self) -> &[ConfidenceFactor] {
        &self.factors
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_confidence_score_creation() {
        let score = ConfidenceScore::new(0.85, "High confidence".to_string());
        assert_eq!(score.score(), 0.85);
        assert_eq!(score.reasoning(), "High confidence");
        assert!(score.factors().is_empty());
    }

    #[test]
    fn test_confidence_score_clamping() {
        let score = ConfidenceScore::new(1.5, "Test".to_string());
        assert_eq!(score.score(), 1.0);

        let score = ConfidenceScore::new(-0.5, "Test".to_string());
        assert_eq!(score.score(), 0.0);
    }

    #[test]
    fn test_confidence_score_with_factors() {
        let mut score = ConfidenceScore::new(0.0, "Test".to_string())
            .add_factor("factor1".to_string(), 0.5, 0.8)
            .add_factor("factor2".to_string(), 0.5, 0.9);

        score.calculate_from_factors();
        assert!((score.score() - 0.85).abs() < 0.01);
    }

    #[test]
    fn test_confidence_factor_clamping() {
        let score = ConfidenceScore::new(0.0, "Test".to_string()).add_factor(
            "factor1".to_string(),
            1.5,
            1.5,
        );

        assert_eq!(score.factors()[0].weight, 1.0);
        assert_eq!(score.factors()[0].value, 1.0);
    }
}
