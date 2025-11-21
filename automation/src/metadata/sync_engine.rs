//! Metadata synchronization engine
//!
//! Orchestrates metadata synchronization with conflict detection, resolution,
//! consistency validation, and audit trail recording.

use crate::metadata::audit_trail::{AuditEntry, AuditTrail};
use crate::metadata::error::MetadataResult;
use crate::metadata::store::MetadataStore;
use crate::metadata::sync::{
    Conflict, ConflictDetector, ConflictResolver, ConsistencyValidator, Resolution,
};
use crate::metadata::versioning::VersionedMetadata;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// Metadata synchronization engine
pub struct MetadataSyncEngine {
    /// Underlying metadata store
    store: Arc<RwLock<Box<dyn MetadataStore>>>,

    /// Audit trail for recording changes
    audit_trail: Arc<RwLock<AuditTrail>>,
}

impl MetadataSyncEngine {
    /// Create a new metadata synchronization engine
    pub fn new(store: Box<dyn MetadataStore>, audit_trail: AuditTrail) -> Self {
        MetadataSyncEngine {
            store: Arc::new(RwLock::new(store)),
            audit_trail: Arc::new(RwLock::new(audit_trail)),
        }
    }

    /// Synchronize metadata with conflict detection and resolution
    pub fn sync_metadata(
        &self,
        project_id: &str,
        new_metadata: VersionedMetadata,
        actor: &str,
        reason: &str,
    ) -> MetadataResult<()> {
        // 1. Read current metadata (if it exists)
        let store = self.store.read().map_err(|_| {
            crate::metadata::error::MetadataError::transaction_failed(
                "Failed to acquire store lock",
            )
        })?;

        let current = match store.read(project_id) {
            Ok(metadata) => metadata,
            Err(_) => {
                // First sync - no current metadata exists
                drop(store);
                
                // 4. Validate consistency
                let consistency_issues = ConsistencyValidator::validate(&new_metadata)?;
                if !consistency_issues.is_empty() {
                    return Err(crate::metadata::error::MetadataError::invalid(format!(
                        "Consistency validation failed: {}",
                        consistency_issues.join("; ")
                    )));
                }

                // 5. Commit to store
                let mut store = self.store.write().map_err(|_| {
                    crate::metadata::error::MetadataError::transaction_failed(
                        "Failed to acquire store lock",
                    )
                })?;

                store.write(project_id, new_metadata.clone())?;
                drop(store);

                // 6. Record in audit trail
                let entry = AuditEntry::new(0, "sync_metadata", project_id)
                    .with_actor(actor)
                    .with_reason(reason)
                    .with_after(serde_json::to_value(&new_metadata.content)?);

                let mut audit_trail = self.audit_trail.write().map_err(|_| {
                    crate::metadata::error::MetadataError::transaction_failed(
                        "Failed to acquire audit trail lock",
                    )
                })?;

                audit_trail.record(entry)?;

                return Ok(());
            }
        };
        drop(store);

        // 2. Detect conflicts
        let conflicts = ConflictDetector::detect_conflicts(&current, &new_metadata, &new_metadata)?;

        // 3. Resolve conflicts automatically
        let resolved = if conflicts.is_empty() {
            new_metadata
        } else {
            ConflictResolver::resolve_automatically(
                &current,
                &new_metadata,
                &new_metadata,
                conflicts,
            )?
        };

        // 4. Validate consistency
        let consistency_issues = ConsistencyValidator::validate(&resolved)?;
        if !consistency_issues.is_empty() {
            return Err(crate::metadata::error::MetadataError::invalid(format!(
                "Consistency validation failed: {}",
                consistency_issues.join("; ")
            )));
        }

        // 5. Commit to store
        let mut store = self.store.write().map_err(|_| {
            crate::metadata::error::MetadataError::transaction_failed(
                "Failed to acquire store lock",
            )
        })?;

        store.write(project_id, resolved.clone())?;
        drop(store);

        // 6. Record in audit trail
        let entry = AuditEntry::new(0, "sync_metadata", project_id)
            .with_actor(actor)
            .with_reason(reason)
            .with_before(serde_json::to_value(&current.content)?)
            .with_after(serde_json::to_value(&resolved.content)?);

        let mut audit_trail = self.audit_trail.write().map_err(|_| {
            crate::metadata::error::MetadataError::transaction_failed(
                "Failed to acquire audit trail lock",
            )
        })?;

        audit_trail.record(entry)?;

        Ok(())
    }

    /// Synchronize metadata with manual conflict resolution
    pub fn sync_metadata_with_resolution(
        &self,
        project_id: &str,
        _new_metadata: VersionedMetadata,
        conflicts: Vec<Conflict>,
        resolutions: HashMap<String, Resolution>,
        actor: &str,
        reason: &str,
    ) -> MetadataResult<()> {
        // 1. Read current metadata
        let store = self.store.read().map_err(|_| {
            crate::metadata::error::MetadataError::transaction_failed(
                "Failed to acquire store lock",
            )
        })?;

        let current = store.read(project_id)?;
        drop(store);

        // 2. Resolve conflicts manually
        let resolved = ConflictResolver::resolve_manually(&current, conflicts, resolutions)?;

        // 3. Validate consistency
        let consistency_issues = ConsistencyValidator::validate(&resolved)?;
        if !consistency_issues.is_empty() {
            return Err(crate::metadata::error::MetadataError::invalid(format!(
                "Consistency validation failed: {}",
                consistency_issues.join("; ")
            )));
        }

        // 4. Commit to store
        let mut store = self.store.write().map_err(|_| {
            crate::metadata::error::MetadataError::transaction_failed(
                "Failed to acquire store lock",
            )
        })?;

        store.write(project_id, resolved.clone())?;
        drop(store);

        // 5. Record in audit trail
        let entry = AuditEntry::new(0, "sync_metadata_with_resolution", project_id)
            .with_actor(actor)
            .with_reason(reason)
            .with_before(serde_json::to_value(&current.content)?)
            .with_after(serde_json::to_value(&resolved.content)?);

        let mut audit_trail = self.audit_trail.write().map_err(|_| {
            crate::metadata::error::MetadataError::transaction_failed(
                "Failed to acquire audit trail lock",
            )
        })?;

        audit_trail.record(entry)?;

        Ok(())
    }

    /// Detect conflicts between current and new metadata
    pub fn detect_conflicts(
        &self,
        project_id: &str,
        new_metadata: &VersionedMetadata,
    ) -> MetadataResult<Vec<Conflict>> {
        let store = self.store.read().map_err(|_| {
            crate::metadata::error::MetadataError::transaction_failed(
                "Failed to acquire store lock",
            )
        })?;

        let current = store.read(project_id)?;
        drop(store);

        ConflictDetector::detect_conflicts(&current, new_metadata, new_metadata)
    }

    /// Validate metadata consistency
    pub fn validate_consistency(
        &self,
        metadata: &VersionedMetadata,
    ) -> MetadataResult<Vec<String>> {
        ConsistencyValidator::validate(metadata)
    }

    /// Get audit trail entries for a project
    pub fn get_audit_entries(&self, project_id: &str) -> MetadataResult<Vec<AuditEntry>> {
        let audit_trail = self.audit_trail.read().map_err(|_| {
            crate::metadata::error::MetadataError::transaction_failed(
                "Failed to acquire audit trail lock",
            )
        })?;

        Ok(audit_trail
            .entries_for_resource(project_id)
            .into_iter()
            .cloned()
            .collect())
    }

    /// Get all audit trail entries
    pub fn get_all_audit_entries(&self) -> MetadataResult<Vec<AuditEntry>> {
        let audit_trail = self.audit_trail.read().map_err(|_| {
            crate::metadata::error::MetadataError::transaction_failed(
                "Failed to acquire audit trail lock",
            )
        })?;

        Ok(audit_trail.all_entries().to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metadata::FileMetadataStore;

    use tempfile::TempDir;

    #[test]
    fn test_sync_engine_creation() {
        let temp_dir = TempDir::new().unwrap();
        let store: Box<dyn MetadataStore> =
            Box::new(FileMetadataStore::new(temp_dir.path()).unwrap());
        let audit_trail = AuditTrail::new(temp_dir.path().join("audit.jsonl")).unwrap();
        let _engine = MetadataSyncEngine::new(store, audit_trail);
        // Engine created successfully
    }

    #[test]
    fn test_sync_metadata_no_conflicts() {
        let temp_dir = TempDir::new().unwrap();
        let store: Box<dyn MetadataStore> =
            Box::new(FileMetadataStore::new(temp_dir.path()).unwrap());
        let audit_trail = AuditTrail::new(temp_dir.path().join("audit.jsonl")).unwrap();
        let engine = MetadataSyncEngine::new(store, audit_trail);

        let mut content = std::collections::HashMap::new();
        content.insert(
            "name".to_string(),
            serde_json::Value::String("test".to_string()),
        );
        content.insert(
            "version".to_string(),
            serde_json::Value::String("1.0".to_string()),
        );
        let metadata = VersionedMetadata::new(content);

        engine
            .sync_metadata("project1", metadata, "user1", "Initial sync")
            .unwrap();

        let entries = engine.get_audit_entries("project1").unwrap();
        assert_eq!(entries.len(), 1);
    }

    #[test]
    fn test_sync_metadata_consistency_validation() {
        let temp_dir = TempDir::new().unwrap();
        let store: Box<dyn MetadataStore> =
            Box::new(FileMetadataStore::new(temp_dir.path()).unwrap());
        let audit_trail = AuditTrail::new(temp_dir.path().join("audit.jsonl")).unwrap();
        let engine = MetadataSyncEngine::new(store, audit_trail);

        // Metadata with missing reference
        let mut content = std::collections::HashMap::new();
        content.insert(
            "name".to_string(),
            serde_json::Value::String("test".to_string()),
        );
        let mut entity = std::collections::HashMap::new();
        entity.insert(
            "name".to_string(),
            serde_json::Value::String("User".to_string()),
        );
        let mut rel = std::collections::HashMap::new();
        rel.insert(
            "target".to_string(),
            serde_json::Value::String("NonExistent".to_string()),
        );
        entity.insert(
            "relationships".to_string(),
            serde_json::Value::Array(vec![serde_json::Value::Object(serde_json::Map::from_iter(
                rel,
            ))]),
        );
        content.insert(
            "entities".to_string(),
            serde_json::Value::Array(vec![serde_json::Value::Object(serde_json::Map::from_iter(
                entity,
            ))]),
        );
        let metadata = VersionedMetadata::new(content);

        let result =
            engine.sync_metadata("project1", metadata, "user1", "Sync with invalid reference");
        assert!(result.is_err());
    }

    #[test]
    fn test_detect_conflicts() {
        let temp_dir = TempDir::new().unwrap();
        let store: Box<dyn MetadataStore> =
            Box::new(FileMetadataStore::new(temp_dir.path()).unwrap());
        let audit_trail = AuditTrail::new(temp_dir.path().join("audit.jsonl")).unwrap();
        let engine = MetadataSyncEngine::new(store, audit_trail);

        // First, write initial metadata
        let mut initial_content = std::collections::HashMap::new();
        initial_content.insert(
            "name".to_string(),
            serde_json::Value::String("test".to_string()),
        );
        initial_content.insert(
            "version".to_string(),
            serde_json::Value::String("1.0".to_string()),
        );
        let initial_metadata = VersionedMetadata::new(initial_content);
        engine.sync_metadata("project1", initial_metadata, "user1", "Initial").unwrap();

        // Now test conflict detection with new metadata
        let mut new_content = std::collections::HashMap::new();
        new_content.insert(
            "name".to_string(),
            serde_json::Value::String("test".to_string()),
        );
        new_content.insert(
            "version".to_string(),
            serde_json::Value::String("1.0".to_string()),
        );
        let new_metadata = VersionedMetadata::new(new_content);

        let conflicts = engine.detect_conflicts("project1", &new_metadata).unwrap();
        // No conflicts because versions match
        assert!(conflicts.is_empty());
    }

    #[test]
    fn test_validate_consistency() {
        let temp_dir = TempDir::new().unwrap();
        let store: Box<dyn MetadataStore> =
            Box::new(FileMetadataStore::new(temp_dir.path()).unwrap());
        let audit_trail = AuditTrail::new(temp_dir.path().join("audit.jsonl")).unwrap();
        let engine = MetadataSyncEngine::new(store, audit_trail);

        let mut content = std::collections::HashMap::new();
        content.insert(
            "name".to_string(),
            serde_json::Value::String("test".to_string()),
        );
        content.insert(
            "version".to_string(),
            serde_json::Value::String("1.0".to_string()),
        );
        let metadata = VersionedMetadata::new(content);

        let issues = engine.validate_consistency(&metadata).unwrap();
        assert!(issues.is_empty());
    }
}
