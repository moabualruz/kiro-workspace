//! Governance and compliance system
//!
//! This module provides abstractions for workspace governance, compliance enforcement,
//! and security validation. The governance system ensures that all operations respect
//! workspace rules and compliance requirements.
//!
//! It includes two types of rules:
//! - **Governance Rules**: Mandatory rules that enforce workspace integrity and compliance
//! - **Steering Rules**: Advisory rules that guide AI behavior and workspace conventions

pub mod access_control;
pub mod access_control_manager;
pub mod audit_logger;
pub mod audit_logger_interface;
pub mod audit_test_utils;
pub mod compliance;
pub mod compliance_coordinator;
pub mod compliance_error_handler;
pub mod compliance_reporter;
pub mod compliance_reporting;
pub mod compliance_schema;
pub mod compliance_storage;
pub mod compliance_validator;
pub mod csrf_protection;
pub mod enterprise_models;
pub mod error;
pub mod evaluator;
pub mod export_engine;
pub mod feature_flag;
pub mod input_validation;
pub mod isolation;
pub mod output_encoding;
pub mod project_ranker;
pub mod rate_limiter;
pub mod registry;
pub mod remediation_tracker;
pub mod report_filter;
pub mod report_generator;
pub mod report_metadata;
pub mod rule;
pub mod security;
pub mod security_enforcer;
pub mod standards_applier_interface;
pub mod steering;
pub mod steering_engine;
pub mod steering_loader;
pub mod trend_analyzer;
pub mod unified_audit_logger;
pub mod unified_compliance_validator;
pub mod violation_detector;

#[cfg(test)]
mod steering_tests;

#[cfg(test)]
mod rules_tests;

#[cfg(test)]
mod isolation_tests;

#[cfg(test)]
pub mod test_fixtures;

pub use access_control::{
    AccessControlContext, AccessControlResult, AccessDecision, AccessLogEntry, ApprovalRequest,
    ApprovalStatus, Permission, Role, RolePermissions, User,
};
pub use access_control_manager::AccessControlManager;
pub use audit_logger::{
    AuditLoggingError, AuditLoggingResult, ComplianceAuditLogger, DefaultAuditLogger,
};
pub use compliance_coordinator::{
    ComplianceCoordinationError, ComplianceCoordinationResult, ComplianceReportingCoordinator,
};
pub use compliance_error_handler::{
    ComplianceError, ComplianceErrorHandler, ComplianceResult,
};
pub use compliance::{
    CodeExample, ComplianceCategory, ComplianceContext, ComplianceCriterion, ComplianceMetrics,
    ComplianceRequirement, ComplianceSeverity, ComplianceViolation, ComplianceWarning,
    EnforcementLevel, EnforcementPoint, EnforcementPolicy, GroupedViolations, RemediationGuide,
    RequirementCriteria, RequirementScope, ScopeType, ValidationResult, ViolationLocation,
};
pub use compliance_reporter::ComplianceViolationReporter;
pub use compliance_reporting::{
    AuditEvent, AuditFilters, CodeLocation, ComplianceDataPoint, ComplianceReport,
    ComplianceSnapshot, ComplianceTrends, DateRange, EnforcementAction, EnforcementAuditEvent,
    EnforcementResult, ExportFilters, ExportFormat, ExportMetadata, ProjectCompliance,
    ProjectTrend, RankedProject, RankingCriteria, RemediationGuidance, RemediationStatus,
    RemediationStatusType, RemediationSummary, ReportFilters, ReportGenerationEvent,
    RetentionPolicy, Severity, TimeGranularity, TrendDirection, Violation, ViolationDetail,
    ViolationFilters,
};
pub use remediation_tracker::{
    DefaultRemediationTracker, RemediationRecord, RemediationStatistics, RemediationTracker,
    RemediationTrackingError, RemediationTrackingResult,
};
pub use report_generator::{
    DefaultReportGenerator, ReportGenerator, ReportGenerationError, ReportGenerationResult,
};
pub use report_filter::{FilterError, FilterResult, ReportFilter};
pub use project_ranker::{
    DefaultProjectRanker, ProjectRanker, ProjectRankingError, ProjectRankingResult,
};
pub use report_metadata::{
    ImmutableReportMetadata, MetadataError, MetadataResult, MetadataSummary,
    ReportMetadataManager,
};
pub use compliance_schema::{ComplianceSchema, SchemaMigration};
pub use compliance_storage::{
    AuditEventRepository, CleanupResult, ComplianceReportRepository, ComplianceSnapshotRepository,
    ComplianceStorageManager, ComplianceTransaction, EnforcementAuditEventRepository,
    InMemoryComplianceStorage, ReportGenerationEventRepository, StorageError, StorageResult,
    StorageStatistics,
};
pub use compliance_validator::ComplianceValidator;
pub use csrf_protection::{
    CsrfConfig, CsrfProtection, CsrfStats, CsrfToken, CsrfValidationResult,
};
pub use error::{GovernanceError, GovernanceResult};
pub use evaluator::RuleEvaluator;
pub use export_engine::{DefaultExportEngine, ExportEngine};
pub use input_validation::{InputValidator, ValidationError as InputValidationError, ValidationResult as InputValidationResult};
pub use output_encoding::{EncodingFormat, EncodingResult, OutputEncoder};
pub use rate_limiter::{RateLimitConfig, RateLimiter, RateLimitStats, RateLimitStatus};
pub use feature_flag::{
    FeatureFlag, FeatureFlagManager, FeatureStatus, FlagType, GraduationProgress, GraduationStatus,
};
pub use isolation::{
    ApprovalStatus as SharingApprovalStatus, CrossProjectReference, IsolationValidationResult,
    IsolationViolation, ProjectIsolationEnforcer, ProjectScope, ReferenceType, SharingDeclaration,
    SharingType, ViolationSeverity, ViolationType,
};
pub use registry::RuleRegistry;
pub use rule::{
    Action, ActionType, Condition, ConditionOperator, ConflictSeverity, ConflictType,
    EvaluationContext, EvaluationResult, Exception, Resolution, ResolutionStrategy, ResolvedResult,
    Rule, RuleConflict, RuleScope, ValidationError, ValidationSeverity,
};
pub use security::{
    ConstraintCriteria, ConstraintScope, EnforcementLevel as SecurityEnforcementLevel,
    EnforcementPoint as SecurityEnforcementPoint, GroupedViolations as SecurityGroupedViolations,
    OperationResult, ScopeTarget, SecurityAction, SecurityActionType, SecurityCondition,
    SecurityConstraint, SecurityConstraintType, SecurityContext, SecurityEnforcement,
    SecurityEvent, SecurityEventType, SecurityMetrics, SecurityOperator, SecurityRule,
    SecuritySeverity, SecurityValidationResult, SecurityViolation, SecurityWarning,
    ViolationLocation as SecurityViolationLocation,
};
pub use security_enforcer::SecurityEnforcer;
pub use steering::{
    AppliedSteeringRules, InclusionStrategy, MergedSteeringRules, Reference, SteeringRule,
    SteeringRuleConflict, SteeringRuleConflictSeverity, SteeringRuleConflictType,
    SteeringRuleContext, SteeringRuleCriteria, SteeringRuleError, SteeringRuleFrontMatter,
    SteeringRuleResult, SteeringRuleSection,
};
pub use steering_engine::{RuleStatistics, SteeringRuleEngine};
pub use steering_loader::SteeringRuleLoader;
pub use trend_analyzer::{
    DefaultTrendAnalyzer, TrendAnalysisError, TrendAnalysisResult, TrendAnalyzer,
};
pub use unified_audit_logger::{
    AuditResult, AuditSeverity, AuditStatistics, AuditTrailFilters, InMemoryUnifiedAuditLogger,
    UnifiedAuditEvent, UnifiedAuditEventType, UnifiedAuditLogger,
};
pub use unified_compliance_validator::{
    BoilerplateGenerationComplianceRules, ComplianceFeature, ComplianceValidationContext,
    ComplianceValidationResult, DocumentCollectionComplianceRules, UnifiedComplianceValidator,
};
pub use violation_detector::{ViolationDetectionResult, ViolationDetector};

/// Re-export commonly used types
pub mod prelude {
    pub use crate::governance::{
        AccessControlContext, AccessControlManager, AccessControlResult, AccessDecision,
        AccessLogEntry, Action, ActionType, AppliedSteeringRules, ApprovalRequest, ApprovalStatus,
        AuditLoggingError, AuditLoggingResult, ComplianceAuditLogger, ComplianceCategory,
        ComplianceContext, ComplianceRequirement, ComplianceSeverity, ComplianceValidator,
        ComplianceViolation, ComplianceViolationReporter, Condition, ConditionOperator,
        CrossProjectReference, DefaultAuditLogger, EvaluationContext, EvaluationResult, Exception,
        FeatureFlag, FeatureFlagManager, FeatureStatus, FlagType, GovernanceError,
        GovernanceResult, GraduationProgress, GraduationStatus, InclusionStrategy,
        IsolationValidationResult, IsolationViolation, Permission, ProjectIsolationEnforcer,
        ProjectScope, ReferenceType, ResolvedResult, Role, RolePermissions, Rule, RuleEvaluator,
        RuleRegistry, RuleScope, SecurityConstraint, SecurityConstraintType, SecurityContext,
        SecurityEnforcer, SecurityEvent, SecurityEventType, SecuritySeverity,
        SecurityValidationResult, SecurityViolation, SharingDeclaration, SharingType, SteeringRule,
        SteeringRuleContext, SteeringRuleEngine, SteeringRuleLoader, User, ValidationResult,
        ViolationSeverity, ViolationType,
    };
}
