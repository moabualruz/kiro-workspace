//! Merge conflict resolution for metadata
//!
//! Provides three-way merge algorithm and automatic conflict resolution
//! for metadata updates from multiple developers.

use crate::metadata::error::MetadataResult;
use crate::metadata::versioning::VersionedMetadata;
use serde_json::Value;
use std::collections::{HashMap, HashSet};

/// Merge conflict information
#[derive(Debug, Clone)]
pub struct MergeConflict {
    /// Path to the conflicting field (e.g., "entities.User.fields")
    pub path: String,

    /// Base version value
    pub base_value: Option<Value>,

    /// Current version value
    pub current_value: Option<Value>,

    /// New version value
    pub new_value: Option<Value>,

    /// Type of conflict
    pub conflict_type: MergeConflictType,
}

/// Type of merge conflict
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MergeConflictType {
    /// Both sides modified the same field differently
    ModificationConflict,

    /// One side added, other side removed
    AddRemoveConflict,

    /// Both sides added different values
    AddAddConflict,

    /// Both sides removed the same field
    RemoveRemoveConflict,

    /// Type mismatch between versions
    TypeMismatch,
}

impl std::fmt::Display for MergeConflictType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MergeConflictType::ModificationConflict => write!(f, "ModificationConflict"),
            MergeConflictType::AddRemoveConflict => write!(f, "AddRemoveConflict"),
            MergeConflictType::AddAddConflict => write!(f, "AddAddConflict"),
            MergeConflictType::RemoveRemoveConflict => write!(f, "RemoveRemoveConflict"),
            MergeConflictType::TypeMismatch => write!(f, "TypeMismatch"),
        }
    }
}

/// Merge resolution strategy
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MergeResolutionStrategy {
    /// Use current version
    UseCurrent,

    /// Use new version
    UseNew,

    /// Use base version
    UseBase,

    /// Merge arrays (combine elements)
    MergeArrays,

    /// Merge objects (combine fields)
    MergeObjects,

    /// Manual resolution required
    Manual,
}

/// Three-way merge result
#[derive(Debug, Clone)]
pub struct ThreeWayMergeResult {
    /// Merged metadata
    pub merged: VersionedMetadata,

    /// Detected conflicts
    pub conflicts: Vec<MergeConflict>,

    /// Applied resolutions
    pub resolutions: HashMap<String, MergeResolutionStrategy>,

    /// Whether merge was successful
    pub success: bool,
}

/// Merge conflict resolver
pub struct MergeConflictResolver;

impl MergeConflictResolver {
    /// Perform three-way merge
    pub fn three_way_merge(
        base: &VersionedMetadata,
        current: &VersionedMetadata,
        new: &VersionedMetadata,
    ) -> MetadataResult<ThreeWayMergeResult> {
        let mut merged_content = current.content.clone();
        let mut conflicts = Vec::new();
        let mut resolutions = HashMap::new();

        // Collect all keys from all versions
        let mut all_keys = HashSet::new();
        all_keys.extend(base.content.keys().cloned());
        all_keys.extend(current.content.keys().cloned());
        all_keys.extend(new.content.keys().cloned());

        // Process each key
        for key in all_keys {
            let base_val = base.content.get(&key);
            let current_val = current.content.get(&key);
            let new_val = new.content.get(&key);

            match Self::merge_values(key.clone(), base_val, current_val, new_val) {
                Ok((merged_val, conflict)) => {
                    if let Some(val) = merged_val {
                        merged_content.insert(key.clone(), val);
                    } else {
                        merged_content.remove(&key);
                    }

                    if let Some(c) = conflict {
                        conflicts.push(c);
                    }
                }
                Err(e) => {
                    return Err(e);
                }
            }
        }

        let success = conflicts.is_empty();

        Ok(ThreeWayMergeResult {
            merged: VersionedMetadata::new(merged_content),
            conflicts,
            resolutions,
            success,
        })
    }

    /// Merge individual values
    fn merge_values(
        path: String,
        base: Option<&Value>,
        current: Option<&Value>,
        new: Option<&Value>,
    ) -> MetadataResult<(Option<Value>, Option<MergeConflict>)> {
        match (base, current, new) {
            // No changes
            (Some(b), Some(c), Some(n)) if b == c && c == n => Ok((Some(b.clone()), None)),

            // Only current changed
            (Some(b), Some(c), Some(n)) if b == n && b != c => Ok((Some(c.clone()), None)),

            // Only new changed
            (Some(b), Some(c), Some(n)) if b == c && b != n => Ok((Some(n.clone()), None)),

            // Both changed the same way
            (Some(b), Some(c), Some(n)) if c == n && b != c => Ok((Some(c.clone()), None)),

            // Both changed differently - conflict
            (Some(b), Some(c), Some(n)) if b != c && b != n && c != n => {
                let conflict = MergeConflict {
                    path,
                    base_value: Some(b.clone()),
                    current_value: Some(c.clone()),
                    new_value: Some(n.clone()),
                    conflict_type: MergeConflictType::ModificationConflict,
                };
                Ok((Some(c.clone()), Some(conflict)))
            }

            // Current added, new removed - conflict
            (None, Some(c), None) => {
                let conflict = MergeConflict {
                    path,
                    base_value: None,
                    current_value: Some(c.clone()),
                    new_value: None,
                    conflict_type: MergeConflictType::AddRemoveConflict,
                };
                Ok((Some(c.clone()), Some(conflict)))
            }

            // Current removed, new added - conflict
            (None, None, Some(n)) => {
                let conflict = MergeConflict {
                    path,
                    base_value: None,
                    current_value: None,
                    new_value: Some(n.clone()),
                    conflict_type: MergeConflictType::AddRemoveConflict,
                };
                Ok((Some(n.clone()), Some(conflict)))
            }

            // Both added (same value)
            (None, Some(c), Some(n)) if c == n => Ok((Some(c.clone()), None)),

            // Both added (different values) - conflict
            (None, Some(c), Some(n)) if c != n => {
                let conflict = MergeConflict {
                    path,
                    base_value: None,
                    current_value: Some(c.clone()),
                    new_value: Some(n.clone()),
                    conflict_type: MergeConflictType::AddAddConflict,
                };
                Ok((Some(c.clone()), Some(conflict)))
            }

            // Both removed
            (Some(_), None, None) => Ok((None, None)),

            // Current removed, new unchanged
            (Some(b), None, Some(n)) if b == n => Ok((None, None)),

            // Current unchanged, new removed
            (Some(b), Some(c), None) if b == c => Ok((None, None)),

            // Current removed, new changed
            (Some(_), None, Some(n)) => {
                let conflict = MergeConflict {
                    path,
                    base_value: base.cloned(),
                    current_value: None,
                    new_value: Some(n.clone()),
                    conflict_type: MergeConflictType::AddRemoveConflict,
                };
                Ok((Some(n.clone()), Some(conflict)))
            }

            // Current changed, new removed
            (Some(_), Some(c), None) => {
                let conflict = MergeConflict {
                    path,
                    base_value: base.cloned(),
                    current_value: Some(c.clone()),
                    new_value: None,
                    conflict_type: MergeConflictType::AddRemoveConflict,
                };
                Ok((Some(c.clone()), Some(conflict)))
            }

            // Only current exists
            (None, Some(c), None) => Ok((Some(c.clone()), None)),

            // Only new exists
            (None, None, Some(n)) => Ok((Some(n.clone()), None)),

            // Only base exists (removed by both)
            (Some(_), None, None) => Ok((None, None)),

            _ => Ok((None, None)),
        }
    }

    /// Apply automatic resolution rules
    pub fn apply_automatic_resolutions(
        result: &mut ThreeWayMergeResult,
    ) -> MetadataResult<()> {
        let mut resolved_conflicts = Vec::new();

        for conflict in &result.conflicts {
            let strategy = Self::determine_resolution_strategy(conflict);

            match strategy {
                MergeResolutionStrategy::Manual => {
                    // Cannot auto-resolve
                }
                _ => {
                    Self::apply_resolution(&mut result.merged, conflict, strategy)?;
                    result.resolutions.insert(conflict.path.clone(), strategy);
                    resolved_conflicts.push(conflict.clone());
                }
            }
        }

        // Remove resolved conflicts
        result.conflicts.retain(|c| !resolved_conflicts.iter().any(|rc| rc.path == c.path));
        result.success = result.conflicts.is_empty();

        Ok(())
    }

    /// Determine resolution strategy for a conflict
    fn determine_resolution_strategy(conflict: &MergeConflict) -> MergeResolutionStrategy {
        match conflict.conflict_type {
            // Additive changes can be merged
            MergeConflictType::AddAddConflict => {
                if Self::is_array_like(&conflict.current_value)
                    && Self::is_array_like(&conflict.new_value)
                {
                    MergeResolutionStrategy::MergeArrays
                } else if Self::is_object_like(&conflict.current_value)
                    && Self::is_object_like(&conflict.new_value)
                {
                    MergeResolutionStrategy::MergeObjects
                } else {
                    MergeResolutionStrategy::Manual
                }
            }

            // Removal conflicts require manual resolution
            MergeConflictType::AddRemoveConflict => MergeResolutionStrategy::Manual,

            // Modification conflicts require manual resolution
            MergeConflictType::ModificationConflict => MergeResolutionStrategy::Manual,

            // Type mismatches require manual resolution
            MergeConflictType::TypeMismatch => MergeResolutionStrategy::Manual,

            // Remove-remove is not a conflict
            MergeConflictType::RemoveRemoveConflict => MergeResolutionStrategy::UseCurrent,
        }
    }

    /// Apply a resolution strategy
    fn apply_resolution(
        merged: &mut VersionedMetadata,
        conflict: &MergeConflict,
        strategy: MergeResolutionStrategy,
    ) -> MetadataResult<()> {
        match strategy {
            MergeResolutionStrategy::UseCurrent => {
                if let Some(val) = &conflict.current_value {
                    merged.content.insert(conflict.path.clone(), val.clone());
                } else {
                    merged.content.remove(&conflict.path);
                }
            }

            MergeResolutionStrategy::UseNew => {
                if let Some(val) = &conflict.new_value {
                    merged.content.insert(conflict.path.clone(), val.clone());
                } else {
                    merged.content.remove(&conflict.path);
                }
            }

            MergeResolutionStrategy::UseBase => {
                if let Some(val) = &conflict.base_value {
                    merged.content.insert(conflict.path.clone(), val.clone());
                } else {
                    merged.content.remove(&conflict.path);
                }
            }

            MergeResolutionStrategy::MergeArrays => {
                if let (Some(Value::Array(curr)), Some(Value::Array(new))) =
                    (&conflict.current_value, &conflict.new_value)
                {
                    let mut merged_array = curr.clone();
                    for item in new {
                        if !merged_array.contains(item) {
                            merged_array.push(item.clone());
                        }
                    }
                    merged
                        .content
                        .insert(conflict.path.clone(), Value::Array(merged_array));
                }
            }

            MergeResolutionStrategy::MergeObjects => {
                if let (Some(Value::Object(curr)), Some(Value::Object(new))) =
                    (&conflict.current_value, &conflict.new_value)
                {
                    let mut merged_obj = curr.clone();
                    for (key, val) in new {
                        merged_obj.insert(key.clone(), val.clone());
                    }
                    merged
                        .content
                        .insert(conflict.path.clone(), Value::Object(merged_obj));
                }
            }

            MergeResolutionStrategy::Manual => {
                // No automatic resolution
            }
        }

        Ok(())
    }

    /// Check if value is array-like
    fn is_array_like(val: &Option<Value>) -> bool {
        matches!(val, Some(Value::Array(_)))
    }

    /// Check if value is object-like
    fn is_object_like(val: &Option<Value>) -> bool {
        matches!(val, Some(Value::Object(_)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn create_metadata(name: &str, version: &str) -> VersionedMetadata {
        let mut content = HashMap::new();
        content.insert("name".to_string(), json!(name));
        content.insert("version".to_string(), json!(version));
        VersionedMetadata::new(content)
    }

    #[test]
    fn test_no_conflicts() {
        let base = create_metadata("test", "1.0");
        let current = create_metadata("test", "1.0");
        let new = create_metadata("test", "1.0");

        let result = MergeConflictResolver::three_way_merge(&base, &current, &new).unwrap();
        assert!(result.success);
        assert_eq!(result.conflicts.len(), 0);
    }

    #[test]
    fn test_only_current_changed() {
        let base = create_metadata("test", "1.0");
        let current = create_metadata("test-updated", "1.0");
        let new = create_metadata("test", "1.0");

        let result = MergeConflictResolver::three_way_merge(&base, &current, &new).unwrap();
        assert!(result.success);
        assert_eq!(result.conflicts.len(), 0);
        assert_eq!(
            result.merged.content.get("name"),
            Some(&json!("test-updated"))
        );
    }

    #[test]
    fn test_only_new_changed() {
        let base = create_metadata("test", "1.0");
        let current = create_metadata("test", "1.0");
        let new = create_metadata("test", "2.0");

        let result = MergeConflictResolver::three_way_merge(&base, &current, &new).unwrap();
        assert!(result.success);
        assert_eq!(result.conflicts.len(), 0);
        assert_eq!(
            result.merged.content.get("version"),
            Some(&json!("2.0"))
        );
    }

    #[test]
    fn test_both_changed_same_way() {
        let base = create_metadata("test", "1.0");
        let current = create_metadata("test-updated", "1.0");
        let new = create_metadata("test-updated", "1.0");

        let result = MergeConflictResolver::three_way_merge(&base, &current, &new).unwrap();
        assert!(result.success);
        assert_eq!(result.conflicts.len(), 0);
    }

    #[test]
    fn test_modification_conflict() {
        let base = create_metadata("test", "1.0");
        let current = create_metadata("test-v1", "1.0");
        let new = create_metadata("test-v2", "1.0");

        let result = MergeConflictResolver::three_way_merge(&base, &current, &new).unwrap();
        assert!(!result.success);
        assert_eq!(result.conflicts.len(), 1);
        assert_eq!(
            result.conflicts[0].conflict_type,
            MergeConflictType::ModificationConflict
        );
    }

    #[test]
    fn test_add_remove_conflict() {
        let mut base_content = HashMap::new();
        base_content.insert("name".to_string(), json!("test"));
        let base = VersionedMetadata::new(base_content);

        let mut current_content = HashMap::new();
        current_content.insert("name".to_string(), json!("test"));
        current_content.insert("description".to_string(), json!("A test project"));
        let current = VersionedMetadata::new(current_content);

        let mut new_content = HashMap::new();
        new_content.insert("name".to_string(), json!("test"));
        let new = VersionedMetadata::new(new_content);

        let result = MergeConflictResolver::three_way_merge(&base, &current, &new).unwrap();
        assert!(!result.success);
        assert_eq!(result.conflicts.len(), 1);
        assert_eq!(
            result.conflicts[0].conflict_type,
            MergeConflictType::AddRemoveConflict
        );
    }
}
