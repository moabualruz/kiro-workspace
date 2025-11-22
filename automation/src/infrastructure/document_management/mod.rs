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
pub use audit::AuditLogger;
pub use cache::CacheStats;
pub use cache::{CacheConfig, DocumentCache};
pub use encryption::EncryptionService;
pub use error::{DocumentError, DocumentResult};
pub use fallback_context::{
    DefaultFallbackContextHandler, DocumentErrorRecovery, FallbackContext, FallbackContextHandler,
    FallbackReason,
};
pub use generation_context::{
    DocumentContext, GenerationContextProvider, GenerationContextSummary,
};
pub use generation_reporting::{DocumentUsage, GenerationReport, GenerationStatus};
pub use logging::{ErrorDetails, LogLevel, StructuredLogEntry, StructuredLogger};
pub use metadata_manager::ProjectMetadataManager;
pub use models::{
    AuditEvent, AuditEventType, DocumentContent, DocumentMetadata, ProjectDocumentMetadata,
};
pub use performance::{OperationTimer, PerformanceMetrics, PerformanceTracker};
pub use service::DocumentManagementService;
pub use storage::DocumentStorage;
pub use validator::DocumentValidator;
