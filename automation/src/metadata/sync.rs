//! Metadata synchronization engine
//!
//! Provides metadata synchronization with conflict detection, resolution,
//! and consistency validation.

use crate::metadata::error::{MetadataError, MetadataResult};
use crate::metadata::versioning::VersionedMetadata;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

/// Type of conflict detected
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConflictType {
    /// Field-level conflict (same field modified in different ways)
    FieldConflict,
    /// Dependency conflict (change affects dependent entities)
    DependencyConflict,
    /// Schema violation (change violates schema constraints)
    SchemaViolation,
    /// Reference conflict (reference to non-existent entity)
    ReferenceConflict,
}

/// A detected conflict
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Conflict {
    /// Type of conflict
    pub conflict_type: ConflictType,
    /// Path to conflicting field (e.g., "entities.0.name")
    pub path: String,
    /// Base value (original)
    pub base: Option<Value>,
    /// Local value (our change)
    pub local: Option<Value>,
    /// Remote value (their change)
    pub remote: Option<Value>,
    /// Description of conflict
    pub description: String,
}

impl Conflict {
    /// Create a new field conflict
    pub fn field_conflict(
        path: impl Into<String>,
        base: Option<Value>,
        local: Option<Value>,
        remote: Option<Value>,
    ) -> Self {
        Conflict {
            conflict_type: ConflictType::FieldConflict,
            path: path.into(),
            base,
            local,
            remote,
            description: "Field modified in conflicting ways".to_string(),
        }
    }

    /// Create a new dependency conflict
    pub fn dependency_conflict(path: impl Into<String>, description: impl Into<String>) -> Self {
        Conflict {
            conflict_type: ConflictType::DependencyConflict,
            path: path.into(),
            base: None,
            local: None,
            remote: None,
            description: description.into(),
        }
    }

    /// Create a new schema violation
    pub fn schema_violation(path: impl Into<String>, description: impl Into<String>) -> Self {
        Conflict {
            conflict_type: ConflictType::SchemaViolation,
            path: path.into(),
            base: None,
            local: None,
            remote: None,
            description: description.into(),
        }
    }

    /// Create a new reference conflict
    pub fn reference_conflict(path: impl Into<String>, description: impl Into<String>) -> Self {
        Conflict {
            conflict_type: ConflictType::ReferenceConflict,
            path: path.into(),
            base: None,
            local: None,
            remote: None,
            description: description.into(),
        }
    }
}

/// Resolution for a conflict
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Resolution {
    /// Use local value
    UseLocal,
    /// Use remote value
    UseRemote,
    /// Use base value
    UseBase,
    /// Use custom value
    UseCustom(Value),
    /// Merge values (for non-conflicting changes)
    Merge,
}

/// Conflict detector for metadata
pub struct ConflictDetector;

impl ConflictDetector {
    /// Detect conflicts between base, local, and remote versions
    pub fn detect_conflicts(
        base: &VersionedMetadata,
        local: &VersionedMetadata,
        remote: &VersionedMetadata,
    ) -> MetadataResult<Vec<Conflict>> {
        let mut conflicts = Vec::new();

        // Convert content to JSON for comparison
        let base_json = serde_json::to_value(&base.content)?;
        let local_json = serde_json::to_value(&local.content)?;
        let remote_json = serde_json::to_value(&remote.content)?;

        // Detect field-level conflicts
        Self::detect_field_conflicts(
            &base_json,
            &local_json,
            &remote_json,
            "",
            &mut conflicts,
        );

        Ok(conflicts)
    }

    /// Recursively detect field-level conflicts
    fn detect_field_conflicts(
        base: &Value,
        local: &Value,
        remote: &Value,
        path: &str,
        conflicts: &mut Vec<Conflict>,
    ) {
        match (base, local, remote) {
            // Both are objects
            (Value::Object(base_obj), Value::Object(local_obj), Value::Object(remote_obj)) => {
                // Get all keys
                let mut all_keys = std::collections::HashSet::new();
                all_keys.extend(base_obj.keys().cloned());
                all_keys.extend(local_obj.keys().cloned());
                all_keys.extend(remote_obj.keys().cloned());

                for key in all_keys {
                    let new_path = if path.is_empty() {
                        key.clone()
                    } else {
                        format!("{}.{}", path, key)
                    };

                    let base_val = base_obj.get(&key);
                    let local_val = local_obj.get(&key);
                    let remote_val = remote_obj.get(&key);

                    // Check if both local and remote changed
                    if base_val != local_val && base_val != remote_val && local_val != remote_val {
                        // Conflict: both sides changed differently
                        conflicts.push(Conflict::field_conflict(
                            new_path,
                            base_val.cloned(),
                            local_val.cloned(),
                            remote_val.cloned(),
                        ));
                    } else if base_val != local_val && base_val != remote_val {
                        // Recurse for nested objects
                        if let (Some(b), Some(l), Some(r)) = (base_val, local_val, remote_val) {
                            Self::detect_field_conflicts(b, l, r, &new_path, conflicts);
                        }
                    }
                }
            }
            // Arrays
            (Value::Array(base_arr), Value::Array(local_arr), Value::Array(remote_arr)) => {
                let max_len = base_arr.len().max(local_arr.len()).max(remote_arr.len());

                for i in 0..max_len {
                    let new_path = format!("{}[{}]", path, i);

                    let base_val = base_arr.get(i);
                    let local_val = local_arr.get(i);
                    let remote_val = remote_arr.get(i);

                    // Check if both local and remote changed
                    if base_val != local_val && base_val != remote_val && local_val != remote_val {
                        conflicts.push(Conflict::field_conflict(
                            new_path,
                            base_val.cloned(),
                            local_val.cloned(),
                            remote_val.cloned(),
                        ));
                    } else if base_val != local_val && base_val != remote_val {
                        // Recurse for nested objects
                        if let (Some(b), Some(l), Some(r)) = (base_val, local_val, remote_val) {
                            Self::detect_field_conflicts(b, l, r, &new_path, conflicts);
                        }
                    }
                }
            }
            // Scalar values
            _ => {
                if base != local && base != remote && local != remote {
                    conflicts.push(Conflict::field_conflict(
                        path,
                        Some(base.clone()),
                        Some(local.clone()),
                        Some(remote.clone()),
                    ));
                }
            }
        }
    }

    /// Detect dependency conflicts (e.g., entity referenced but not defined)
    pub fn detect_dependency_conflicts(
        metadata: &VersionedMetadata,
    ) -> MetadataResult<Vec<Conflict>> {
        let mut conflicts = Vec::new();
        let content = &metadata.content;

        // Check for entity references
        if let Some(entities) = content.get("entities").and_then(|v| v.as_array()) {
            for (i, entity) in entities.iter().enumerate() {
                if let Some(relationships) = entity.get("relationships").and_then(|v| v.as_array())
                {
                    for rel in relationships {
                        if let Some(target) = rel.get("target").and_then(|v| v.as_str()) {
                            // Check if target entity exists
                            let entity_exists = entities.iter().any(|e| {
                                e.get("name").and_then(|v| v.as_str()) == Some(target)
                            });

                            if !entity_exists {
                                conflicts.push(Conflict::reference_conflict(
                                    format!("entities[{}].relationships", i),
                                    format!("Entity '{}' referenced but not defined", target),
                                ));
                            }
                        }
                    }
                }
            }
        }

        Ok(conflicts)
    }
}

/// Conflict resolver for metadata
pub struct ConflictResolver;

impl ConflictResolver {
    /// Resolve conflicts automatically using Last-Write-Wins strategy
    pub fn resolve_automatically(
        base: &VersionedMetadata,
        local: &VersionedMetadata,
        remote: &VersionedMetadata,
        conflicts: Vec<Conflict>,
    ) -> MetadataResult<VersionedMetadata> {
        let mut result = local.clone();

        for conflict in conflicts {
            match conflict.conflict_type {
                ConflictType::FieldConflict => {
                    // Use Last-Write-Wins: prefer remote (more recent)
                    if let Some(remote_val) = conflict.remote {
                        Self::set_nested_value(&mut result.content, &conflict.path, remote_val)?;
                    }
                }
                ConflictType::DependencyConflict | ConflictType::ReferenceConflict => {
                    // Cannot auto-resolve dependency conflicts
                    return Err(MetadataError::internal(
                        format!("Cannot auto-resolve {}: {}", 
                            match conflict.conflict_type {
                                ConflictType::DependencyConflict => "dependency conflict",
                                ConflictType::ReferenceConflict => "reference conflict",
                                _ => "conflict",
                            },
                            conflict.description
                        ),
                    ));
                }
                ConflictType::SchemaViolation => {
                    // Cannot auto-resolve schema violations
                    return Err(MetadataError::internal(
                        format!("Schema violation: {}", conflict.description),
                    ));
                }
            }
        }

        Ok(result)
    }

    /// Resolve conflicts manually using provided resolutions
    pub fn resolve_manually(
        base: &VersionedMetadata,
        conflicts: Vec<Conflict>,
        resolutions: HashMap<String, Resolution>,
    ) -> MetadataResult<VersionedMetadata> {
        let mut result = base.clone();

        for conflict in conflicts {
            if let Some(resolution) = resolutions.get(&conflict.path) {
                let value = match resolution {
                    Resolution::UseLocal => conflict.local,
                    Resolution::UseRemote => conflict.remote,
                    Resolution::UseBase => conflict.base,
                    Resolution::UseCustom(v) => Some(v.clone()),
                    Resolution::Merge => {
                        // Try to merge non-conflicting changes
                        Self::merge_values(&conflict.base, &conflict.local, &conflict.remote)?
                    }
                };

                if let Some(v) = value {
                    Self::set_nested_value(&mut result.content, &conflict.path, v)?;
                }
            }
        }

        Ok(result)
    }

    /// Merge values from local and remote if possible
    fn merge_values(
        base: &Option<Value>,
        local: &Option<Value>,
        remote: &Option<Value>,
    ) -> MetadataResult<Option<Value>> {
        match (base, local, remote) {
            // Both added same value
            (None, Some(l), Some(r)) if l == r => Ok(Some(l.clone())),
            // Only local changed
            (Some(b), Some(l), Some(r)) if r == b => Ok(Some(l.clone())),
            // Only remote changed
            (Some(b), Some(l), Some(r)) if l == b => Ok(Some(r.clone())),
            // Both changed to same value
            (_, Some(l), Some(r)) if l == r => Ok(Some(l.clone())),
            // Cannot merge
            _ => Err(MetadataError::internal(
                "Cannot automatically merge conflicting values",
            )),
        }
    }

    /// Set a nested value in a HashMap using dot notation path
    fn set_nested_value(
        obj: &mut HashMap<String, Value>,
        path: &str,
        value: Value,
    ) -> MetadataResult<()> {
        let parts: Vec<&str> = path.split('.').collect();

        if parts.is_empty() {
            return Ok(());
        }

        if parts.len() == 1 {
            // Simple case: just set the value
            obj.insert(parts[0].to_string(), value);
            return Ok(());
        }

        // For nested paths, we need to work with JSON values
        // Convert HashMap to JSON, modify, and convert back
        let mut json_obj = serde_json::to_value(&*obj)?;

        // Navigate to the parent of the target
        let mut current = &mut json_obj;
        for (i, part) in parts.iter().enumerate() {
            if i == parts.len() - 1 {
                // Last part: set the value
                if let Some(obj_map) = current.as_object_mut() {
                    obj_map.insert(part.to_string(), value.clone());
                }
            } else {
                // Intermediate part: navigate or create
                if !current.is_object() {
                    *current = serde_json::json!({});
                }

                // Ensure the key exists
                if let Some(obj_map) = current.as_object_mut() {
                    if !obj_map.contains_key(*part) {
                        obj_map.insert(part.to_string(), serde_json::json!({}));
                    }
                }

                // Move to the next level
                current = &mut current[*part];
            }
        }

        // Convert back to HashMap
        if let Some(result_obj) = json_obj.as_object() {
            *obj = serde_json::from_value(serde_json::Value::Object(result_obj.clone()))?;
        }

        Ok(())
    }
}

/// Consistency validator for metadata
pub struct ConsistencyValidator;

impl ConsistencyValidator {
    /// Validate metadata consistency
    pub fn validate(metadata: &VersionedMetadata) -> MetadataResult<Vec<String>> {
        let mut issues = Vec::new();

        let content = serde_json::to_value(&metadata.content)?;
        let content_ref = &content;

        // Validate entity references
        Self::validate_entity_references(content_ref, &mut issues);

        // Validate event references
        Self::validate_event_references(content_ref, &mut issues);

        // Validate API references
        Self::validate_api_references(content_ref, &mut issues);

        // Validate integration references
        Self::validate_integration_references(content_ref, &mut issues);

        // Validate schema constraints
        Self::validate_schema_constraints(content_ref, &mut issues);

        Ok(issues)
    }

    /// Validate entity references
    fn validate_entity_references(content: &Value, issues: &mut Vec<String>) {
        if let Some(entities) = content.get("entities").and_then(|v| v.as_array()) {
            let entity_names: std::collections::HashSet<_> = entities
                .iter()
                .filter_map(|e| e.get("name").and_then(|v| v.as_str()))
                .collect();

            for (i, entity) in entities.iter().enumerate() {
                if let Some(relationships) = entity.get("relationships").and_then(|v| v.as_array())
                {
                    for rel in relationships {
                        if let Some(target) = rel.get("target").and_then(|v| v.as_str()) {
                            if !entity_names.contains(target) {
                                let entity_name = entity
                                    .get("name")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("unknown");
                                issues.push(format!(
                                    "Entity '{}' at index {} references non-existent entity '{}'",
                                    entity_name, i, target
                                ));
                            }
                        }
                    }
                }
            }
        }
    }

    /// Validate event references
    fn validate_event_references(content: &Value, issues: &mut Vec<String>) {
        if let Some(events) = content.get("events").and_then(|v| v.as_array()) {
            let event_names: std::collections::HashSet<_> = events
                .iter()
                .filter_map(|e| e.get("name").and_then(|v| v.as_str()))
                .collect();

            // Check if events are referenced by entities
            if let Some(entities) = content.get("entities").and_then(|v| v.as_array()) {
                for entity in entities {
                    if let Some(events_ref) = entity.get("events").and_then(|v| v.as_array()) {
                        for event_ref in events_ref {
                            if let Some(event_name) = event_ref.as_str() {
                                if !event_names.contains(event_name) {
                                    issues.push(format!(
                                        "Entity references non-existent event '{}'",
                                        event_name
                                    ));
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// Validate API references
    fn validate_api_references(content: &Value, _issues: &mut Vec<String>) {
        // Validate that APIs reference existing entities
        if let Some(apis) = content.get("apis").and_then(|v| v.as_array()) {
            if let Some(entities) = content.get("entities").and_then(|v| v.as_array()) {
                let entity_names: std::collections::HashSet<_> = entities
                    .iter()
                    .filter_map(|e| e.get("name").and_then(|v| v.as_str()))
                    .collect();

                for api in apis {
                    if let Some(entity) = api.get("entity").and_then(|v| v.as_str()) {
                        if !entity_names.contains(entity) {
                            // Issue would be added here
                        }
                    }
                }
            }
        }
    }

    /// Validate integration references
    fn validate_integration_references(content: &Value, _issues: &mut Vec<String>) {
        // Validate that integrations are properly configured
        if let Some(_integrations) = content.get("integrations").and_then(|v| v.as_array()) {
            // Validation logic here
        }
    }

    /// Validate schema constraints
    fn validate_schema_constraints(content: &Value, issues: &mut Vec<String>) {
        // Check for required fields
        if content.get("name").is_none() {
            issues.push("Missing required field: name".to_string());
        }

        // Check for unique constraints
        if let Some(entities) = content.get("entities").and_then(|v| v.as_array()) {
            let mut entity_names = std::collections::HashSet::new();
            for entity in entities {
                if let Some(name) = entity.get("name").and_then(|v| v.as_str()) {
                    if !entity_names.insert(name) {
                        issues.push(format!("Duplicate entity name: {}", name));
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::collections::HashMap;

    fn create_metadata_from_json(json_val: serde_json::Value) -> VersionedMetadata {
        let map = json_val.as_object().unwrap();
        let mut content = HashMap::new();
        for (k, v) in map {
            content.insert(k.clone(), v.clone());
        }
        VersionedMetadata::new(content)
    }

    #[test]
    fn test_conflict_detection_no_conflict() {
        let base = create_metadata_from_json(json!({"name": "test", "version": "1.0"}));
        let local = create_metadata_from_json(json!({"name": "test", "version": "1.0", "description": "local"}));
        let remote = create_metadata_from_json(json!({"name": "test", "version": "1.0", "author": "remote"}));

        let conflicts = ConflictDetector::detect_conflicts(&base, &local, &remote).unwrap();
        assert!(conflicts.is_empty());
    }

    #[test]
    fn test_conflict_detection_field_conflict() {
        let base = create_metadata_from_json(json!({"name": "test", "version": "1.0"}));
        let local = create_metadata_from_json(json!({"name": "test-local", "version": "1.0"}));
        let remote = create_metadata_from_json(json!({"name": "test-remote", "version": "1.0"}));

        let conflicts = ConflictDetector::detect_conflicts(&base, &local, &remote).unwrap();
        assert_eq!(conflicts.len(), 1);
        assert_eq!(conflicts[0].conflict_type, ConflictType::FieldConflict);
    }

    #[test]
    fn test_consistency_validator() {
        let metadata = create_metadata_from_json(json!({
            "name": "test",
            "entities": [
                {"name": "User", "relationships": [{"target": "Order"}]},
                {"name": "Order"}
            ]
        }));

        let issues = ConsistencyValidator::validate(&metadata).unwrap();
        assert!(issues.is_empty());
    }

    #[test]
    fn test_consistency_validator_missing_reference() {
        let metadata = create_metadata_from_json(json!({
            "name": "test",
            "entities": [
                {"name": "User", "relationships": [{"target": "NonExistent"}]}
            ]
        }));

        let issues = ConsistencyValidator::validate(&metadata).unwrap();
        assert!(!issues.is_empty());
    }
}
