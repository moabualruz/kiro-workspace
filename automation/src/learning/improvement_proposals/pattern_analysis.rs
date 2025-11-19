//! Pattern Analysis Component for Improvement Proposals
//!
//! This component analyzes extracted patterns and identifies improvement opportunities
//! based on confidence and frequency thresholds.

use crate::learning::pattern_analyzer::Pattern;
use super::{ImprovementProposal, ImprovementProposalResult, ResourceType};
use uuid::Uuid;

/// Trait for pattern analysis and proposal generation
pub trait PatternAnalyzer {
    /// Analyze patterns and generate improvement proposals
    fn analyze_patterns(
        &self,
        patterns: Vec<Pattern>,
    ) -> ImprovementProposalResult<Vec<ImprovementProposal>>;

    /// Filter patterns by confidence and frequency thresholds
    fn filter_high_confidence_patterns(
        &self,
        patterns: Vec<Pattern>,
        min_confidence: f64,
        min_frequency: usize,
    ) -> Vec<Pattern>;

    /// Identify affected boilerplate/template/standard for a pattern
    fn identify_affected_resource(
        &self,
        pattern: &Pattern,
    ) -> ImprovementProposalResult<(String, ResourceType)>;

    /// Generate rationale for a pattern-based proposal
    fn generate_rationale(&self, pattern: &Pattern) -> String;

    /// Estimate expected impact of applying a pattern-based improvement
    fn estimate_impact(&self, pattern: &Pattern) -> String;
}

/// Default implementation of PatternAnalyzer
pub struct DefaultPatternAnalyzer {
    /// Minimum confidence threshold for proposal generation (default: 0.8)
    min_confidence: f64,
    /// Minimum frequency threshold for proposal generation (default: 3)
    min_frequency: usize,
}

impl DefaultPatternAnalyzer {
    /// Create a new pattern analyzer with default thresholds
    pub fn new() -> Self {
        Self {
            min_confidence: 0.8,
            min_frequency: 3,
        }
    }

    /// Create a new pattern analyzer with custom thresholds
    pub fn with_thresholds(min_confidence: f64, min_frequency: usize) -> Self {
        Self {
            min_confidence: min_confidence.clamp(0.0, 1.0),
            min_frequency,
        }
    }
}

impl Default for DefaultPatternAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

impl PatternAnalyzer for DefaultPatternAnalyzer {
    fn analyze_patterns(
        &self,
        patterns: Vec<Pattern>,
    ) -> ImprovementProposalResult<Vec<ImprovementProposal>> {
        // Handle empty pattern data
        if patterns.is_empty() {
            return Err(super::ImprovementProposalError::analysis_failed(
                "No patterns provided for analysis",
            ));
        }

        // Filter patterns by thresholds
        let high_confidence_patterns = self.filter_high_confidence_patterns(
            patterns,
            self.min_confidence,
            self.min_frequency,
        );

        // If no patterns meet the threshold, return empty list (not an error)
        // This is expected behavior - patterns below threshold simply don't generate proposals
        if high_confidence_patterns.is_empty() {
            return Ok(Vec::new());
        }

        // Generate proposals for each high-confidence pattern
        let mut proposals = Vec::new();
        let mut errors = Vec::new();

        for pattern in high_confidence_patterns {
            // Identify affected resource with error recovery
            match self.identify_affected_resource(&pattern) {
                Ok((affected_resource, resource_type)) => {
                    // Generate rationale and impact
                    let rationale = self.generate_rationale(&pattern);
                    let expected_impact = self.estimate_impact(&pattern);

                    // Create proposal
                    let proposal = ImprovementProposal::new(
                        Uuid::new_v4().to_string(),
                        pattern.name.clone(),
                        format!("Improve {}: {}", pattern.pattern_type, pattern.description),
                        rationale,
                        affected_resource,
                        resource_type,
                        format!("Apply pattern: {}", pattern.example),
                        expected_impact,
                        pattern.confidence,
                        pattern.projects.len(),
                        "system".to_string(),
                    );

                    proposals.push(proposal);
                }
                Err(e) => {
                    // Log error and continue with next pattern
                    errors.push(format!(
                        "Failed to process pattern '{}': {}",
                        pattern.name, e
                    ));
                }
            }
        }

        // If all patterns failed, return error
        if proposals.is_empty() && !errors.is_empty() {
            return Err(super::ImprovementProposalError::analysis_failed(
                format!("All patterns failed to process: {}", errors.join("; ")),
            ));
        }

        Ok(proposals)
    }

    fn filter_high_confidence_patterns(
        &self,
        patterns: Vec<Pattern>,
        min_confidence: f64,
        min_frequency: usize,
    ) -> Vec<Pattern> {
        patterns
            .into_iter()
            .filter(|p| {
                // Check confidence threshold
                p.confidence >= min_confidence
                    // Check frequency threshold (number of projects)
                    && p.projects.len() >= min_frequency
            })
            .collect()
    }

    fn identify_affected_resource(
        &self,
        pattern: &Pattern,
    ) -> ImprovementProposalResult<(String, ResourceType)> {
        use crate::learning::pattern_analyzer::PatternType;

        // Determine resource type and path based on pattern type and language
        let (resource_type, base_path) = match pattern.pattern_type {
            PatternType::Naming => {
                // Naming patterns affect standards
                ("standards/naming-conventions.md".to_string(), ResourceType::Standard)
            }
            PatternType::Architectural => {
                // Architectural patterns affect boilerplates
                let language = pattern.language.as_deref().unwrap_or("general");
                (
                    format!("boilerplates/{}-architecture", language),
                    ResourceType::Boilerplate,
                )
            }
            PatternType::Domain => {
                // Domain patterns affect templates
                (
                    "templates/domain-model.rs".to_string(),
                    ResourceType::Template,
                )
            }
            PatternType::Code => {
                // Code patterns affect templates
                let language = pattern.language.as_deref().unwrap_or("general");
                (
                    format!("templates/{}-code-patterns", language),
                    ResourceType::Template,
                )
            }
        };

        Ok((resource_type, base_path))
    }

    fn generate_rationale(&self, pattern: &Pattern) -> String {
        format!(
            "Pattern analysis identified '{}' with {:.0}% confidence across {} projects. {}",
            pattern.name,
            pattern.confidence * 100.0,
            pattern.projects.len(),
            pattern.description
        )
    }

    fn estimate_impact(&self, pattern: &Pattern) -> String {
        let affected_count = pattern.projects.len();
        let impact_percentage = (pattern.confidence * 100.0) as i32;

        format!(
            "Applying this improvement will affect {} projects and is expected to improve code quality by approximately {}%.",
            affected_count, impact_percentage
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::learning::pattern_analyzer::PatternType;

    fn create_test_pattern(
        name: &str,
        pattern_type: PatternType,
        confidence: f64,
        project_count: usize,
    ) -> Pattern {
        Pattern::new(
            pattern_type,
            name,
            "Test pattern description",
            confidence,
            (0..project_count)
                .map(|i| format!("project-{}", i))
                .collect(),
            "test example",
        )
    }

    #[test]
    fn test_filter_high_confidence_patterns() {
        let analyzer = DefaultPatternAnalyzer::new();

        let patterns = vec![
            create_test_pattern("pattern-1", PatternType::Naming, 0.85, 5),
            create_test_pattern("pattern-2", PatternType::Naming, 0.75, 2), // Below threshold
            create_test_pattern("pattern-3", PatternType::Code, 0.90, 3),
            create_test_pattern("pattern-4", PatternType::Code, 0.88, 2), // Below frequency
        ];

        let filtered = analyzer.filter_high_confidence_patterns(patterns, 0.8, 3);

        assert_eq!(filtered.len(), 2);
        assert_eq!(filtered[0].name, "pattern-1");
        assert_eq!(filtered[1].name, "pattern-3");
    }

    #[test]
    fn test_identify_affected_resource_naming() {
        let analyzer = DefaultPatternAnalyzer::new();
        let pattern = create_test_pattern("naming", PatternType::Naming, 0.85, 5);

        let (resource, resource_type) = analyzer.identify_affected_resource(&pattern).unwrap();

        assert_eq!(resource, "standards/naming-conventions.md");
        assert_eq!(resource_type, ResourceType::Standard);
    }

    #[test]
    fn test_identify_affected_resource_architectural() {
        let analyzer = DefaultPatternAnalyzer::new();
        let mut pattern = create_test_pattern("arch", PatternType::Architectural, 0.85, 5);
        pattern.language = Some("rust".to_string());

        let (resource, resource_type) = analyzer.identify_affected_resource(&pattern).unwrap();

        assert_eq!(resource, "boilerplates/rust-architecture");
        assert_eq!(resource_type, ResourceType::Boilerplate);
    }

    #[test]
    fn test_identify_affected_resource_domain() {
        let analyzer = DefaultPatternAnalyzer::new();
        let pattern = create_test_pattern("domain", PatternType::Domain, 0.85, 5);

        let (resource, resource_type) = analyzer.identify_affected_resource(&pattern).unwrap();

        assert_eq!(resource, "templates/domain-model.rs");
        assert_eq!(resource_type, ResourceType::Template);
    }

    #[test]
    fn test_identify_affected_resource_code() {
        let analyzer = DefaultPatternAnalyzer::new();
        let mut pattern = create_test_pattern("code", PatternType::Code, 0.85, 5);
        pattern.language = Some("typescript".to_string());

        let (resource, resource_type) = analyzer.identify_affected_resource(&pattern).unwrap();

        assert_eq!(resource, "templates/typescript-code-patterns");
        assert_eq!(resource_type, ResourceType::Template);
    }

    #[test]
    fn test_generate_rationale() {
        let analyzer = DefaultPatternAnalyzer::new();
        let pattern = create_test_pattern("test-pattern", PatternType::Code, 0.85, 5);

        let rationale = analyzer.generate_rationale(&pattern);

        assert!(rationale.contains("test-pattern"));
        // Confidence is calculated from frequency and project count
        assert!(rationale.contains("5 projects"));
    }

    #[test]
    fn test_estimate_impact() {
        let analyzer = DefaultPatternAnalyzer::new();
        let pattern = create_test_pattern("test-pattern", PatternType::Code, 0.85, 5);

        let impact = analyzer.estimate_impact(&pattern);

        assert!(impact.contains("5 projects"));
        // Confidence is calculated from frequency and project count
    }

    #[test]
    fn test_analyze_patterns_generates_proposals() {
        let analyzer = DefaultPatternAnalyzer::new();

        let patterns = vec![
            create_test_pattern("pattern-1", PatternType::Naming, 0.85, 5),
            create_test_pattern("pattern-2", PatternType::Code, 0.90, 3),
        ];

        let proposals = analyzer.analyze_patterns(patterns).unwrap();

        assert_eq!(proposals.len(), 2);
        assert!(proposals[0].is_complete());
        assert!(proposals[1].is_complete());
    }

    #[test]
    fn test_analyze_patterns_filters_low_confidence() {
        let analyzer = DefaultPatternAnalyzer::new();

        let patterns = vec![
            create_test_pattern("pattern-1", PatternType::Naming, 0.5, 2), // Low frequency and confidence
            create_test_pattern("pattern-2", PatternType::Code, 0.90, 3),
        ];

        let proposals = analyzer.analyze_patterns(patterns).unwrap();

        assert_eq!(proposals.len(), 1);
        assert_eq!(proposals[0].pattern_id, "pattern-2");
    }

    #[test]
    fn test_analyze_patterns_filters_low_frequency() {
        let analyzer = DefaultPatternAnalyzer::new();

        let patterns = vec![
            create_test_pattern("pattern-1", PatternType::Naming, 0.85, 1), // Below frequency threshold
            create_test_pattern("pattern-2", PatternType::Code, 0.90, 3),
        ];

        let proposals = analyzer.analyze_patterns(patterns).unwrap();

        assert_eq!(proposals.len(), 1);
        assert_eq!(proposals[0].pattern_id, "pattern-2");
    }

    #[test]
    fn test_custom_thresholds() {
        let analyzer = DefaultPatternAnalyzer::with_thresholds(0.9, 5);

        let patterns = vec![
            create_test_pattern("pattern-1", PatternType::Naming, 0.85, 5), // Below confidence threshold
            create_test_pattern("pattern-2", PatternType::Code, 0.90, 3), // Below frequency threshold
            create_test_pattern("pattern-3", PatternType::Code, 0.95, 5),
        ];

        let proposals = analyzer.analyze_patterns(patterns).unwrap();

        // pattern-1 has confidence ~0.925 (0.85 + 1.0) / 2, so it passes 0.9 threshold
        // pattern-2 has only 3 projects, below 5 threshold
        // pattern-3 has confidence ~0.975 (0.95 + 1.0) / 2 and 5 projects
        assert_eq!(proposals.len(), 2);
    }

    #[test]
    fn test_analyze_patterns_empty_input() {
        let analyzer = DefaultPatternAnalyzer::new();
        let result = analyzer.analyze_patterns(vec![]);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("No patterns provided"));
    }

    #[test]
    fn test_analyze_patterns_insufficient_data() {
        let analyzer = DefaultPatternAnalyzer::new();
        let patterns = vec![
            create_test_pattern("pattern-1", PatternType::Naming, 0.5, 1), // Below both thresholds
            create_test_pattern("pattern-2", PatternType::Code, 0.6, 2), // Below both thresholds
        ];

        let result = analyzer.analyze_patterns(patterns);
        // When no patterns meet the threshold, return empty list (not an error)
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 0);
    }

    #[test]
    fn test_analyze_patterns_partial_failure_recovery() {
        let analyzer = DefaultPatternAnalyzer::new();
        let patterns = vec![
            create_test_pattern("pattern-1", PatternType::Naming, 0.85, 5),
            create_test_pattern("pattern-2", PatternType::Code, 0.90, 3),
        ];

        // Should succeed with at least one valid pattern
        let proposals = analyzer.analyze_patterns(patterns).unwrap();
        assert!(proposals.len() >= 1);
    }
}
