//! Pattern Analysis Component for Improvement Proposals
//!
//! This component analyzes extracted patterns and identifies improvement opportunities
//! based on confidence and frequency thresholds.

use super::{ImprovementProposal, ImprovementProposalResult, ResourceType};
use crate::infrastructure::learning::pattern_analyzer::Pattern;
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
        let high_confidence_patterns =
            self.filter_high_confidence_patterns(patterns, self.min_confidence, self.min_frequency);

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
                },
                Err(e) => {
                    // Log error and continue with next pattern
                    errors.push(format!(
                        "Failed to process pattern '{}': {}",
                        pattern.name, e
                    ));
                },
            }
        }

        // If all patterns failed, return error
        if proposals.is_empty() && !errors.is_empty() {
            return Err(super::ImprovementProposalError::analysis_failed(format!(
                "All patterns failed to process: {}",
                errors.join("; ")
            )));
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
        use crate::infrastructure::learning::pattern_analyzer::PatternType;

        // Determine resource type and path based on pattern type and language
        let (resource_type, base_path) = match pattern.pattern_type {
            PatternType::Naming => {
                // Naming patterns affect standards
                (
                    "standards/naming-conventions.md".to_string(),
                    ResourceType::Standard,
                )
            },
            PatternType::Architectural => {
                // Architectural patterns affect boilerplates
                let language = pattern.language.as_deref().unwrap_or("general");
                (
                    format!("boilerplates/{}-architecture", language),
                    ResourceType::Boilerplate,
                )
            },
            PatternType::Domain => {
                // Domain patterns affect templates
                (
                    "templates/domain-model.rs".to_string(),
                    ResourceType::Template,
                )
            },
            PatternType::Code => {
                // Code patterns affect templates
                let language = pattern.language.as_deref().unwrap_or("general");
                (
                    format!("templates/{}-code-patterns", language),
                    ResourceType::Template,
                )
            },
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
