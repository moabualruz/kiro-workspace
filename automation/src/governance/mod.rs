//! Governance and compliance system
//!
//! This module provides abstractions for workspace governance, compliance enforcement,
//! and security validation. The governance system ensures that all operations respect
//! workspace rules and compliance requirements.
//!
//! It includes two types of rules:
//! - **Governance Rules**: Mandatory rules that enforce workspace integrity and compliance
//! - **Steering Rules**: Advisory rules that guide AI behavior and workspace conventions

pub mod error;
pub mod rule;
pub mod registry;
pub mod evaluator;
pub mod steering;
pub mod steering_loader;
pub mod steering_engine;
pub mod compliance;
pub mod compliance_validator;
pub mod compliance_reporter;
pub mod security;
pub mod security_enforcer;
pub mod access_control;
pub mod access_control_manager;
pub mod isolation;
pub mod feature_flag;

#[cfg(test)]
mod steering_tests;

#[cfg(test)]
mod rules_tests;

#[cfg(test)]
mod isolation_tests;

pub use error::{GovernanceError, GovernanceResult};
pub use rule::{
    Rule, RuleScope, Condition, ConditionOperator, Action, ActionType, Exception,
    EvaluationContext, EvaluationResult, ResolvedResult, RuleConflict, ConflictType,
    ConflictSeverity, Resolution, ResolutionStrategy, ValidationError, ValidationSeverity,
};
pub use registry::RuleRegistry;
pub use evaluator::RuleEvaluator;
pub use steering::{
    SteeringRule, InclusionStrategy, Reference, SteeringRuleContext, AppliedSteeringRules,
    SteeringRuleConflict, SteeringRuleConflictType, SteeringRuleConflictSeverity,
    MergedSteeringRules, SteeringRuleSection, SteeringRuleCriteria, SteeringRuleError,
    SteeringRuleResult, SteeringRuleFrontMatter,
};
pub use steering_loader::SteeringRuleLoader;
pub use steering_engine::{SteeringRuleEngine, RuleStatistics};
pub use compliance::{
    ComplianceRequirement, ComplianceCategory, ComplianceSeverity, RequirementScope,
    ScopeType, ComplianceCriterion, EnforcementPolicy, EnforcementLevel, EnforcementPoint,
    RemediationGuide, CodeExample, ComplianceViolation, ViolationLocation, ValidationResult,
    ComplianceWarning, ComplianceMetrics, ComplianceContext, RequirementCriteria,
    GroupedViolations,
};
pub use compliance_validator::ComplianceValidator;
pub use compliance_reporter::ComplianceViolationReporter;
pub use security::{
    SecurityConstraint, SecurityConstraintType, SecuritySeverity, ConstraintScope,
    ScopeTarget, SecurityRule, SecurityCondition, SecurityOperator, SecurityAction,
    SecurityActionType, SecurityEnforcement, EnforcementLevel as SecurityEnforcementLevel,
    EnforcementPoint as SecurityEnforcementPoint, SecurityViolation, ViolationLocation as SecurityViolationLocation,
    SecurityValidationResult, SecurityWarning, SecurityContext, ConstraintCriteria,
    GroupedViolations as SecurityGroupedViolations, SecurityMetrics, SecurityEvent,
    SecurityEventType, OperationResult,
};
pub use security_enforcer::SecurityEnforcer;
pub use access_control::{
    Role, Permission, User, RolePermissions, AccessControlContext, AccessDecision,
    AccessControlResult, AccessLogEntry, ApprovalRequest, ApprovalStatus,
};
pub use access_control_manager::AccessControlManager;
pub use isolation::{
    ProjectScope, SharingDeclaration, SharingType, ApprovalStatus as SharingApprovalStatus,
    CrossProjectReference, ReferenceType, IsolationViolation, ViolationType, ViolationSeverity,
    IsolationValidationResult, ProjectIsolationEnforcer,
};
pub use feature_flag::{
    FeatureFlag, FeatureFlagManager, FlagType, FeatureStatus, GraduationStatus, GraduationProgress,
};

/// Re-export commonly used types
pub mod prelude {
    pub use crate::governance::{
        GovernanceError, GovernanceResult, Rule, RuleScope, Condition, ConditionOperator,
        Action, ActionType, Exception, EvaluationContext, EvaluationResult, ResolvedResult,
        RuleRegistry, RuleEvaluator, SteeringRule, InclusionStrategy, SteeringRuleContext,
        AppliedSteeringRules, SteeringRuleLoader, SteeringRuleEngine, ComplianceRequirement,
        ComplianceCategory, ComplianceSeverity, ComplianceValidator, ComplianceViolationReporter,
        ValidationResult, ComplianceViolation, ComplianceContext, SecurityConstraint,
        SecurityConstraintType, SecuritySeverity, SecurityEnforcer, SecurityValidationResult,
        SecurityViolation, SecurityContext, SecurityEvent, SecurityEventType, Role, Permission,
        User, RolePermissions, AccessControlContext, AccessDecision, AccessControlResult,
        AccessLogEntry, ApprovalRequest, ApprovalStatus, AccessControlManager,
        ProjectScope, SharingDeclaration, SharingType, CrossProjectReference, ReferenceType,
        IsolationViolation, ViolationType, ViolationSeverity, IsolationValidationResult,
        ProjectIsolationEnforcer, FeatureFlag, FeatureFlagManager, FlagType, FeatureStatus,
        GraduationStatus, GraduationProgress,
    };
}
