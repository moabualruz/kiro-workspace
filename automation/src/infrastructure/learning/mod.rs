//! Learning and evolution system
//!
//! This module provides abstractions for workspace learning, pattern extraction,
//! and continuous improvement. The learning system analyzes projects to extract
//! patterns and propose improvements to templates, boilerplates, and workspace rules.

pub mod approval_manager;
pub mod boilerplate_improver;
pub mod boundary_enforcer;
pub mod bulk_learning_coordinator;
pub mod code_generation_integration;
pub mod data_filter;
pub mod error;
pub mod evolution_result_documenter;
pub mod evolution_state_manager;
pub mod improvement_proposals;
pub mod ip_boundary_enforcer;
pub mod learning_system_api;
pub mod learning_system_config;
pub mod pattern_analyzer;
pub mod pattern_extraction;
pub mod resource_storage_integration;
pub mod rule_learner;
pub mod template_optimizer;

pub use approval_manager::{
    ApprovalDecision, ApprovalDecisionRecord, ApprovalRole, ApprovalStatistics,
    LearningApprovalManager, LearningApprovalRequest, LearningApprovalStatus, ProposalType,
};
pub use learning_system_api::{
    LearningSystemAPI, LearningSystemAPIBuilder, LearningSystemConfig, LearningOperationResult,
};
pub use learning_system_config::{
    LearningSystemConfiguration, LearningSystemConfigLoader, LearningSystemConfigBuilder,
};
pub use code_generation_integration::{
    CodeGenerationIntegration, CodeGenerationIntegrationConfig, CodeGenerationWithPatternsResult,
    GeneratedCodeInfo, AutomaticExtractionTrigger,
};
pub use resource_storage_integration::{
    ResourceStorageIntegration, ResourceStorageConfig, ResourceMetadata,
    LoadedResource, ResourceVersion, ResourceUpdateResult,
};
pub use improvement_proposals::{
    ApprovalDecision as ImprovementApprovalDecision, ApprovalRecord as ImprovementApprovalRecord,
    AuditEventType, AuditLogEntry, ImprovementProposal as ImprovementProposalModel,
    ImprovementProposalError, ImprovementProposalResult, ProposalStatus as ImprovementProposalStatus,
    ResourceType,
};
pub use boilerplate_improver::{
    BoilerplateImpactAssessment, BoilerplateImprovementDetector, BoilerplateImprovementProposal,
    BoilerplateImprovementType, BoilerplateImprover, BoilerplateProposalStatus,
    BoilerplateProposalValidator, BoilerplateRiskLevel, BoilerplateValidationResult,
};
pub use boundary_enforcer::{
    AllowedLearningData, DataClassification, EligiblePatterns, ForbiddenLearningData,
    LearningBoundaryConfig, LearningBoundaryEnforcer, ProjectType,
};
pub use error::{LearningError, LearningResult};
pub use pattern_analyzer::{
    ArchitecturalPatternExtractor, CodePatternExtractor, DomainPatternExtractor, NamingConvention,
    NamingPatternExtractor, Pattern, PatternAnalyzer, PatternType,
};
pub use pattern_extraction::{
    PatternExtractionAPI, PatternExtractor, ExtractionConfig, PatternStorage,
    M2PatternExtractionIntegration, M2IntegrationConfig, GeneratedFileInfo, GenerationWithPatternsResult,
    PatternQueryInterface, PatternStatistics,
    ErrorHandler, ErrorRecovery, LogEntry, LogLevel, PatternExtractionError, RecoveryStrategy,
};
pub use rule_learner::{
    EnforcementLevel, RuleImpactAssessment, RuleImprovementDetector, RuleImprovementProposal,
    RuleImprovementType, RuleLearner, RuleProposalGenerator, RuleProposalStatus,
    RuleProposalValidator, RuleRiskLevel, RuleValidationResult,
};
pub use template_optimizer::{
    ImpactAssessment, ImprovementDetector, ImprovementProposal, ImprovementType, ProposalStatus,
    ProposalValidator, RiskLevel, TemplateOptimizer, ValidationResult,
};
// Note: WorkspaceType is re-exported from crate::core to ensure type consistency
pub use bulk_learning_coordinator::{
    AggregatedPattern, BulkLearningCoordinator, BulkLearningResult, DiscoveredPattern,
    FilteringStatistics, LearningOpportunity, OpportunityType, Priority, ProjectData,
};
pub use data_filter::{DataFilter, FilteredDataResult};
pub use evolution_result_documenter::{
    AppliedChangeRecord, ApprovalRecord, DiscoveredPatternRecord, EvolutionCycleDocumentation,
    EvolutionResultDocumenter, EvolutionSummary, ProposedImprovementRecord, RollbackInfo,
};
pub use evolution_state_manager::{
    EvolutionPhase, EvolutionPhaseTransition, EvolutionSession, EvolutionSessionStatus,
    EvolutionState, EvolutionStateManager, StateTransition,
};
pub use ip_boundary_enforcer::{
    IPBoundaryEnforcer, IPBoundaryRules, IPBoundaryViolation, IPBoundaryViolationType,
};

// Note: ApprovalRequest and ApprovalStatus are defined in workflow module, not here
// The learning module uses LearningApprovalRequest and LearningApprovalStatus to avoid conflicts

/// Re-export commonly used types
pub mod prelude {
    pub use crate::infrastructure::learning::{
        AggregatedPattern,
        AllowedLearningData,
        AppliedChangeRecord,
        ApprovalDecision,
        ApprovalDecisionRecord,
        ApprovalRecord,
        ApprovalRole,
        ApprovalStatistics,
        ArchitecturalPatternExtractor,
        AuditEventType,
        AuditLogEntry,
        BoilerplateImpactAssessment,
        BoilerplateImprovementDetector,
        BoilerplateImprovementProposal,
        BoilerplateImprovementType,
        BoilerplateImprover,
        BoilerplateProposalStatus,
        BoilerplateProposalValidator,
        BoilerplateRiskLevel,
        BoilerplateValidationResult,
        BulkLearningCoordinator,
        BulkLearningResult,
        AutomaticExtractionTrigger,
        CodeGenerationIntegration,
        CodeGenerationIntegrationConfig,
        CodeGenerationWithPatternsResult,
        CodePatternExtractor,
        GeneratedCodeInfo,
        DataClassification,
        DataFilter,
        DiscoveredPattern,
        DiscoveredPatternRecord,
        DomainPatternExtractor,
        EligiblePatterns,
        EnforcementLevel,
        ErrorHandler,
        ErrorRecovery,
        EvolutionCycleDocumentation,
        EvolutionPhase,
        EvolutionPhaseTransition,
        EvolutionResultDocumenter,
        // Note: ApprovalRequest and ApprovalStatus are from workflow module, not exported here
        EvolutionSession,
        EvolutionSessionStatus,
        EvolutionState,
        EvolutionStateManager,
        EvolutionSummary,
        ExtractionConfig,
        FilteredDataResult,
        FilteringStatistics,
        ForbiddenLearningData,
        GeneratedFileInfo,
        GenerationWithPatternsResult,
        IPBoundaryEnforcer,
        IPBoundaryRules,
        IPBoundaryViolation,
        IPBoundaryViolationType,
        ImpactAssessment,
        ImprovementApprovalDecision,
        ImprovementApprovalRecord,
        ImprovementDetector,
        ImprovementProposalError,
        ImprovementProposalModel,
        ImprovementProposalResult,
        ImprovementProposalStatus,
        ImprovementType,
        LearningApprovalManager,
        LearningApprovalRequest,
        LearningApprovalStatus,
        LearningBoundaryConfig,
        LearningBoundaryEnforcer,
        LearningError,
        LearningOpportunity,
        LearningOperationResult,
        LearningResult,
        LearningSystemAPI,
        LearningSystemAPIBuilder,
        LearningSystemConfig,
        LearningSystemConfiguration,
        LearningSystemConfigBuilder,
        LearningSystemConfigLoader,
        LogEntry,
        LogLevel,
        M2IntegrationConfig,
        M2PatternExtractionIntegration,
        NamingConvention,
        NamingPatternExtractor,
        OpportunityType,
        Pattern,
        PatternAnalyzer,
        PatternExtractionAPI,
        PatternExtractionError,
        PatternExtractor,
        PatternQueryInterface,
        PatternStatistics,
        PatternStorage,
        PatternType,
        Priority,
        ProjectData,
        ProjectType,
        ProposalType,
        ProposalValidator,
        ProposedImprovementRecord,
        ResourceType,
        RiskLevel,
        RollbackInfo,
        RuleImpactAssessment,
        RuleImprovementDetector,
        RuleImprovementProposal,
        RuleImprovementType,
        RuleLearner,
        RuleProposalGenerator,
        RuleProposalStatus,
        RuleProposalValidator,
        RuleRiskLevel,
        RuleValidationResult,
        ResourceMetadata,
        ResourceStorageConfig,
        ResourceStorageIntegration,
        ResourceUpdateResult,
        ResourceVersion,
        LoadedResource,
        StateTransition,
        TemplateOptimizer,
        ValidationResult,
    };
}

