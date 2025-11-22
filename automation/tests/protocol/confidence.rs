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

