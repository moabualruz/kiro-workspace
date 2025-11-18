//! Storage and persistence layer
//!
//! This module provides abstractions for file system operations, backup/recovery,
//! audit logging, and workspace portability. The storage layer handles all persistent
//! data operations with proper error handling and recovery mechanisms.

pub mod error;
pub mod filesystem;
pub mod backup;
pub mod audit_log;
pub mod portability;

pub use error::{StorageError, StorageResult};
pub use filesystem::{FileSystem, FileMetadata, LocalFileSystem};
pub use backup::{BackupManager, BackupId, BackupInfo, BackupType, RetentionPolicy};
pub use audit_log::{AuditLog, AuditEntry, AuditLogFilter, AuditLogStats};
pub use portability::{
    WorkspaceExporter, ExportManifest, ExportConfig, ExportContents, WorkspaceIdentity,
    WorkspaceImporter, ImportValidation, ImportConfig, ImportItems, MergeStrategy,
    ImportReport, WorkspaceMerger, Conflict, ConflictType, ConflictResolution, MergeReport,
};

/// Re-export commonly used types
pub mod prelude {
    pub use crate::storage::{
        StorageError, StorageResult,
        FileSystem, FileMetadata, LocalFileSystem,
        BackupManager, BackupId, BackupInfo, BackupType, RetentionPolicy,
        AuditLog, AuditEntry, AuditLogFilter, AuditLogStats,
        WorkspaceExporter, ExportManifest, ExportConfig, ExportContents, WorkspaceIdentity,
        WorkspaceImporter, ImportValidation, ImportConfig, ImportItems, MergeStrategy,
        ImportReport, WorkspaceMerger, Conflict, ConflictType, ConflictResolution, MergeReport,
    };
}
