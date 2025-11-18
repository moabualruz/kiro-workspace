//! IP boundary enforcement for learning system
//!
//! This module enforces intellectual property boundaries to prevent cross-contamination
//! between different project types and workspace types.

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

use super::boundary_enforcer::ProjectType;
use super::error::{LearningError, LearningResult};
use crate::core::WorkspaceType;

/// IP boundary violation type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IPBoundaryViolationType {
    /// Cross-project contamination
    CrossProjectContamination,
    /// Cross-type contamination (e.g., commercial to open-source)
    CrossTypeContamination,
    /// Proprietary pattern leak
    ProprietaryPatternLeak,
    /// Unauthorized learning from proprietary project
    UnauthorizedProprietaryLearning,
}

impl std::fmt::Display for IPBoundaryViolationType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IPBoundaryViolationType::CrossProjectContamination => {
                write!(f, "cross-project contamination")
            }
            IPBoundaryViolationType::CrossTypeContamination => {
                write!(f, "cross-type contamination")
            }
            IPBoundaryViolationType::ProprietaryPatternLeak => {
                write!(f, "proprietary pattern leak")
            }
            IPBoundaryViolationType::UnauthorizedProprietaryLearning => {
                write!(f, "unauthorized proprietary learning")
            }
        }
    }
}

/// IP boundary violation record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IPBoundaryViolation {
    /// Violation type
    pub violation_type: IPBoundaryViolationType,
    /// Source project
    pub source_project: String,
    /// Target project (if applicable)
    pub target_project: Option<String>,
    /// Description
    pub description: String,
    /// Severity (0.0 to 1.0)
    pub severity: f64,
    /// Timestamp
    pub timestamp: String,
}

impl IPBoundaryViolation {
    /// Create a new IP boundary violation
    pub fn new(
        violation_type: IPBoundaryViolationType,
        source_project: impl Into<String>,
        description: impl Into<String>,
        severity: f64,
    ) -> Self {
        IPBoundaryViolation {
            violation_type,
            source_project: source_project.into(),
            target_project: None,
            description: description.into(),
            severity: severity.clamp(0.0, 1.0),
            timestamp: chrono::Utc::now().to_rfc3339(),
        }
    }

    /// Set the target project
    pub fn with_target_project(mut self, target_project: impl Into<String>) -> Self {
        self.target_project = Some(target_project.into());
        self
    }

    /// Check if this is a critical violation
    pub fn is_critical(&self) -> bool {
        self.severity >= 0.8
    }

    /// Check if this is a high severity violation
    pub fn is_high_severity(&self) -> bool {
        self.severity >= 0.6
    }
}

/// IP boundary enforcement rules
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IPBoundaryRules {
    /// Prevent cross-project pattern sharing
    pub prevent_cross_project_sharing: bool,
    /// Prevent cross-type contamination
    pub prevent_cross_type_contamination: bool,
    /// Require explicit permission for proprietary learning
    pub require_permission_for_proprietary: bool,
    /// Prevent pattern leakage between types
    pub prevent_pattern_leakage: bool,
    /// Audit all boundary enforcement decisions
    pub audit_boundary_decisions: bool,
}

impl Default for IPBoundaryRules {
    fn default() -> Self {
        IPBoundaryRules {
            prevent_cross_project_sharing: true,
            prevent_cross_type_contamination: true,
            require_permission_for_proprietary: true,
            prevent_pattern_leakage: true,
            audit_boundary_decisions: true,
        }
    }
}

/// IP boundary enforcer
pub struct IPBoundaryEnforcer {
    rules: IPBoundaryRules,
    workspace_type: WorkspaceType,
    violations: Vec<IPBoundaryViolation>,
    project_permissions: HashMap<String, HashSet<String>>, // project -> allowed sources
}

impl IPBoundaryEnforcer {
    /// Create a new IP boundary enforcer
    pub fn new(workspace_type: WorkspaceType, rules: IPBoundaryRules) -> Self {
        IPBoundaryEnforcer {
            rules,
            workspace_type,
            violations: Vec::new(),
            project_permissions: HashMap::new(),
        }
    }

    /// Grant permission for a project to learn from a source
    pub fn grant_permission(&mut self, project: impl Into<String>, source: impl Into<String>) {
        let project = project.into();
        let source = source.into();
        self.project_permissions
            .entry(project)
            .or_insert_with(HashSet::new)
            .insert(source);
    }

    /// Check if a project has permission to learn from a source
    pub fn has_permission(&self, project: &str, source: &str) -> bool {
        self.project_permissions
            .get(project)
            .map(|sources| sources.contains(source))
            .unwrap_or(false)
    }

    /// Check if learning from source to target would violate boundaries
    pub fn check_boundary_violation(
        &mut self,
        source_project: &str,
        source_type: ProjectType,
        target_project: &str,
        target_type: ProjectType,
    ) -> LearningResult<()> {
        // Check cross-project sharing
        if self.rules.prevent_cross_project_sharing && source_project != target_project {
            if !self.has_permission(target_project, source_project) {
                let violation = IPBoundaryViolation::new(
                    IPBoundaryViolationType::CrossProjectContamination,
                    source_project,
                    format!(
                        "Cross-project learning from {} to {} without permission",
                        source_project, target_project
                    ),
                    0.7,
                )
                .with_target_project(target_project);

                if self.rules.audit_boundary_decisions {
                    self.violations.push(violation.clone());
                }

                return Err(LearningError::BoundaryViolation(format!(
                    "Cross-project learning not permitted: {} -> {}",
                    source_project, target_project
                )));
            }
        }

        // Check cross-type contamination
        if self.rules.prevent_cross_type_contamination && source_type != target_type {
            let violation = self.check_cross_type_contamination(
                source_project,
                source_type,
                target_project,
                target_type,
            );

            if let Some(v) = violation {
                if self.rules.audit_boundary_decisions {
                    self.violations.push(v.clone());
                }

                if v.is_critical() {
                    return Err(LearningError::BoundaryViolation(format!(
                        "Cross-type contamination detected: {} ({}) -> {} ({})",
                        source_project, source_type, target_project, target_type
                    )));
                }
            }
        }

        // Check proprietary learning permission
        if self.rules.require_permission_for_proprietary && source_type == ProjectType::Commercial {
            if !self.has_permission(target_project, source_project) {
                let violation = IPBoundaryViolation::new(
                    IPBoundaryViolationType::UnauthorizedProprietaryLearning,
                    source_project,
                    format!(
                        "Learning from proprietary project {} without explicit permission",
                        source_project
                    ),
                    0.9,
                )
                .with_target_project(target_project);

                if self.rules.audit_boundary_decisions {
                    self.violations.push(violation);
                }

                return Err(LearningError::BoundaryViolation(format!(
                    "Proprietary learning not permitted: {}",
                    source_project
                )));
            }
        }

        Ok(())
    }

    /// Check for cross-type contamination
    fn check_cross_type_contamination(
        &self,
        source_project: &str,
        source_type: ProjectType,
        target_project: &str,
        target_type: ProjectType,
    ) -> Option<IPBoundaryViolation> {
        match (source_type, target_type) {
            // Commercial to open-source
            (ProjectType::Commercial, ProjectType::OpenSource) => Some(
                IPBoundaryViolation::new(
                    IPBoundaryViolationType::CrossTypeContamination,
                    source_project,
                    format!(
                        "Commercial project {} patterns would contaminate open-source project {}",
                        source_project, target_project
                    ),
                    0.9,
                )
                .with_target_project(target_project),
            ),
            // Open-source to commercial
            (ProjectType::OpenSource, ProjectType::Commercial) => Some(
                IPBoundaryViolation::new(
                    IPBoundaryViolationType::CrossTypeContamination,
                    source_project,
                    format!(
                        "Open-source project {} patterns would contaminate commercial project {}",
                        source_project, target_project
                    ),
                    0.7,
                )
                .with_target_project(target_project),
            ),
            // Private to any
            (ProjectType::Private, _) => Some(
                IPBoundaryViolation::new(
                    IPBoundaryViolationType::ProprietaryPatternLeak,
                    source_project,
                    format!(
                        "Private project {} patterns would leak to project {}",
                        source_project, target_project
                    ),
                    0.95,
                )
                .with_target_project(target_project),
            ),
            _ => None,
        }
    }

    /// Get all violations
    pub fn get_violations(&self) -> &[IPBoundaryViolation] {
        &self.violations
    }

    /// Get critical violations
    pub fn get_critical_violations(&self) -> Vec<&IPBoundaryViolation> {
        self.violations.iter().filter(|v| v.is_critical()).collect()
    }

    /// Clear violations
    pub fn clear_violations(&mut self) {
        self.violations.clear();
    }

    /// Get violation statistics
    pub fn get_violation_statistics(&self) -> HashMap<String, usize> {
        let mut stats = HashMap::new();
        stats.insert("total_violations".to_string(), self.violations.len());
        stats.insert(
            "critical_violations".to_string(),
            self.violations.iter().filter(|v| v.is_critical()).count(),
        );
        stats.insert(
            "high_severity_violations".to_string(),
            self.violations
                .iter()
                .filter(|v| v.is_high_severity())
                .count(),
        );

        // Count by violation type
        let mut type_counts: HashMap<String, usize> = HashMap::new();
        for violation in &self.violations {
            *type_counts
                .entry(violation.violation_type.to_string())
                .or_insert(0) += 1;
        }

        for (violation_type, count) in type_counts {
            stats.insert(format!("violations_{}", violation_type), count);
        }

        stats
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cross_project_contamination_detection() {
        let mut enforcer =
            IPBoundaryEnforcer::new(WorkspaceType::Personal, IPBoundaryRules::default());

        let result = enforcer.check_boundary_violation(
            "project_a",
            ProjectType::Personal,
            "project_b",
            ProjectType::Personal,
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_permission_grants_access() {
        let mut enforcer =
            IPBoundaryEnforcer::new(WorkspaceType::Personal, IPBoundaryRules::default());
        enforcer.grant_permission("project_b", "project_a");

        let result = enforcer.check_boundary_violation(
            "project_a",
            ProjectType::Personal,
            "project_b",
            ProjectType::Personal,
        );

        assert!(result.is_ok());
    }

    #[test]
    fn test_cross_type_contamination_detection() {
        let mut enforcer =
            IPBoundaryEnforcer::new(WorkspaceType::Personal, IPBoundaryRules::default());

        let result = enforcer.check_boundary_violation(
            "commercial_project",
            ProjectType::Commercial,
            "opensource_project",
            ProjectType::OpenSource,
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_proprietary_learning_requires_permission() {
        let mut enforcer =
            IPBoundaryEnforcer::new(WorkspaceType::Commercial, IPBoundaryRules::default());

        let result = enforcer.check_boundary_violation(
            "proprietary_project",
            ProjectType::Commercial,
            "other_project",
            ProjectType::Personal,
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_violation_statistics() {
        let mut enforcer =
            IPBoundaryEnforcer::new(WorkspaceType::Personal, IPBoundaryRules::default());

        let _ = enforcer.check_boundary_violation(
            "project_a",
            ProjectType::Personal,
            "project_b",
            ProjectType::Personal,
        );

        let stats = enforcer.get_violation_statistics();
        assert_eq!(stats.get("total_violations"), Some(&1));
    }
}
