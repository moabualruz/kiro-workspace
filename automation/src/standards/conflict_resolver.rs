use crate::standards::{StandardDefinition, StandardRuleDefinition};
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::{RuleExample, StandardCategory, Severity, StandardRuleDefinition, StandardDefinition};

    fn create_test_standard(
        id: &str,
        version: &str,
        rule_pattern: &str,
    ) -> StandardDefinition {
        StandardDefinition {
            id: id.to_string(),
            name: format!("Standard {}", id),
            description: format!("Standard {}", id),
            category: StandardCategory::Naming,
            version: version.to_string(),
            author: "Test".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "naming-rule".to_string(),
                name: "Naming Rule".to_string(),
                description: "Naming rule".to_string(),
                pattern: rule_pattern.to_string(),
                severity: Severity::Error,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec![],
            documentation_url: None,
        }
    }

    #[test]
    fn test_detect_no_conflicts() {
        let existing = create_test_standard("existing", "1.0.0", "^[A-Z]");
        let mut imported = create_test_standard("imported", "1.0.0", "^[a-z]");
        // Change the rule ID so there's no conflict
        imported.rules[0].id = "different-rule".to_string();

        let conflicts = ConflictResolver::detect_conflicts(&imported, &[existing]);
        assert_eq!(conflicts.len(), 0);
    }

    #[test]
    fn test_detect_conflicts_same_rule_different_pattern() {
        let existing = create_test_standard("existing", "1.0.0", "^[A-Z]");
        let mut imported = create_test_standard("imported", "1.0.0", "^[a-z]");
        imported.rules[0].id = "naming-rule".to_string(); // Same rule ID

        let conflicts = ConflictResolver::detect_conflicts(&imported, &[existing]);
        assert_eq!(conflicts.len(), 1);
        assert_eq!(conflicts[0].conflicting_rules.len(), 1);
    }

    #[test]
    fn test_resolve_conflict_keep_existing() {
        let existing = create_test_standard("existing", "1.0.0", "^[A-Z]");
        let mut imported = create_test_standard("imported", "1.0.0", "^[a-z]");
        imported.rules[0].id = "naming-rule".to_string();

        let conflict = StandardConflict {
            existing_standard: existing.clone(),
            imported_standard: imported,
            conflicting_rules: vec![("naming-rule".to_string(), "naming-rule".to_string())],
        };

        let result = ConflictResolver::resolve_conflict(conflict, ResolutionStrategy::KeepExisting);
        assert!(result.is_ok());

        let resolved = result.unwrap();
        assert_eq!(resolved.id, "existing");
        assert_eq!(resolved.rules[0].pattern, "^[A-Z]");
    }

    #[test]
    fn test_resolve_conflict_replace() {
        let existing = create_test_standard("existing", "1.0.0", "^[A-Z]");
        let mut imported = create_test_standard("imported", "1.0.0", "^[a-z]");
        imported.rules[0].id = "naming-rule".to_string();

        let conflict = StandardConflict {
            existing_standard: existing,
            imported_standard: imported.clone(),
            conflicting_rules: vec![("naming-rule".to_string(), "naming-rule".to_string())],
        };

        let result = ConflictResolver::resolve_conflict(conflict, ResolutionStrategy::Replace);
        assert!(result.is_ok());

        let resolved = result.unwrap();
        assert_eq!(resolved.id, "imported");
        assert_eq!(resolved.rules[0].pattern, "^[a-z]");
    }

    #[test]
    fn test_resolve_conflict_merge() {
        let existing = create_test_standard("existing", "1.0.0", "^[A-Z]");
        let imported = StandardDefinition {
            id: "imported".to_string(),
            name: "Imported".to_string(),
            description: "Imported".to_string(),
            category: StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "Test".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "new-rule".to_string(), // Different rule ID
                name: "New Rule".to_string(),
                description: "New rule".to_string(),
                pattern: "^[a-z]".to_string(),
                severity: Severity::Warning,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec!["new-tag".to_string()],
            documentation_url: None,
        };

        let conflict = StandardConflict {
            existing_standard: existing,
            imported_standard: imported,
            conflicting_rules: vec![],
        };

        let result = ConflictResolver::resolve_conflict(conflict, ResolutionStrategy::Merge);
        assert!(result.is_ok());

        let merged = result.unwrap();
        assert_eq!(merged.rules.len(), 2); // Both rules should be present
        assert!(merged.tags.contains(&"new-tag".to_string()));
    }

    #[test]
    fn test_merge_incompatible_categories() {
        let mut existing = create_test_standard("existing", "1.0.0", "^[A-Z]");
        existing.category = StandardCategory::Naming;

        let mut imported = create_test_standard("imported", "1.0.0", "^[a-z]");
        imported.category = StandardCategory::Formatting;

        let conflict = StandardConflict {
            existing_standard: existing,
            imported_standard: imported,
            conflicting_rules: vec![],
        };

        let result = ConflictResolver::resolve_conflict(conflict, ResolutionStrategy::Merge);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("different categories"));
    }

    #[test]
    fn test_get_resolution_options() {
        let existing = create_test_standard("existing", "1.0.0", "^[A-Z]");
        let imported = create_test_standard("imported", "1.0.0", "^[a-z]");

        let conflict = StandardConflict {
            existing_standard: existing,
            imported_standard: imported,
            conflicting_rules: vec![],
        };

        let options = ConflictResolver::get_resolution_options(&conflict);
        assert_eq!(options.len(), 3);
        assert!(options.contains(&ResolutionStrategy::KeepExisting));
        assert!(options.contains(&ResolutionStrategy::Replace));
        assert!(options.contains(&ResolutionStrategy::Merge));
    }

    #[test]
    fn test_describe_conflict() {
        let existing = create_test_standard("existing", "1.0.0", "^[A-Z]");
        let imported = create_test_standard("imported", "1.0.0", "^[a-z]");

        let conflict = StandardConflict {
            existing_standard: existing,
            imported_standard: imported,
            conflicting_rules: vec![
                ("rule-1".to_string(), "rule-2".to_string()),
                ("rule-3".to_string(), "rule-4".to_string()),
            ],
        };

        let description = ConflictResolver::describe_conflict(&conflict);
        assert!(description.contains("existing"));
        assert!(description.contains("imported"));
        assert!(description.contains("rule-1"));
        assert!(description.contains("rule-2"));
    }

    #[test]
    fn test_get_recommendations() {
        let existing = create_test_standard("existing", "1.0.0", "^[A-Z]");
        let imported = create_test_standard("imported", "2.0.0", "^[a-z]");

        let conflict = StandardConflict {
            existing_standard: existing,
            imported_standard: imported,
            conflicting_rules: vec![],
        };

        let recommendations = ConflictResolver::get_recommendations(&conflict);
        assert!(!recommendations.is_empty());
        assert!(recommendations
            .iter()
            .any(|r| r.contains("newer") || r.contains("Replace")));
    }
}
