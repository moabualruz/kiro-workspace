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
pub mod generation_integration_tests;
#[cfg(test)]
pub mod integration_tests;
#[cfg(test)]
pub mod metadata_tests;
#[cfg(test)]
pub mod monitoring_tests;
#[cfg(test)]
pub mod property_tests;
#[cfg(test)]
pub mod security_tests;
#[cfg(test)]
pub mod test_fixtures;

// Re-export commonly used types
pub use error::{DocumentError, DocumentResult};
pub use models::{
    AuditEvent, AuditEventType, DocumentContent, DocumentMetadata, ProjectDocumentMetadata,
};
pub use storage::DocumentStorage;
pub use validator::DocumentValidator;
pub use audit::AuditLogger;
pub use service::DocumentManagementService;
pub use metadata_manager::ProjectMetadataManager;
pub use generation_context::{
    DocumentContext, GenerationContextProvider, GenerationContextSummary,
};
pub use fallback_context::{
    DefaultFallbackContextHandler, DocumentErrorRecovery, FallbackContext, FallbackContextHandler,
    FallbackReason,
};
pub use generation_reporting::{DocumentUsage, GenerationReport, GenerationStatus};
pub use logging::{ErrorDetails, LogLevel, StructuredLogEntry, StructuredLogger};
pub use cache::{CacheConfig, DocumentCache};
pub use encryption::EncryptionService;
pub use performance::{PerformanceTracker, OperationTimer, PerformanceMetrics};
pub use cache::CacheStats;
