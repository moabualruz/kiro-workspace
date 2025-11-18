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
pub mod compliance;
pub mod compliance_reporter;
pub mod compliance_validator;
pub mod error;
pub mod evaluator;
pub mod feature_flag;
pub mod isolation;
pub mod registry;
pub mod rule;
pub mod security;
pub mod security_enforcer;
pub mod steering;
pub mod steering_engine;
pub mod steering_loader;

#[cfg(test)]
mod steering_tests;

#[cfg(test)]
mod rules_tests;

#[cfg(test)]
mod isolation_tests;

pub use access_control::{
    AccessControlContext, AccessControlResult, AccessDecision, AccessLogEntry, ApprovalRequest,
    ApprovalStatus, Permission, Role, RolePermissions, User,
};
pub use access_control_manager::AccessControlManager;
pub use compliance::{
    CodeExample, ComplianceCategory, ComplianceContext, ComplianceCriterion, ComplianceMetrics,
    ComplianceRequirement, ComplianceSeverity, ComplianceViolation, ComplianceWarning,
    EnforcementLevel, EnforcementPoint, EnforcementPolicy, GroupedViolations, RemediationGuide,
    RequirementCriteria, RequirementScope, ScopeType, ValidationResult, ViolationLocation,
};
pub use compliance_reporter::ComplianceViolationReporter;
pub use compliance_validator::ComplianceValidator;
pub use error::{GovernanceError, GovernanceResult};
pub use evaluator::RuleEvaluator;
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

/// Re-export commonly used types
pub mod prelude {
    pub use crate::governance::{
        AccessControlContext, AccessControlManager, AccessControlResult, AccessDecision,
        AccessLogEntry, Action, ActionType, AppliedSteeringRules, ApprovalRequest, ApprovalStatus,
        ComplianceCategory, ComplianceContext, ComplianceRequirement, ComplianceSeverity,
        ComplianceValidator, ComplianceViolation, ComplianceViolationReporter, Condition,
        ConditionOperator, CrossProjectReference, EvaluationContext, EvaluationResult, Exception,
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
