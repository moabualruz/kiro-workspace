use crate::infrastructure::standards::StandardDefinition;
use thiserror::Error;

/// Errors that can occur during conflict resolution
#[derive(Debug, Error)]
pub enum ConflictResolutionError {
    #[error("No resolution strategy provided")]
    NoResolutionStrategy,

    #[error("Merge failed: {0}")]
    MergeFailed(String),

    #[error("Incompatible standards cannot be merged: {0}")]
    IncompatibleForMerge(String),

    #[error("Invalid resolution option: {0}")]
    InvalidResolutionOption(String),
}

/// Result type for conflict resolution operations
pub type ConflictResolutionResult<T> = Result<T, ConflictResolutionError>;

/// A conflict between two standards
#[derive(Debug, Clone)]
pub struct StandardConflict {
    pub existing_standard: StandardDefinition,
    pub imported_standard: StandardDefinition,
    pub conflicting_rules: Vec<(String, String)>, // (existing_rule_id, imported_rule_id)
}

/// Resolution strategy for conflicts
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResolutionStrategy {
    /// Keep the existing standard, discard the imported one
    KeepExisting,
    /// Replace the existing standard with the imported one
    Replace,
    /// Merge the two standards (if compatible)
    Merge,
}

/// Resolver for handling conflicts between standards
pub struct ConflictResolver;

impl ConflictResolver {
    /// Detect conflicts between an imported standard and existing standards
    pub fn detect_conflicts(
        imported: &StandardDefinition,
        existing: &[StandardDefinition],
    ) -> Vec<StandardConflict> {
        let mut conflicts = Vec::new();

        for existing_std in existing {
            if let Some(conflict) = Self::detect_conflict_between(imported, existing_std) {
                conflicts.push(conflict);
            }
        }

        conflicts
    }

    /// Detect a conflict between two standards
    fn detect_conflict_between(
        imported: &StandardDefinition,
        existing: &StandardDefinition,
    ) -> Option<StandardConflict> {
        let mut conflicting_rules = Vec::new();

        // Check for rule ID conflicts with different patterns
        for imported_rule in &imported.rules {
            for existing_rule in &existing.rules {
                if imported_rule.id == existing_rule.id
                    && imported_rule.pattern != existing_rule.pattern
                {
                    conflicting_rules.push((existing_rule.id.clone(), imported_rule.id.clone()));
                }
            }
        }

        if conflicting_rules.is_empty() {
            None
        } else {
            Some(StandardConflict {
                existing_standard: existing.clone(),
                imported_standard: imported.clone(),
                conflicting_rules,
            })
        }
    }

    /// Get available resolution options for a conflict
    pub fn get_resolution_options(conflict: &StandardConflict) -> Vec<ResolutionStrategy> {
        vec![
            ResolutionStrategy::KeepExisting,
            ResolutionStrategy::Replace,
            ResolutionStrategy::Merge,
        ]
    }

    /// Resolve a conflict using the specified strategy
    pub fn resolve_conflict(
        conflict: StandardConflict,
        strategy: ResolutionStrategy,
    ) -> ConflictResolutionResult<StandardDefinition> {
        match strategy {
            ResolutionStrategy::KeepExisting => Ok(conflict.existing_standard),
            ResolutionStrategy::Replace => Ok(conflict.imported_standard),
            ResolutionStrategy::Merge => Self::merge_standards(&conflict),
        }
    }

    /// Merge two standards (if compatible)
    pub fn merge_standards(conflict: &StandardConflict) -> ConflictResolutionResult<StandardDefinition> {
        // Check if standards can be merged
        if conflict.existing_standard.category != conflict.imported_standard.category {
            return Err(ConflictResolutionError::IncompatibleForMerge(
                "Standards have different categories".to_string(),
            ));
        }

        // Create merged standard
        let mut merged = conflict.existing_standard.clone();

        // Merge rules: keep existing rules, add new rules from imported
        let mut merged_rules = merged.rules.clone();

        for imported_rule in &conflict.imported_standard.rules {
            // Check if rule already exists
            if !merged_rules.iter().any(|r| r.id == imported_rule.id) {
                merged_rules.push(imported_rule.clone());
            }
        }

        merged.rules = merged_rules;

        // Update version to indicate merge
        let version_parts: Vec<&str> = merged.version.split('.').collect();
        if version_parts.len() == 3 {
            if let (Ok(major), Ok(minor), Ok(patch)) = (
                version_parts[0].parse::<u32>(),
                version_parts[1].parse::<u32>(),
                version_parts[2].parse::<u32>(),
            ) {
                merged.version = format!("{}.{}.{}", major, minor, patch + 1);
            }
        }

        // Merge tags
        for tag in &conflict.imported_standard.tags {
            if !merged.tags.contains(tag) {
                merged.tags.push(tag.clone());
            }
        }

        Ok(merged)
    }

    /// Get a description of the conflict
    pub fn describe_conflict(conflict: &StandardConflict) -> String {
        let mut description = format!(
            "Conflict between '{}' and '{}'\n",
            conflict.existing_standard.id, conflict.imported_standard.id
        );

        description.push_str("Conflicting rules:\n");
        for (existing_id, imported_id) in &conflict.conflicting_rules {
            description.push_str(&format!("  - {} vs {}\n", existing_id, imported_id));
        }

        description
    }

    /// Get resolution recommendations
    pub fn get_recommendations(conflict: &StandardConflict) -> Vec<String> {
        let mut recommendations = Vec::new();

        // Check if merge is possible
        if conflict.existing_standard.category == conflict.imported_standard.category {
            recommendations.push(
                "Merge: Standards have the same category and can be merged".to_string(),
            );
        } else {
            recommendations.push(
                "Cannot merge: Standards have different categories".to_string(),
            );
        }

        // Check version compatibility
        if conflict.existing_standard.version < conflict.imported_standard.version {
            recommendations.push(format!(
                "Replace: Imported standard is newer ({} > {})",
                conflict.imported_standard.version, conflict.existing_standard.version
            ));
        } else if conflict.existing_standard.version > conflict.imported_standard.version {
            recommendations.push(format!(
                "Keep existing: Existing standard is newer ({} > {})",
                conflict.existing_standard.version, conflict.imported_standard.version
            ));
        }

        recommendations
    }
}

