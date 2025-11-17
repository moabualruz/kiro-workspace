//! Learning and evolution system
//!
//! This module provides abstractions for workspace learning, pattern extraction,
//! and continuous improvement. The learning system analyzes projects to extract
//! patterns and propose improvements to templates, boilerplates, and workspace rules.

pub mod error;
pub mod pattern_analyzer;
pub mod template_optimizer;
pub mod boilerplate_improver;
pub mod rule_learner;
pub mod approval_manager;
pub mod boundary_enforcer;
pub mod data_filter;
pub mod ip_boundary_enforcer;
pub mod evolution_state_manager;
pub mod bulk_learning_coordinator;
pub mod evolution_result_documenter;

pub use error::{LearningError, LearningResult};
pub use pattern_analyzer::{
    Pattern, PatternType, PatternAnalyzer, NamingPatternExtractor,
    ArchitecturalPatternExtractor, DomainPatternExtractor, CodePatternExtractor,
    NamingConvention,
};
pub use template_optimizer::{
    ImprovementProposal, ImprovementType, ImpactAssessment, RiskLevel,
    ProposalStatus, TemplateOptimizer, ImprovementDetector, ProposalValidator,
    ValidationResult,
};
pub use boilerplate_improver::{
    BoilerplateImprovementProposal, BoilerplateImprovementType, BoilerplateImpactAssessment,
    BoilerplateRiskLevel, BoilerplateProposalStatus, BoilerplateImprover,
    BoilerplateImprovementDetector, BoilerplateProposalValidator, BoilerplateValidationResult,
};
pub use rule_learner::{
    RuleImprovementProposal, RuleImprovementType, RuleImpactAssessment,
    RuleRiskLevel, RuleProposalStatus, EnforcementLevel, RuleLearner,
    RuleImprovementDetector, RuleProposalGenerator, RuleProposalValidator, RuleValidationResult,
};
pub use approval_manager::{
    ApprovalRole, ApprovalDecision, LearningApprovalStatus, ProposalType,
    ApprovalDecisionRecord, LearningApprovalRequest, LearningApprovalManager, ApprovalStatistics,
};
pub use boundary_enforcer::{
    DataClassification, ProjectType, WorkspaceType, AllowedLearningData, ForbiddenLearningData,
    EligiblePatterns, LearningBoundaryConfig, LearningBoundaryEnforcer,
};
pub use data_filter::{FilteredDataResult, DataFilter};
pub use ip_boundary_enforcer::{
    IPBoundaryViolationType, IPBoundaryViolation, IPBoundaryRules, IPBoundaryEnforcer,
};
pub use evolution_state_manager::{
    EvolutionState, EvolutionPhase, StateTransition, EvolutionPhaseTransition,
    EvolutionStateManager, EvolutionSession, EvolutionSessionStatus,
};
pub use bulk_learning_coordinator::{
    BulkLearningResult, DiscoveredPattern, FilteringStatistics, BulkLearningCoordinator,
    ProjectData, AggregatedPattern, LearningOpportunity, OpportunityType, Priority,
};
pub use evolution_result_documenter::{
    EvolutionCycleDocumentation, DiscoveredPatternRecord, ProposedImprovementRecord,
    ApprovalRecord, AppliedChangeRecord, EvolutionSummary, RollbackInfo,
    EvolutionResultDocumenter,
};

// Note: ApprovalRequest and ApprovalStatus are defined in workflow module, not here
// The learning module uses LearningApprovalRequest and LearningApprovalStatus to avoid conflicts

/// Re-export commonly used types
pub mod prelude {
    pub use crate::learning::{
        LearningError, LearningResult,
        Pattern, PatternType, PatternAnalyzer, NamingPatternExtractor,
        ArchitecturalPatternExtractor, DomainPatternExtractor, CodePatternExtractor,
        NamingConvention,
        ImprovementProposal, ImprovementType, ImpactAssessment, RiskLevel,
        ProposalStatus, TemplateOptimizer, ImprovementDetector, ProposalValidator,
        ValidationResult,
        BoilerplateImprovementProposal, BoilerplateImprovementType, BoilerplateImpactAssessment,
        BoilerplateRiskLevel, BoilerplateProposalStatus, BoilerplateImprover,
        BoilerplateImprovementDetector, BoilerplateProposalValidator, BoilerplateValidationResult,
        RuleImprovementProposal, RuleImprovementType, RuleImpactAssessment,
        RuleRiskLevel, RuleProposalStatus, EnforcementLevel, RuleLearner,
        RuleImprovementDetector, RuleProposalGenerator, RuleProposalValidator, RuleValidationResult,
        ApprovalRole, ApprovalDecision, LearningApprovalStatus, ProposalType,
        ApprovalDecisionRecord, LearningApprovalRequest, LearningApprovalManager, ApprovalStatistics,
        DataClassification, ProjectType, WorkspaceType, AllowedLearningData, ForbiddenLearningData,
        EligiblePatterns, LearningBoundaryConfig, LearningBoundaryEnforcer,
        FilteredDataResult, DataFilter,
        IPBoundaryViolationType, IPBoundaryViolation, IPBoundaryRules, IPBoundaryEnforcer,
        EvolutionState, EvolutionPhase, StateTransition, EvolutionPhaseTransition,
        EvolutionStateManager, EvolutionSession, EvolutionSessionStatus,
        BulkLearningResult, DiscoveredPattern, FilteringStatistics, BulkLearningCoordinator,
        ProjectData, AggregatedPattern, LearningOpportunity, OpportunityType, Priority,
        EvolutionCycleDocumentation, DiscoveredPatternRecord, ProposedImprovementRecord,
        ApprovalRecord, AppliedChangeRecord, EvolutionSummary, RollbackInfo,
        EvolutionResultDocumenter,
        // Note: ApprovalRequest and ApprovalStatus are from workflow module, not exported here
    };
}
