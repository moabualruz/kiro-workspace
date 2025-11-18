//! Storage and persistence layer
//!
//! This module provides abstractions for file system operations, backup/recovery,
//! audit logging, and workspace portability. The storage layer handles all persistent
//! data operations with proper error handling and recovery mechanisms.

pub mod audit_log;
pub mod backup;
pub mod error;
pub mod filesystem;
pub mod portability;

pub use audit_log::{AuditEntry, AuditLog, AuditLogFilter, AuditLogStats};
pub use backup::{BackupId, BackupInfo, BackupManager, BackupType, RetentionPolicy};
pub use error::{StorageError, StorageResult};
pub use filesystem::{FileMetadata, FileSystem, LocalFileSystem};
pub use portability::{
    Conflict, ConflictResolution, ConflictType, ExportConfig, ExportContents, ExportManifest,
    ImportConfig, ImportItems, ImportReport, ImportValidation, MergeReport, MergeStrategy,
    WorkspaceExporter, WorkspaceIdentity, WorkspaceImporter, WorkspaceMerger,
};

/// Re-export commonly used types
pub mod prelude {}
