//! Document Management Module
//!
//! Provides comprehensive document management for business documents used as context
//! for code generation. Includes document storage, metadata management, validation,
//! and audit logging.

pub mod models;
pub mod storage;
pub mod validator;
pub mod audit;
pub mod service;
pub mod error;
pub mod metadata_manager;
pub mod lifecycle;
pub mod query;
pub mod generation_context;
pub mod fallback_context;
pub mod generation_reporting;
pub mod access_control;
pub mod encryption;
pub mod audit_security;
pub mod audit_integrity_verification;
pub mod metrics;
pub mod logging;
pub mod health;
pub mod large_file_handler;
pub mod concurrent_handler;
pub mod failure_recovery;
pub mod versioning;
pub mod archival;
pub mod deletion;
pub mod error_recovery_integration;
pub mod cache;
pub mod performance;
pub mod optimized_service;
pub mod audit_batching;
pub mod audit_archival;

#[cfg(test)]
pub mod test_fixtures;

#[cfg(test)]
mod integration_tests;

#[cfg(test)]
mod property_tests;

#[cfg(test)]
mod metadata_tests;

#[cfg(test)]
mod generation_integration_tests;

#[cfg(test)]
mod security_tests;

#[cfg(test)]
mod monitoring_tests;

pub use error::{DocumentError, DocumentResult};
pub use models::{DocumentMetadata, DocumentContent, AuditEvent, AuditEventType, ProjectDocumentMetadata};
pub use storage::DocumentStorage;
pub use validator::DocumentValidator;
pub use audit::AuditLogger;
pub use service::{DocumentManagementService, DefaultDocumentManagementService};
pub use metadata_manager::{ProjectMetadataManager, InMemoryProjectMetadataManager};
pub use lifecycle::{DocumentLifecycleManager, DefaultDocumentLifecycleManager};
pub use query::{DocumentQueryManager, DefaultDocumentQueryManager, PaginationParams, PaginatedResult};
pub use generation_context::{
    GenerationContextProvider, DefaultGenerationContextProvider, DocumentContext,
    GenerationContextSummary, ContextQuality,
};
pub use fallback_context::{
    FallbackContext, FallbackReason, FallbackContextHandler, DefaultFallbackContextHandler,
    DocumentErrorRecovery,
};
pub use generation_reporting::{
    GenerationReport, GenerationStatus, DocumentUsage, GenerationStatistics,
    DocumentContextCommentGenerator,
};
pub use access_control::{
    AccessControl, DefaultAccessControl, DocumentRole, UserContext,
};
pub use encryption::{
    EncryptionService, DefaultEncryptionService, EncryptionKey, EncryptedDocument,
};
pub use audit_security::{
    SecureAuditLogStorage, SecureAuditLogStorageImpl, SecureAuditLogEntry,
    AuditLogStatistics, TamperingDetection,
};
pub use audit_integrity_verification::{
    AuditIntegrityVerifier, DefaultAuditIntegrityVerifier, IntegrityCheckResult,
    RecoveryStatus,
};
pub use metrics::{DocumentMetrics, MetricsSnapshot};
pub use logging::{
    StructuredLogEntry, StructuredLogger, InMemoryStructuredLogger, LogLevel,
    ErrorDetails,
};
pub use health::{
    HealthStatus, ComponentHealth, SystemHealth, HealthCheckProvider,
    HealthAlert, AlertSeverity, HealthAlertHandler, InMemoryHealthAlertHandler,
    MockHealthCheckProvider,
};
pub use large_file_handler::{
    LargeFileHandler, UploadProgress, UploadSession,
};
pub use concurrent_handler::{
    ConcurrentOperationHandler, DocumentLock, LockType, DocumentTransaction, TransactionState,
};
pub use failure_recovery::{
    FailureRecoveryHandler, RetryStrategy, StorageFailure, FallbackStorage, RetryExecutor,
};
pub use versioning::{
    DocumentVersion, DocumentVersionHistory, VersionComparison, DocumentVersioningManager,
    DefaultDocumentVersioningManager,
};
pub use archival::{
    ArchivedDocument, ArchivalPolicy, ArchivalSchedule, ArchiveStorageType,
    DocumentArchivalManager, DefaultDocumentArchivalManager,
};
pub use deletion::{
    DeletedDocument, DeletionPolicy, DeletionType, DocumentDeletionManager,
    DefaultDocumentDeletionManager,
};
pub use error_recovery_integration::{
    ErrorRecoveryNotification, GenerationErrorRecoveryHandler,
};
pub use cache::{
    DocumentCache, CacheConfig, CacheStats,
};
pub use performance::{
    PerformanceMetrics, OperationMetrics, PerformanceTracker, OperationTimer,
};
pub use optimized_service::OptimizedDocumentManagementService;
pub use audit_batching::{BatchedAuditLogger, BatchingConfig};
pub use audit_archival::{AuditLogArchivalManager, ArchivalConfig, ArchivedAuditLog, ArchiveStatistics};

/// Supported document types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum DocumentType {
    /// Requirements document
    Requirement,
    /// Architecture or design diagram
    Diagram,
    /// API or system specification
    Specification,
    /// Sample code or implementation
    Sample,
    /// Design pattern or best practice
    Pattern,
}

impl DocumentType {
    /// Get all supported document types
    pub fn all() -> &'static [DocumentType] {
        &[
            DocumentType::Requirement,
            DocumentType::Diagram,
            DocumentType::Specification,
            DocumentType::Sample,
            DocumentType::Pattern,
        ]
    }

    /// Convert to string representation
    pub fn as_str(&self) -> &'static str {
        match self {
            DocumentType::Requirement => "requirement",
            DocumentType::Diagram => "diagram",
            DocumentType::Specification => "specification",
            DocumentType::Sample => "sample",
            DocumentType::Pattern => "pattern",
        }
    }
}

impl std::fmt::Display for DocumentType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl std::str::FromStr for DocumentType {
    type Err = DocumentError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "requirement" => Ok(DocumentType::Requirement),
            "diagram" => Ok(DocumentType::Diagram),
            "specification" => Ok(DocumentType::Specification),
            "sample" => Ok(DocumentType::Sample),
            "pattern" => Ok(DocumentType::Pattern),
            _ => Err(DocumentError::invalid_format(format!(
                "Unknown document type: {}",
                s
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_document_type_conversion() {
        assert_eq!(DocumentType::Requirement.as_str(), "requirement");
        assert_eq!(DocumentType::Diagram.as_str(), "diagram");
        assert_eq!(DocumentType::Specification.as_str(), "specification");
        assert_eq!(DocumentType::Sample.as_str(), "sample");
        assert_eq!(DocumentType::Pattern.as_str(), "pattern");
    }

    #[test]
    fn test_document_type_from_str() {
        assert_eq!("requirement".parse::<DocumentType>().unwrap(), DocumentType::Requirement);
        assert_eq!("diagram".parse::<DocumentType>().unwrap(), DocumentType::Diagram);
        assert_eq!("SPECIFICATION".parse::<DocumentType>().unwrap(), DocumentType::Specification);
    }

    #[test]
    fn test_document_type_all() {
        let all = DocumentType::all();
        assert_eq!(all.len(), 5);
    }
}
