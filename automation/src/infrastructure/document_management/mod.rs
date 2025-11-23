//! Document Management Module
//!
//! Provides comprehensive document management for business documents used as context
//! for code generation. Includes document storage, metadata management, validation,
//! and audit logging.

pub mod access_control;
pub mod archival;
pub mod audit;
pub mod audit_archival;
pub mod audit_batching;
pub mod audit_integrity_verification;
pub mod audit_security;
pub mod cache;
pub mod concurrent_handler;
pub mod deletion;
pub mod encryption;
pub mod error;
pub mod error_recovery_integration;
pub mod failure_recovery;
pub mod fallback_context;
pub mod generation_context;
pub mod generation_reporting;
pub mod health;
pub mod large_file_handler;
pub mod lifecycle;
pub mod logging;
pub mod metadata_manager;
pub mod metrics;
pub mod models;
pub mod optimized_service;
pub mod performance;
pub mod query;
pub mod service;
pub mod storage;
pub mod validator;
pub mod versioning;

// Re-export access control types
pub use access_control::AccessControl;

// Re-export archival types
// pub use archival::Archival; // Not available

// Re-export audit types
pub use audit::AuditLogger;
// pub use audit_archival::AuditArchival; // Not available
// pub use audit_batching::AuditBatching; // Not available
// pub use audit_integrity_verification::AuditIntegrityVerification; // Not available
// pub use audit_security::AuditSecurity; // Not available

// Re-export cache types
pub use cache::{CacheConfig, DocumentCache, CacheStats};

// Re-export concurrent handler types
// pub use concurrent_handler::ConcurrentHandler; // Not available

// Re-export deletion types
// pub use deletion::Deletion; // Not available

// Re-export encryption types
pub use encryption::EncryptionService;

// Re-export error types
pub use error::{DocumentError, DocumentResult};

// Re-export error recovery types
// pub use error_recovery_integration::ErrorRecoveryIntegration; // Not available

// Re-export failure recovery types
// pub use failure_recovery::FailureRecovery; // Not available

// Re-export fallback context types
pub use fallback_context::{
    DefaultFallbackContextHandler, FallbackContext, FallbackContextHandler, FallbackReason,
};

// Re-export generation context types
pub use generation_context::{
    DocumentContext, GenerationContextProvider, GenerationContextSummary,
};

// Re-export generation reporting types
pub use generation_reporting::{DocumentUsage, GenerationReport, GenerationStatus};

// Re-export health types
// pub use health::Health; // Not available

// Re-export large file handler types
// pub use large_file_handler::LargeFileHandler; // Not available

// Re-export lifecycle types
// pub use lifecycle::Lifecycle; // Not available

// Re-export logging types
pub use logging::{ErrorDetails, LogLevel, StructuredLogEntry, StructuredLogger};

// Re-export metadata manager types
pub use metadata_manager::ProjectMetadataManager;

// Re-export metrics types
// pub use metrics::Metrics; // Not available

// Re-export model types
pub use models::{
    AuditEvent, AuditEventType, DocumentContent, DocumentMetadata, ProjectDocumentMetadata,
};

// Re-export performance types
pub use performance::{OperationTimer, PerformanceMetrics, PerformanceTracker};

// Re-export query types
// pub use query::Query; // Not available

// Re-export service types
pub use service::DocumentManagementService;
// pub use optimized_service::OptimizedDocumentManagementService; // Not available

// Re-export storage types
pub use storage::DocumentStorage;

// Re-export validator types
pub use validator::DocumentValidator;

// Re-export versioning types
// pub use versioning::Versioning; // Not available

/// Prelude module for convenient imports
///
/// # Example
///
/// ```ignore
/// use workspace_tools::document_management::prelude::*;
/// ```
pub mod prelude {
    pub use super::{
        // Access control types
        AccessControl,
        // Audit types
        AuditLogger,
        // Cache types
        CacheConfig, DocumentCache, CacheStats,
        // Encryption types
        EncryptionService,
        // Error types
        DocumentError, DocumentResult,
        // Fallback context types
        DefaultFallbackContextHandler, FallbackContext, FallbackContextHandler, FallbackReason,
        // Generation context types
        DocumentContext, GenerationContextProvider, GenerationContextSummary,
        // Generation reporting types
        DocumentUsage, GenerationReport, GenerationStatus,
        // Logging types
        ErrorDetails, LogLevel, StructuredLogEntry, StructuredLogger,
        // Metadata manager types
        ProjectMetadataManager,
        // Model types
        AuditEvent, AuditEventType, DocumentContent, DocumentMetadata, ProjectDocumentMetadata,
        // Performance types
        OperationTimer, PerformanceMetrics, PerformanceTracker,
        // Service types
        DocumentManagementService,
        // Validator types
        DocumentValidator,
    };
}
