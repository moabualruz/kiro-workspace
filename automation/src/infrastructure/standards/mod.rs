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

// Re-export audit types
pub use audit::{AuditLogger, AuditLoggerResult, EnforcementAuditEvent, ValidationAuditEvent};
pub use auditor::{StandardsAuditor, InMemoryAuditor, FileBasedAuditor, ComplianceMetrics, RetentionPolicy};
pub use audit_tracker::AuditTracker;

// Re-export compliance types
pub use compliance::{
    ComplianceExportFormat, ComplianceReport, ComplianceDataPoint, ComplianceTrends,
    ComplianceReporter, DefaultComplianceReporter, ProjectCompliance, TrendDirection,
};

// Re-export configuration types
pub use config_parser::ConfigurationParser;
pub use configuration::{
    ImportAuditRecord, ImportSource, ProjectStandardBinding, Severity, StandardDefinition,
    StandardProfile, StandardReference, StandardVersion, VersionChange, RuleExample,
    StandardCategory, StandardRuleDefinition,
};
pub use config::{StandardsConfigManager, DefaultStandardsConfigManager, ExportFormat};
pub use standards_loader::StandardsConfigLoader;

// Re-export enforcement types
pub use enforcement_types::{
    AuditEventType, AuditLogEntry, EnforcementAction, EnforcementResult, StandardViolation,
    ValidationResult, ViolationSeverity, CodeLocation,
};
pub use enforcement_config::{EnforcementConfig, EnforcementPolicy};
pub use enforcer::{StandardsEnforcer, DefaultStandardsEnforcer};
pub use exception_aware_enforcer::ExceptionAwareEnforcer;

// Re-export exception types
pub use exceptions::ExceptionManager;
pub use exception_management::dashboard::{DashboardQuery, DefaultExceptionDashboard, ExceptionDashboard};

// Re-export auditor types (including DateRange from auditor module)
pub use auditor::DateRange;

// Re-export generation types
pub use generation_blocker::{GenerationBlocker, GenerationBlockerConfig};
pub use generation_audit_logger::{
    GenerationAuditEvent, GenerationAuditLogger, GenerationEventType, GenerationAttempt,
    InMemoryGenerationAuditLogger,
};

// Re-export loader types
pub use loader::WorkspaceStandardsLoader;
pub use hot_reload::StandardsHotReloader;

// Re-export registry types
pub use registry::{StandardsRegistry, InMemoryStandardsRegistry};

// Re-export resolution types
pub use conflict_resolver::{ConflictResolver, ResolutionStrategy, StandardConflict};
pub use correction_suggester::CorrectionSuggester;

// Re-export profile types
pub use profile_builder::{ProfileBuilder, ProfileApplicator};

// Re-export formatting types
pub use formatter::DefaultViolationFormatter;

// Re-export validation types
pub use validator::{StandardsValidator, BasicStandardsValidator};
pub use validator_factory::ValidatorFactory;
pub use validator_registry::ValidatorRegistry;
pub use validation_service::{DefaultStandardsValidationService, StandardsValidationService};

// Re-export middleware types
pub use middleware::StandardsEnforcementMiddleware;

// Re-export utility types
pub use pattern_validator::PatternValidator;
pub use remediation_engine::RemediationEngine;
pub use summary_generator::SummaryGenerator;
pub use version_manager::VersionManager;
pub use import_handler::ImportHandler;
pub use multi_violation_reporter::{MultiViolationReporter, DefaultMultiViolationReporter};
pub use compatibility_validator::CompatibilityValidator;

/// Prelude module for convenient imports
///
/// # Example
///
/// ```ignore
/// use workspace_tools::standards::prelude::*;
/// ```
pub mod prelude {
    pub use super::{
        // Audit types
        AuditLogger, AuditLoggerResult, EnforcementAuditEvent, ValidationAuditEvent,
        StandardsAuditor, InMemoryAuditor, FileBasedAuditor, ComplianceMetrics, RetentionPolicy,
        AuditTracker,
        // Compliance types
        ComplianceExportFormat, ComplianceReport, ComplianceDataPoint, ComplianceTrends,
        ComplianceReporter, DefaultComplianceReporter, ProjectCompliance, TrendDirection,
        // Configuration types
        ConfigurationParser, ImportAuditRecord, ImportSource, ProjectStandardBinding, Severity,
        StandardDefinition, StandardProfile, StandardReference, StandardVersion, VersionChange,
        RuleExample, StandardCategory, StandardRuleDefinition, StandardsConfigManager,
        DefaultStandardsConfigManager, ExportFormat, StandardsConfigLoader,
        // Enforcement types
        AuditEventType, AuditLogEntry, EnforcementAction, EnforcementResult, StandardViolation,
        ValidationResult, ViolationSeverity, CodeLocation, EnforcementConfig, EnforcementPolicy,
        StandardsEnforcer, DefaultStandardsEnforcer, ExceptionAwareEnforcer,
        // Exception types
        ExceptionManager, DashboardQuery, DefaultExceptionDashboard, ExceptionDashboard,
        // Auditor types
        DateRange,
        // Generation types
        GenerationBlocker, GenerationBlockerConfig, GenerationAuditEvent, GenerationAuditLogger,
        GenerationEventType, GenerationAttempt, InMemoryGenerationAuditLogger,
        // Loader types
        WorkspaceStandardsLoader, StandardsHotReloader,
        // Registry types
        StandardsRegistry, InMemoryStandardsRegistry,
        // Resolution types
        ConflictResolver, ResolutionStrategy, StandardConflict, CorrectionSuggester,
        // Profile types
        ProfileBuilder, ProfileApplicator,
        // Formatting types
        DefaultViolationFormatter,
        // Validation types
        StandardsValidator, BasicStandardsValidator, ValidatorFactory, ValidatorRegistry,
        DefaultStandardsValidationService, StandardsValidationService,
        // Middleware types
        StandardsEnforcementMiddleware,
        // Utility types
        PatternValidator, RemediationEngine,
        SummaryGenerator, VersionManager, ImportHandler,
        MultiViolationReporter, DefaultMultiViolationReporter, CompatibilityValidator,
    };
}
