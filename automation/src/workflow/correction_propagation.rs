//! Correction Propagation System
//!
//! Implements automatic correction propagation from generated code through
//! templates to workspace rules, ensuring continuous improvement.

use super::validation::*;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Type of correction source
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CorrectionSourceType {
    /// Correction from generated code
    GeneratedCode,
    /// Correction from template
    Template,
    /// Correction from boilerplate
    Boilerplate,
    /// Correction from workspace rule
    WorkspaceRule,
}

impl std::fmt::Display for CorrectionSourceType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CorrectionSourceType::GeneratedCode => write!(f, "Generated Code"),
            CorrectionSourceType::Template => write!(f, "Template"),
            CorrectionSourceType::Boilerplate => write!(f, "Boilerplate"),
            CorrectionSourceType::WorkspaceRule => write!(f, "Workspace Rule"),
        }
    }
}

/// Correction source information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrectionSource {
    /// Type of source
    pub source_type: CorrectionSourceType,
    /// Path to the source file
    pub path: String,
    /// Version of the source
    pub version: String,
}

impl CorrectionSource {
    /// Create a new correction source
    pub fn new(source_type: CorrectionSourceType, path: String, version: String) -> Self {
        CorrectionSource {
            source_type,
            path,
            version,
        }
    }
}

/// Correction record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Correction {
    /// Unique correction identifier
    pub id: String,
    /// Issue that was corrected
    pub issue: String,
    /// The correction applied
    pub fix: String,
    /// Rationale for the correction
    pub rationale: String,
    /// Source of the correction
    pub source: CorrectionSource,
    /// Timestamp when correction was applied
    pub applied_at: DateTime<Utc>,
    /// Developer who applied the correction
    pub applied_by: String,
    /// Whether this correction has been propagated
    pub propagated: bool,
    /// Affected files
    pub affected_files: Vec<String>,
}

impl Correction {
    /// Create a new correction
    pub fn new(
        issue: String,
        fix: String,
        rationale: String,
        source: CorrectionSource,
        applied_by: String,
    ) -> Self {
        Correction {
            id: uuid::Uuid::new_v4().to_string(),
            issue,
            fix,
            rationale,
            source,
            applied_at: Utc::now(),
            applied_by,
            propagated: false,
            affected_files: Vec::new(),
        }
    }

    /// Add affected file
    pub fn add_affected_file(mut self, file: String) -> Self {
        self.affected_files.push(file);
        self
    }

    /// Mark as propagated
    pub fn mark_propagated(mut self) -> Self {
        self.propagated = true;
        self
    }
}

/// Propagation target
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropagationTarget {
    /// Target type
    pub target_type: CorrectionSourceType,
    /// Target path
    pub path: String,
    /// Whether propagation is applicable
    pub applicable: bool,
    /// Reason if not applicable
    pub reason: Option<String>,
}

impl PropagationTarget {
    /// Create a new propagation target
    pub fn new(target_type: CorrectionSourceType, path: String) -> Self {
        PropagationTarget {
            target_type,
            path,
            applicable: true,
            reason: None,
        }
    }

    /// Mark as not applicable
    pub fn not_applicable(mut self, reason: String) -> Self {
        self.applicable = false;
        self.reason = Some(reason);
        self
    }
}

/// Propagation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropagationResult {
    /// Correction ID
    pub correction_id: String,
    /// Targets that were updated
    pub updated_targets: Vec<PropagationTarget>,
    /// Targets that were skipped
    pub skipped_targets: Vec<PropagationTarget>,
    /// Total targets processed
    pub total_targets: usize,
    /// Success count
    pub success_count: usize,
    /// Failure count
    pub failure_count: usize,
    /// Timestamp of propagation
    pub timestamp: DateTime<Utc>,
}

impl PropagationResult {
    /// Create a new propagation result
    pub fn new(correction_id: String) -> Self {
        PropagationResult {
            correction_id,
            updated_targets: Vec::new(),
            skipped_targets: Vec::new(),
            total_targets: 0,
            success_count: 0,
            failure_count: 0,
            timestamp: Utc::now(),
        }
    }

    /// Add updated target
    pub fn add_updated_target(mut self, target: PropagationTarget) -> Self {
        self.total_targets += 1;
        self.success_count += 1;
        self.updated_targets.push(target);
        self
    }

    /// Add skipped target
    pub fn add_skipped_target(mut self, target: PropagationTarget) -> Self {
        self.total_targets += 1;
        self.failure_count += 1;
        self.skipped_targets.push(target);
        self
    }

    /// Get success rate
    pub fn success_rate(&self) -> f32 {
        if self.total_targets == 0 {
            1.0
        } else {
            self.success_count as f32 / self.total_targets as f32
        }
    }

    /// Check if propagation was successful
    pub fn is_successful(&self) -> bool {
        self.failure_count == 0
    }
}

/// Correction propagation manager
pub struct CorrectionPropagationManager {
    /// Corrections history
    corrections: Vec<Correction>,
    /// Propagation history
    propagations: Vec<PropagationResult>,
}

impl CorrectionPropagationManager {
    /// Create a new correction propagation manager
    pub fn new() -> Self {
        CorrectionPropagationManager {
            corrections: Vec::new(),
            propagations: Vec::new(),
        }
    }

    /// Record a correction
    pub fn record_correction(&mut self, correction: Correction) {
        self.corrections.push(correction);
    }

    /// Get correction by ID
    pub fn get_correction(&self, id: &str) -> Option<&Correction> {
        self.corrections.iter().find(|c| c.id == id)
    }

    /// Get all corrections
    pub fn all_corrections(&self) -> &[Correction] {
        &self.corrections
    }

    /// Get unpropagated corrections
    pub fn unpropagated_corrections(&self) -> Vec<&Correction> {
        self.corrections.iter().filter(|c| !c.propagated).collect()
    }

    /// Propagate correction to targets
    pub fn propagate_correction(
        &mut self,
        correction_id: &str,
        targets: Vec<PropagationTarget>,
    ) -> Result<PropagationResult, String> {
        // Find the correction
        let correction = self
            .corrections
            .iter_mut()
            .find(|c| c.id == correction_id)
            .ok_or_else(|| format!("Correction not found: {}", correction_id))?;

        let mut result = PropagationResult::new(correction_id.to_string());

        // Process each target
        for target in targets {
            if target.applicable {
                result = result.add_updated_target(target);
            } else {
                result = result.add_skipped_target(target);
            }
        }

        // Mark correction as propagated
        correction.propagated = true;

        // Store propagation result
        self.propagations.push(result.clone());

        Ok(result)
    }

    /// Get propagation history
    pub fn propagation_history(&self) -> &[PropagationResult] {
        &self.propagations
    }

    /// Get propagation result by correction ID
    pub fn get_propagation_result(&self, correction_id: &str) -> Option<&PropagationResult> {
        self.propagations
            .iter()
            .find(|p| p.correction_id == correction_id)
    }

    /// Get statistics
    pub fn statistics(&self) -> CorrectionStatistics {
        let total_corrections = self.corrections.len();
        let propagated_corrections = self.corrections.iter().filter(|c| c.propagated).count();
        let total_propagations = self.propagations.len();
        let successful_propagations = self
            .propagations
            .iter()
            .filter(|p| p.is_successful())
            .count();

        let total_targets: usize = self.propagations.iter().map(|p| p.total_targets).sum();
        let successful_targets: usize = self.propagations.iter().map(|p| p.success_count).sum();

        CorrectionStatistics {
            total_corrections,
            propagated_corrections,
            total_propagations,
            successful_propagations,
            total_targets,
            successful_targets,
        }
    }
}

impl Default for CorrectionPropagationManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Correction statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrectionStatistics {
    /// Total corrections recorded
    pub total_corrections: usize,
    /// Corrections that have been propagated
    pub propagated_corrections: usize,
    /// Total propagation operations
    pub total_propagations: usize,
    /// Successful propagation operations
    pub successful_propagations: usize,
    /// Total targets processed
    pub total_targets: usize,
    /// Successful targets updated
    pub successful_targets: usize,
}

impl CorrectionStatistics {
    /// Get propagation success rate
    pub fn propagation_success_rate(&self) -> f32 {
        if self.total_propagations == 0 {
            1.0
        } else {
            self.successful_propagations as f32 / self.total_propagations as f32
        }
    }

    /// Get target success rate
    pub fn target_success_rate(&self) -> f32 {
        if self.total_targets == 0 {
            1.0
        } else {
            self.successful_targets as f32 / self.total_targets as f32
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_correction_creation() {
        let source = CorrectionSource::new(
            CorrectionSourceType::GeneratedCode,
            "main.rs".to_string(),
            "1.0.0".to_string(),
        );

        let correction = Correction::new(
            "Missing semicolon".to_string(),
            "let x = 5;".to_string(),
            "Added missing semicolon".to_string(),
            source,
            "developer@example.com".to_string(),
        );

        assert_eq!(correction.issue, "Missing semicolon");
        assert!(!correction.propagated);
    }

    #[test]
    fn test_correction_with_affected_files() {
        let source = CorrectionSource::new(
            CorrectionSourceType::GeneratedCode,
            "main.rs".to_string(),
            "1.0.0".to_string(),
        );

        let correction = Correction::new(
            "Missing semicolon".to_string(),
            "let x = 5;".to_string(),
            "Added missing semicolon".to_string(),
            source,
            "developer@example.com".to_string(),
        )
        .add_affected_file("main.rs".to_string())
        .add_affected_file("lib.rs".to_string());

        assert_eq!(correction.affected_files.len(), 2);
    }

    #[test]
    fn test_propagation_target() {
        let target = PropagationTarget::new(
            CorrectionSourceType::Template,
            "templates/service.template.rs".to_string(),
        );

        assert!(target.applicable);
        assert_eq!(target.reason, None);

        let target = target.not_applicable("Template is deprecated".to_string());
        assert!(!target.applicable);
        assert_eq!(target.reason, Some("Template is deprecated".to_string()));
    }

    #[test]
    fn test_propagation_result() {
        let mut result = PropagationResult::new("correction-001".to_string());

        let target1 = PropagationTarget::new(
            CorrectionSourceType::Template,
            "templates/service.template.rs".to_string(),
        );

        let target2 = PropagationTarget::new(
            CorrectionSourceType::Boilerplate,
            "boilerplates/nestjs-service".to_string(),
        )
        .not_applicable("Boilerplate is legacy".to_string());

        result = result.add_updated_target(target1);
        result = result.add_skipped_target(target2);

        assert_eq!(result.total_targets, 2);
        assert_eq!(result.success_count, 1);
        assert_eq!(result.failure_count, 1);
        assert!(!result.is_successful());
    }

    #[test]
    fn test_correction_propagation_manager() {
        let mut manager = CorrectionPropagationManager::new();

        let source = CorrectionSource::new(
            CorrectionSourceType::GeneratedCode,
            "main.rs".to_string(),
            "1.0.0".to_string(),
        );

        let correction = Correction::new(
            "Missing semicolon".to_string(),
            "let x = 5;".to_string(),
            "Added missing semicolon".to_string(),
            source,
            "developer@example.com".to_string(),
        );

        let correction_id = correction.id.clone();
        manager.record_correction(correction);

        assert_eq!(manager.all_corrections().len(), 1);
        assert_eq!(manager.unpropagated_corrections().len(), 1);

        let target = PropagationTarget::new(
            CorrectionSourceType::Template,
            "templates/service.template.rs".to_string(),
        );

        let result = manager
            .propagate_correction(&correction_id, vec![target])
            .unwrap();

        assert!(result.is_successful());
        assert_eq!(manager.unpropagated_corrections().len(), 0);
    }

    #[test]
    fn test_correction_statistics() {
        let mut manager = CorrectionPropagationManager::new();

        for i in 0..3 {
            let source = CorrectionSource::new(
                CorrectionSourceType::GeneratedCode,
                format!("file{}.rs", i),
                "1.0.0".to_string(),
            );

            let correction = Correction::new(
                format!("Issue {}", i),
                format!("Fix {}", i),
                format!("Rationale {}", i),
                source,
                "developer@example.com".to_string(),
            );

            manager.record_correction(correction);
        }

        let stats = manager.statistics();
        assert_eq!(stats.total_corrections, 3);
        assert_eq!(stats.propagated_corrections, 0);
    }
}
