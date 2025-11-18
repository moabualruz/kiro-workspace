//! Metadata management system
//!
//! This module provides abstractions and implementations for managing workspace
//! and project metadata. Metadata serves as the single source of truth for all
//! project configuration, architecture, and state.

pub mod atomic_manager;
pub mod audit_trail;
pub mod backup_scheduler;
pub mod backup_verification;
pub mod collaboration_audit_trail;
pub mod concurrent_update_handler;
pub mod error;
pub mod feature_reservation;
pub mod file_store;
pub mod merge_conflict_resolver;
pub mod project_archival;
pub mod project_archival_manager;
pub mod project_lifecycle;
pub mod project_lifecycle_manager;
pub mod project_store;
pub mod recovery_procedures;
pub mod recovery_testing;
pub mod scheduled_operations_executor;
pub mod schema;
pub mod store;
pub mod sync;
pub mod sync_engine;
pub mod tests;
pub mod time_constraints;
pub mod transaction;
pub mod upgrade_backup;
pub mod upgrade_manager;
pub mod upgrade_migration;
pub mod upgrade_validation;
pub mod versioning;
pub mod workspace_versioning;

pub use atomic_manager::AtomicTransactionManager;
pub use audit_trail::{AuditEntry, AuditFilter, AuditTrail};
pub use backup_scheduler::{
    BackupExecutionRecord, BackupExecutionStatus, BackupJobStatus, BackupJobType,
    BackupScheduleConfig, BackupScheduler, JobStatistics, RetentionPolicy, ScheduledBackupJob,
    SchedulerStatistics, VerificationStatus,
};
pub use backup_verification::{
    BackupVerifier, ChecksumVerification, FileCountVerification, FileSizeVerification,
    IssueSeverity, IssueType, MetadataVerification, RestoreStatus, TestRestoreResult,
    VerificationAlgorithm, VerificationConfig, VerificationIssue, VerificationResult,
    VerificationStatistics, VerificationStatus as VerificationResultStatus,
};
pub use collaboration_audit_trail::{
    CollaborationAuditEntry, CollaborationAuditTrail, CollaborationEventType,
    CollaborationStatistics, ConflictStatistics,
};
pub use concurrent_update_handler::{
    ConcurrentUpdateHandler, ConcurrentUpdateOperation, UpdateOperationStatus,
};
pub use error::{MetadataError, MetadataResult};
pub use feature_reservation::{FeatureReservation, FeatureReservationManager, ReservationType};
pub use file_store::FileMetadataStore;
pub use merge_conflict_resolver::{
    MergeConflict, MergeConflictResolver, MergeConflictType, MergeResolutionStrategy,
    ThreeWayMergeResult,
};
pub use project_archival::{
    ArchivalMetadata, ArchivalReason, ArchivalValidator, PreservationMetadata,
};
pub use project_archival_manager::ProjectArchivalManager;
pub use project_lifecycle::{LifecycleValidator, ProjectLifecycle, ProjectState, StateTransition};
pub use project_lifecycle_manager::ProjectLifecycleManager;
pub use project_store::{
    BoilerplateApplication, MetadataNormalizer, ProjectMetadata, ProjectMetadataStore,
    TemplateApplication,
};
pub use recovery_procedures::{
    RecoveryExecution, RecoveryExecutionStatus, RecoveryProcedure, RecoveryProceduresManager,
    RecoveryStatistics, RecoveryStep, RecoveryStepType, RecoveryType as RecoveryProcedureType,
    StepExecutionRecord as RecoveryStepExecutionRecord, StepExecutionStatus,
};
pub use recovery_testing::{
    IssueSeverity as TestIssueSeverity, RecoveryTest, RecoveryTestConfig, RecoveryTestManager,
    RecoveryTestResult, TestIssue, TestIssueType, TestStatistics, TestStatus,
};
pub use scheduled_operations_executor::{
    ExecutionResult, ExecutionStatistics, OperationExecutionRecord, ScheduledOperationsExecutor,
};
pub use schema::{
    ApiMetadata, EntityMetadata, EventMetadata, FieldMetadata, IntegrationMetadata,
    IpBoundaryConfig, LearningConfig, LicensingConfig, NamespaceConfig, ProjectMetadataSchema,
    RelationshipMetadata, WorkspaceMetadataSchema,
};
pub use store::MetadataStore;
pub use sync::{
    Conflict, ConflictDetector, ConflictResolver, ConflictType, ConsistencyValidator, Resolution,
};
pub use sync_engine::MetadataSyncEngine;
pub use time_constraints::{
    ApprovalExpirationConfig, ExecutionStatus, ScheduleExpression, ScheduledOperation,
    ScheduledOperationType, TimeConstraint, TimeConstraintsManager,
};
pub use transaction::{
    MetadataOperation, OperationType, Transaction, TransactionId, TransactionLog, TransactionState,
    VersionTracker,
};
pub use upgrade_backup::{
    BackupContents, BackupManager, BackupMetadata, BackupType, RecoveryExecutionRecord,
    RecoveryPoint, RecoveryStatus, RecoveryType,
};
pub use upgrade_manager::{
    UpgradeExecutionRecord, UpgradeHistoryEntry, UpgradeManager, UpgradeState, UpgradeStatistics,
};
pub use upgrade_migration::{
    MigrationExecutionRecord, MigrationExecutor, MigrationScript, MigrationStatus, MigrationStep,
    StepExecutionRecord,
};
pub use upgrade_validation::{
    CompatibilityIssue, UpgradeValidationResult, UpgradeValidator, ValidationError,
    ValidationWarning,
};
pub use versioning::{MetadataMigration, MetadataVersion, VersionedMetadata};
pub use workspace_versioning::{
    VersionHistoryEntry, VersionStatistics, WorkspaceVersioningManager,
};

/// Re-export commonly used types
pub mod prelude {
    pub use crate::metadata::{
        ApprovalExpirationConfig, ArchivalMetadata, ArchivalReason, ArchivalValidator,
        AtomicTransactionManager, AuditEntry, AuditFilter, AuditTrail, BackupContents,
        BackupExecutionRecord, BackupExecutionStatus, BackupJobStatus, BackupJobType,
        BackupManager, BackupMetadata, BackupScheduleConfig, BackupScheduler, BackupType,
        BackupVerifier, CollaborationAuditEntry, CollaborationAuditTrail, CollaborationEventType,
        CollaborationStatistics, CompatibilityIssue, ConcurrentUpdateHandler,
        ConcurrentUpdateOperation, Conflict, ConflictDetector, ConflictResolver,
        ConflictStatistics, ConflictType, ConsistencyValidator, ExecutionResult,
        ExecutionStatistics, ExecutionStatus, FeatureReservation, FeatureReservationManager,
        FileMetadataStore, LifecycleValidator, MergeConflict, MergeConflictResolver,
        MergeConflictType, MergeResolutionStrategy, MetadataError, MetadataMigration,
        MetadataNormalizer, MetadataResult, MetadataStore, MetadataSyncEngine, MetadataVersion,
        MigrationExecutionRecord, MigrationExecutor, MigrationScript, MigrationStatus,
        MigrationStep, OperationExecutionRecord, PreservationMetadata, ProjectArchivalManager,
        ProjectLifecycle, ProjectLifecycleManager, ProjectMetadata, ProjectMetadataSchema,
        ProjectMetadataStore, ProjectState, RecoveryExecution, RecoveryExecutionRecord,
        RecoveryExecutionStatus, RecoveryPoint, RecoveryProcedure, RecoveryProceduresManager,
        RecoveryStatus, RecoveryStep, RecoveryStepType, RecoveryTest, RecoveryTestConfig,
        RecoveryTestManager, RecoveryTestResult, RecoveryType, ReservationType, Resolution,
        RetentionPolicy, ScheduleExpression, ScheduledBackupJob, ScheduledOperation,
        ScheduledOperationType, ScheduledOperationsExecutor, StateTransition, StepExecutionRecord,
        TestIssue, TestIssueType, TestStatus, ThreeWayMergeResult, TimeConstraint,
        TimeConstraintsManager, Transaction, TransactionId, TransactionLog, TransactionState,
        UpdateOperationStatus, UpgradeExecutionRecord, UpgradeHistoryEntry, UpgradeManager,
        UpgradeState, UpgradeStatistics, UpgradeValidationResult, UpgradeValidator,
        ValidationError, ValidationWarning, VerificationAlgorithm, VerificationConfig,
        VerificationResult, VersionHistoryEntry, VersionStatistics, VersionTracker,
        VersionedMetadata, WorkspaceMetadataSchema, WorkspaceVersioningManager,
    };
}
