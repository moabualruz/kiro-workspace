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

// Re-export access control types
pub use access_control::{
    AccessControlContext, AccessControlResult, AccessDecision, AccessLogEntry, ApprovalRequest,
    ApprovalStatus, Permission, Role, User, RolePermissions,
};
pub use access_control_manager::AccessControlManager;

// Re-export audit types
pub use audit_logger::{ComplianceAuditLogger, DefaultAuditLogger, AuditLoggingError, AuditLoggingResult};
pub use audit_logger_interface::{AuditError, AuditLoggerTrait, AuditResult};

// Re-export compliance types
pub use compliance::{
    ComplianceCategory, ComplianceCriterion, ComplianceRequirement, ComplianceSeverity,
    EnforcementLevel, EnforcementPoint, EnforcementPolicy, RemediationGuide, RequirementScope,
    ScopeType,
};
pub use compliance_error_handler::ComplianceResult;
pub use compliance_validator::ComplianceValidator;
pub use compliance_reporting::ComplianceReport;
pub use compliance_schema::ComplianceSchema;

// Re-export CSRF protection types
pub use csrf_protection::CsrfConfig;

// Re-export report metadata types
pub use report_metadata::ImmutableReportMetadata;

// Re-export error types
pub use error::GovernanceError;

// Re-export export types
pub use export_engine::ExportEngine;

// Re-export feature flag types
pub use feature_flag::FeatureFlag;

// Re-export project ranking types
pub use project_ranker::ProjectRanker;

// Re-export report types
pub use report_generator::ReportGenerator;
pub use report_filter::ReportFilter;

// Re-export rule types
pub use rule::Rule;

// Re-export security types
pub use security::{
    ConstraintScope, OperationResult, ScopeTarget, SecurityConstraint, SecurityConstraintType,
    SecurityContext, SecurityEnforcement, SecurityEventType, SecuritySeverity,
};
pub use security_enforcer::SecurityEnforcer;

// Re-export steering types
pub use steering::SteeringRule;
pub use steering_loader::SteeringRuleLoader;

// Re-export trend analysis types
pub use trend_analyzer::TrendAnalyzer;

// Re-export unified types
pub use unified_audit_logger::UnifiedAuditLogger;
pub use unified_compliance_validator::UnifiedComplianceValidator;

// Re-export violation types
pub use violation_detector::ViolationDetector;

/// Prelude module for convenient imports
///
/// # Example
///
/// ```ignore
/// use workspace_tools::governance::prelude::*;
/// ```
pub mod prelude {
    pub use super::{
        // Access control types
        AccessControlContext, AccessControlResult, AccessDecision, AccessLogEntry,
        ApprovalRequest, ApprovalStatus, Permission, Role, User, RolePermissions,
        AccessControlManager,
        // Audit types
        ComplianceAuditLogger, DefaultAuditLogger, AuditLoggingError, AuditLoggingResult,
        AuditError, AuditLoggerTrait, AuditResult,
        // Compliance types
        ComplianceCategory, ComplianceCriterion, ComplianceRequirement, ComplianceSeverity,
        EnforcementLevel, EnforcementPoint, EnforcementPolicy, RemediationGuide,
        RequirementScope, ScopeType, ComplianceValidator,
        ComplianceReport, ComplianceSchema,
        ComplianceResult,
        // CSRF protection types
        CsrfConfig,
        // Report metadata types
        ImmutableReportMetadata,
        // Error types
        GovernanceError,
        // Export types
        ExportEngine,
        // Feature flag types
        FeatureFlag,
        // Project ranking types
        ProjectRanker,
        // Report types
        ReportGenerator, ReportFilter,
        // Rule types
        Rule,
        // Security types
        ConstraintScope, OperationResult, ScopeTarget, SecurityConstraint,
        SecurityConstraintType, SecurityContext, SecurityEnforcement, SecurityEventType,
        SecuritySeverity, SecurityEnforcer,
        // Steering types
        SteeringRule, SteeringRuleLoader,
        // Trend analysis types
        TrendAnalyzer,
        // Unified types
        UnifiedAuditLogger, UnifiedComplianceValidator,
        // Violation types
        ViolationDetector,
    };
}
