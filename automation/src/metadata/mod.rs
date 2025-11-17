//! Metadata management system
//!
//! This module provides abstractions and implementations for managing workspace
//! and project metadata. Metadata serves as the single source of truth for all
//! project configuration, architecture, and state.

pub mod error;
pub mod store;
pub mod versioning;
pub mod workspace_versioning;
pub mod transaction;
pub mod schema;
pub mod file_store;
pub mod atomic_manager;
pub mod audit_trail;
pub mod project_store;
pub mod sync;
pub mod sync_engine;
pub mod project_lifecycle;
pub mod project_lifecycle_manager;
pub mod project_archival;
pub mod project_archival_manager;
pub mod time_constraints;
pub mod scheduled_operations_executor;
pub mod upgrade_validation;
pub mod upgrade_migration;
pub mod upgrade_backup;
pub mod upgrade_manager;
pub mod backup_scheduler;
pub mod backup_verification;
pub mod recovery_procedures;
pub mod recovery_testing;
pub mod concurrent_update_handler;
pub mod merge_conflict_resolver;
pub mod feature_reservation;
pub mod collaboration_audit_trail;
pub mod tests;

pub use error::{MetadataError, MetadataResult};
pub use store::MetadataStore;
pub use versioning::{MetadataVersion, VersionedMetadata, MetadataMigration};
pub use workspace_versioning::{
    WorkspaceVersioningManager, VersionHistoryEntry, VersionStatistics,
};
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
pub use project_lifecycle::{ProjectState, ProjectLifecycle, StateTransition, LifecycleValidator};
pub use project_lifecycle_manager::ProjectLifecycleManager;
pub use project_archival::{ArchivalMetadata, ArchivalReason, PreservationMetadata, ArchivalValidator};
pub use project_archival_manager::ProjectArchivalManager;
pub use time_constraints::{
    TimeConstraint, TimeConstraintsManager, ScheduledOperation, ScheduledOperationType,
    ExecutionStatus, ScheduleExpression, ApprovalExpirationConfig,
};
pub use scheduled_operations_executor::{
    ScheduledOperationsExecutor, ExecutionResult, OperationExecutionRecord, ExecutionStatistics,
};
pub use upgrade_validation::{
    UpgradeValidator, UpgradeValidationResult, ValidationError, ValidationWarning, CompatibilityIssue,
};
pub use upgrade_migration::{
    MigrationScript, MigrationStep, MigrationExecutor, MigrationExecutionRecord,
    MigrationStatus, StepExecutionRecord,
};
pub use upgrade_backup::{
    BackupManager, BackupMetadata, BackupType, BackupContents,
    RecoveryPoint, RecoveryType, RecoveryExecutionRecord, RecoveryStatus,
};
pub use upgrade_manager::{
    UpgradeManager, UpgradeExecutionRecord, UpgradeState, UpgradeHistoryEntry, UpgradeStatistics,
};
pub use backup_scheduler::{
    BackupScheduler, BackupScheduleConfig, ScheduledBackupJob, BackupJobType, BackupJobStatus,
    BackupExecutionRecord, BackupExecutionStatus, RetentionPolicy, VerificationStatus,
    JobStatistics, SchedulerStatistics,
};
pub use backup_verification::{
    BackupVerifier, VerificationConfig, VerificationAlgorithm, VerificationResult,
    VerificationStatus as VerificationResultStatus, ChecksumVerification, MetadataVerification,
    FileCountVerification, FileSizeVerification, TestRestoreResult, RestoreStatus,
    VerificationIssue, IssueType, IssueSeverity, VerificationStatistics,
};
pub use recovery_procedures::{
    RecoveryProceduresManager, RecoveryProcedure, RecoveryType as RecoveryProcedureType,
    RecoveryStep, RecoveryStepType, RecoveryExecution, RecoveryExecutionStatus,
    StepExecutionRecord as RecoveryStepExecutionRecord, StepExecutionStatus,
    RecoveryStatistics,
};
pub use recovery_testing::{
    RecoveryTestManager, RecoveryTestConfig, RecoveryTest, TestStatus,
    RecoveryTestResult, TestIssue, TestIssueType, IssueSeverity as TestIssueSeverity,
    TestStatistics,
};
pub use concurrent_update_handler::{
    ConcurrentUpdateHandler, ConcurrentUpdateOperation, UpdateOperationStatus,
};
pub use merge_conflict_resolver::{
    MergeConflictResolver, MergeConflict, MergeConflictType, MergeResolutionStrategy,
    ThreeWayMergeResult,
};
pub use feature_reservation::{
    FeatureReservation, FeatureReservationManager, ReservationType,
};
pub use collaboration_audit_trail::{
    CollaborationAuditTrail, CollaborationAuditEntry, CollaborationEventType,
    ConflictStatistics, CollaborationStatistics,
};

/// Re-export commonly used types
pub mod prelude {
    pub use crate::metadata::{
        MetadataError, MetadataResult,
        MetadataStore,
        MetadataVersion, VersionedMetadata, MetadataMigration,
        WorkspaceVersioningManager, VersionHistoryEntry, VersionStatistics,
        Transaction, TransactionId, TransactionState, TransactionLog, VersionTracker,
        WorkspaceMetadataSchema, ProjectMetadataSchema,
        FileMetadataStore,
        AtomicTransactionManager,
        AuditEntry, AuditTrail, AuditFilter,
        ProjectMetadata, ProjectMetadataStore, MetadataNormalizer,
        ConflictDetector, ConflictResolver, ConsistencyValidator, Conflict, ConflictType, Resolution,
        MetadataSyncEngine,
        ProjectState, ProjectLifecycle, StateTransition, LifecycleValidator,
        ProjectLifecycleManager,
        ArchivalMetadata, ArchivalReason, PreservationMetadata, ArchivalValidator,
        ProjectArchivalManager,
        TimeConstraint, TimeConstraintsManager, ScheduledOperation, ScheduledOperationType,
        ExecutionStatus, ScheduleExpression, ApprovalExpirationConfig,
        ScheduledOperationsExecutor, ExecutionResult, OperationExecutionRecord, ExecutionStatistics,
        UpgradeValidator, UpgradeValidationResult, ValidationError, ValidationWarning, CompatibilityIssue,
        MigrationScript, MigrationStep, MigrationExecutor, MigrationExecutionRecord,
        MigrationStatus, StepExecutionRecord,
        BackupManager, BackupMetadata, BackupType, BackupContents,
        RecoveryPoint, RecoveryType, RecoveryExecutionRecord, RecoveryStatus,
        UpgradeManager, UpgradeExecutionRecord, UpgradeState, UpgradeHistoryEntry, UpgradeStatistics,
        BackupScheduler, BackupScheduleConfig, ScheduledBackupJob, BackupJobType, BackupJobStatus,
        BackupExecutionRecord, BackupExecutionStatus, RetentionPolicy,
        BackupVerifier, VerificationConfig, VerificationAlgorithm, VerificationResult,
        RecoveryProceduresManager, RecoveryProcedure, RecoveryStep, RecoveryStepType,
        RecoveryExecution, RecoveryExecutionStatus,
        RecoveryTestManager, RecoveryTestConfig, RecoveryTest, TestStatus,
        RecoveryTestResult, TestIssue, TestIssueType,
        ConcurrentUpdateHandler, ConcurrentUpdateOperation, UpdateOperationStatus,
        MergeConflictResolver, MergeConflict, MergeConflictType, MergeResolutionStrategy,
        ThreeWayMergeResult,
        FeatureReservation, FeatureReservationManager, ReservationType,
        CollaborationAuditTrail, CollaborationAuditEntry, CollaborationEventType,
        ConflictStatistics, CollaborationStatistics,
    };
}
