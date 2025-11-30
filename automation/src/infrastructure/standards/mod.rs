pub mod audit;
pub mod audit_tracker;
pub mod auditor;
pub mod cache;
pub mod compatibility_validator;
pub mod compliance;
pub mod config;
pub mod config_parser;
pub mod configuration;
pub mod conflict_resolver;
pub mod correction_suggester;
pub mod decision;
pub mod enforcement_config;
pub mod enforcement_types;
pub mod enforcer;
pub mod errors;
pub mod exception_aware_enforcer;
pub mod exception_management;
pub mod exceptions;
pub mod export;
pub mod export_handler;
pub mod fallback;
pub mod formatter;
pub mod generation_audit_logger;
pub mod generation_blocker;
pub mod hot_reload;
pub mod import_handler;
pub mod loader;
pub mod middleware;
pub mod multi_violation_reporter;
pub mod organization;
pub mod parser;
pub mod pattern_validator;
pub mod profile_builder;
pub mod registry;
pub mod remediation_engine;
pub mod report_generator;
pub mod schema_validator;
pub mod standards_loader;
pub mod standards_validator_impl;
pub mod summary_generator;
pub mod types;
pub mod validation_config_manager;
pub mod validation_models;
pub mod validation_service;
pub mod validator;
pub mod validator_factory;
pub mod validator_registry;
pub mod version_manager;
pub mod versioning;
pub mod watcher;

// Re-export key types from standards_validator_impl module
pub use standards_validator_impl::StandardsValidatorAdapter;

// Re-export audit types
pub use audit::{AuditLogger, AuditLoggerResult, EnforcementAuditEvent, ValidationAuditEvent};
pub use auditor::StandardsAuditor;

// Re-export compliance types
pub use compliance::{
    ComplianceExportFormat, ComplianceReport, ComplianceReporter, DefaultComplianceReporter,
};

// Re-export configuration types
pub use config_parser::ConfigurationParser;
pub use configuration::{
    ImportAuditRecord, ImportSource, ProjectStandardBinding, Severity, StandardDefinition,
    StandardProfile, StandardReference, StandardVersion, VersionChange,
};

// Re-export enforcement types
#[allow(unused_imports)]
pub use enforcement_types::{
    AuditEventType, AuditLogEntry, CodeLocation, EnforcementAction, EnforcementResult,
    StandardViolation, ValidationResult, ViolationSeverity,
};
pub use enforcer::StandardsEnforcer;

// Re-export exception types
pub use exceptions::ExceptionManager;

// Re-export auditor types (including DateRange from auditor module)

// Re-export generation types
pub use generation_blocker::{GenerationBlocker, GenerationBlockerConfig};

// Re-export loader types
pub use loader::WorkspaceStandardsLoader;

// Re-export registry types

// Re-export resolution types

// Re-export profile types

// Re-export formatting types
// pub use formatter::{DefaultViolationFormatter, ViolationFormatter};

// Re-export multi-violation reporter types
// pub use multi_violation_reporter::{DefaultMultiViolationReporter, MultiViolationReportConfig, ViolationSummary};

// Re-export validation types
pub use validator::StandardsValidator;

// Re-export middleware types

// Re-export utility types

/// Prelude module for convenient imports
///
/// # Example
///
/// ```ignore
/// use workspace_tools::standards::prelude::*;
/// ```
pub mod prelude {
    // Empty prelude - types are accessed directly from submodules
}
