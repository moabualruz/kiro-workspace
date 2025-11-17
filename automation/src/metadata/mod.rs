//! Metadata management system
//!
//! This module provides abstractions and implementations for managing workspace
//! and project metadata. Metadata serves as the single source of truth for all
//! project configuration, architecture, and state.

pub mod error;
pub mod store;
pub mod versioning;
pub mod transaction;
pub mod schema;
pub mod file_store;
pub mod atomic_manager;
pub mod audit_trail;
pub mod project_store;
pub mod sync;
pub mod sync_engine;
pub mod tests;

pub use error::{MetadataError, MetadataResult};
pub use store::MetadataStore;
pub use versioning::{MetadataVersion, VersionedMetadata, MetadataMigration};
pub use transaction::{
    Transaction, TransactionId, TransactionState, TransactionLog, VersionTracker,
    MetadataOperation, OperationType,
};
pub use schema::{
    WorkspaceMetadataSchema, ProjectMetadataSchema,
    LearningConfig, LicensingConfig, NamespaceConfig, IpBoundaryConfig,
    EntityMetadata, EventMetadata, ApiMetadata, IntegrationMetadata,
    FieldMetadata, RelationshipMetadata,
};
pub use file_store::FileMetadataStore;
pub use atomic_manager::AtomicTransactionManager;
pub use audit_trail::{AuditEntry, AuditTrail, AuditFilter};
pub use project_store::{ProjectMetadata, ProjectMetadataStore, TemplateApplication, BoilerplateApplication, MetadataNormalizer};
pub use sync::{ConflictDetector, ConflictResolver, ConsistencyValidator, Conflict, ConflictType, Resolution};
pub use sync_engine::MetadataSyncEngine;

/// Re-export commonly used types
pub mod prelude {
    pub use crate::metadata::{
        MetadataError, MetadataResult,
        MetadataStore,
        MetadataVersion, VersionedMetadata, MetadataMigration,
        Transaction, TransactionId, TransactionState, TransactionLog, VersionTracker,
        WorkspaceMetadataSchema, ProjectMetadataSchema,
        FileMetadataStore,
        AtomicTransactionManager,
        AuditEntry, AuditTrail, AuditFilter,
        ProjectMetadata, ProjectMetadataStore, MetadataNormalizer,
        ConflictDetector, ConflictResolver, ConsistencyValidator, Conflict, ConflictType, Resolution,
        MetadataSyncEngine,
    };
}
