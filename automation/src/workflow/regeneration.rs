use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Regeneration mode enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RegenerationMode {
    /// Regenerate all code from metadata
    Full,
    /// Regenerate only changed entities
    Incremental,
    /// Regenerate specific components
    Selective,
}

impl std::fmt::Display for RegenerationMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RegenerationMode::Full => write!(f, "Full"),
            RegenerationMode::Incremental => write!(f, "Incremental"),
            RegenerationMode::Selective => write!(f, "Selective"),
        }
    }
}

/// Regeneration request configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegenerationRequest {
    /// Regeneration mode
    pub mode: RegenerationMode,
    /// Project ID to regenerate
    pub project_id: String,
    /// Components to regenerate (for selective mode)
    pub components: Option<Vec<String>>,
    /// Whether to create snapshot before regeneration
    pub create_snapshot: bool,
    /// Whether to auto-resolve conflicts
    pub auto_resolve: bool,
    /// Conflict resolution strategy
    pub resolution_strategy: ConflictResolutionStrategy,
}

impl RegenerationRequest {
    /// Create new regeneration request
    pub fn new(project_id: String, mode: RegenerationMode) -> Self {
        RegenerationRequest {
            mode,
            project_id,
            components: None,
            create_snapshot: true,
            auto_resolve: true,
            resolution_strategy: ConflictResolutionStrategy::PrecedenceBased,
        }
    }

    /// Set components for selective regeneration
    pub fn with_components(mut self, components: Vec<String>) -> Self {
        self.components = Some(components);
        self
    }

    /// Set whether to create snapshot
    pub fn with_snapshot(mut self, create_snapshot: bool) -> Self {
        self.create_snapshot = create_snapshot;
        self
    }

    /// Set auto-resolve flag
    pub fn with_auto_resolve(mut self, auto_resolve: bool) -> Self {
        self.auto_resolve = auto_resolve;
        self
    }

    /// Set conflict resolution strategy
    pub fn with_resolution_strategy(mut self, strategy: ConflictResolutionStrategy) -> Self {
        self.resolution_strategy = strategy;
        self
    }
}

/// Conflict resolution strategy enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConflictResolutionStrategy {
    /// Automatic merge of compatible conflicts
    AutomaticMerge,
    /// Higher priority rule wins
    PrecedenceBased,
    /// Manual resolution required
    Manual,
    /// Rollback to previous state
    Rollback,
}

impl std::fmt::Display for ConflictResolutionStrategy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConflictResolutionStrategy::AutomaticMerge => write!(f, "AutomaticMerge"),
            ConflictResolutionStrategy::PrecedenceBased => write!(f, "PrecedenceBased"),
            ConflictResolutionStrategy::Manual => write!(f, "Manual"),
            ConflictResolutionStrategy::Rollback => write!(f, "Rollback"),
        }
    }
}

/// Regeneration conflict enumeration
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RegenerationConflict {
    /// Metadata conflict
    MetadataConflict {
        entity: String,
        field: String,
        current: String,
        new: String,
    },
    /// Code conflict
    CodeConflict {
        file: String,
        line_number: usize,
        current: String,
        new: String,
    },
    /// Template conflict
    TemplateConflict {
        file: String,
        templates: Vec<String>,
    },
    /// Rule conflict
    RuleConflict {
        rule_id: String,
        conflicting_rule: String,
        description: String,
    },
}

impl std::fmt::Display for RegenerationConflict {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RegenerationConflict::MetadataConflict {
                entity,
                field,
                current,
                new,
            } => {
                write!(
                    f,
                    "Metadata conflict in {}.{}: {} vs {}",
                    entity, field, current, new
                )
            }
            RegenerationConflict::CodeConflict {
                file,
                line_number,
                current,
                new,
            } => {
                write!(
                    f,
                    "Code conflict in {}:{}: {} vs {}",
                    file, line_number, current, new
                )
            }
            RegenerationConflict::TemplateConflict { file, templates } => {
                write!(
                    f,
                    "Template conflict in {}: multiple templates apply ({})",
                    file,
                    templates.join(", ")
                )
            }
            RegenerationConflict::RuleConflict {
                rule_id,
                conflicting_rule,
                description,
            } => {
                write!(
                    f,
                    "Rule conflict: {} vs {} - {}",
                    rule_id, conflicting_rule, description
                )
            }
        }
    }
}

/// Regeneration result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegenerationResult {
    /// Whether regeneration succeeded
    pub success: bool,
    /// Number of files generated
    pub files_generated: usize,
    /// Number of files modified
    pub files_modified: usize,
    /// Number of files deleted
    pub files_deleted: usize,
    /// Detected conflicts
    pub conflicts: Vec<RegenerationConflict>,
    /// Resolved conflicts
    pub resolved_conflicts: Vec<(RegenerationConflict, String)>,
    /// Unresolved conflicts
    pub unresolved_conflicts: Vec<RegenerationConflict>,
    /// Error message if failed
    pub error: Option<String>,
    /// Timestamp of regeneration
    pub timestamp: String,
    /// Transaction ID for rollback
    pub transaction_id: Option<String>,
}

impl RegenerationResult {
    /// Create new regeneration result
    pub fn new() -> Self {
        RegenerationResult {
            success: true,
            files_generated: 0,
            files_modified: 0,
            files_deleted: 0,
            conflicts: Vec::new(),
            resolved_conflicts: Vec::new(),
            unresolved_conflicts: Vec::new(),
            error: None,
            timestamp: chrono::Utc::now().to_rfc3339(),
            transaction_id: None,
        }
    }

    /// Add conflict
    pub fn add_conflict(mut self, conflict: RegenerationConflict) -> Self {
        self.conflicts.push(conflict);
        self
    }

    /// Add resolved conflict
    pub fn add_resolved_conflict(
        mut self,
        conflict: RegenerationConflict,
        resolution: String,
    ) -> Self {
        self.resolved_conflicts.push((conflict, resolution));
        self
    }

    /// Add unresolved conflict
    pub fn add_unresolved_conflict(mut self, conflict: RegenerationConflict) -> Self {
        self.unresolved_conflicts.push(conflict);
        self
    }

    /// Set error
    pub fn with_error(mut self, error: String) -> Self {
        self.success = false;
        self.error = Some(error);
        self
    }

    /// Set transaction ID
    pub fn with_transaction_id(mut self, transaction_id: String) -> Self {
        self.transaction_id = Some(transaction_id);
        self
    }

    /// Check if regeneration has unresolved conflicts
    pub fn has_unresolved_conflicts(&self) -> bool {
        !self.unresolved_conflicts.is_empty()
    }
}

impl Default for RegenerationResult {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_regeneration_request_creation() {
        let request = RegenerationRequest::new("project-1".to_string(), RegenerationMode::Full);
        assert_eq!(request.project_id, "project-1");
        assert_eq!(request.mode, RegenerationMode::Full);
        assert!(request.create_snapshot);
        assert!(request.auto_resolve);
    }

    #[test]
    fn test_regeneration_request_with_components() {
        let request =
            RegenerationRequest::new("project-1".to_string(), RegenerationMode::Selective)
                .with_components(vec!["entity1".to_string(), "entity2".to_string()]);
        assert_eq!(request.components.unwrap().len(), 2);
    }

    #[test]
    fn test_regeneration_result_creation() {
        let result = RegenerationResult::new();
        assert!(result.success);
        assert_eq!(result.files_generated, 0);
        assert!(!result.has_unresolved_conflicts());
    }

    #[test]
    fn test_regeneration_conflict_display() {
        let conflict = RegenerationConflict::MetadataConflict {
            entity: "User".to_string(),
            field: "email".to_string(),
            current: "string".to_string(),
            new: "email".to_string(),
        };
        assert!(conflict.to_string().contains("Metadata conflict"));
    }
}
