//! Metadata synchronization engine
//!
//! Orchestrates metadata synchronization with conflict detection, resolution,
//! consistency validation, and audit trail recording.

use crate::infrastructure::metadata::audit_trail::{AuditEntry, AuditTrail};
use crate::infrastructure::metadata::error::MetadataResult;
use crate::infrastructure::metadata::store::MetadataStore;
use crate::infrastructure::metadata::sync::{
    Conflict, ConflictDetector, ConflictResolver, ConsistencyValidator, Resolution,
};
use crate::infrastructure::metadata::versioning::VersionedMetadata;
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
            crate::infrastructure::metadata::error::MetadataError::transaction_failed(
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
                    return Err(
                        crate::infrastructure::metadata::error::MetadataError::invalid(format!(
                            "Consistency validation failed: {}",
                            consistency_issues.join("; ")
                        )),
                    );
                }

                // 5. Commit to store
                let mut store = self.store.write().map_err(|_| {
                    crate::infrastructure::metadata::error::MetadataError::transaction_failed(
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
                    crate::infrastructure::metadata::error::MetadataError::transaction_failed(
                        "Failed to acquire audit trail lock",
                    )
                })?;

                audit_trail.record(entry)?;

                return Ok(());
            },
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
            return Err(
                crate::infrastructure::metadata::error::MetadataError::invalid(format!(
                    "Consistency validation failed: {}",
                    consistency_issues.join("; ")
                )),
            );
        }

        // 5. Commit to store
        let mut store = self.store.write().map_err(|_| {
            crate::infrastructure::metadata::error::MetadataError::transaction_failed(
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
            crate::infrastructure::metadata::error::MetadataError::transaction_failed(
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
            crate::infrastructure::metadata::error::MetadataError::transaction_failed(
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
            return Err(
                crate::infrastructure::metadata::error::MetadataError::invalid(format!(
                    "Consistency validation failed: {}",
                    consistency_issues.join("; ")
                )),
            );
        }

        // 4. Commit to store
        let mut store = self.store.write().map_err(|_| {
            crate::infrastructure::metadata::error::MetadataError::transaction_failed(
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
            crate::infrastructure::metadata::error::MetadataError::transaction_failed(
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
            crate::infrastructure::metadata::error::MetadataError::transaction_failed(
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
            crate::infrastructure::metadata::error::MetadataError::transaction_failed(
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
            crate::infrastructure::metadata::error::MetadataError::transaction_failed(
                "Failed to acquire audit trail lock",
            )
        })?;

        Ok(audit_trail.all_entries().to_vec())
    }
}
