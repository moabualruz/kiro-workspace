//! Code generation system
//!
//! This module provides abstractions for code generation from templates and boilerplates.
//! The generation system is responsible for deterministic, reproducible code generation
//! that respects workspace rules and architectural constraints.

pub mod error;
pub mod template;
pub mod renderer;
pub mod cache;
pub mod registry;
pub mod boilerplate_registry;
pub mod boilerplate;
pub mod boilerplate_loader;
pub mod precedence;
pub mod conflict_resolver;
pub mod crud_generator;
pub mod graphql_generator;
pub mod migration_generator;
pub mod cicd_generator;
pub mod github_actions_generator;
pub mod kubernetes_generator;
pub mod docker_compose_generator;
pub mod observability_generator;
pub mod cicd_orchestrator;
pub mod spec_generator;
pub mod orchestrator;
pub mod mode2_executor;
pub mod mode2_validation;
pub mod mode2_sandbox;
pub mod standards_integration;
pub mod template_testing;
pub mod template_validator;
pub mod template_test_executor;
pub mod template_test_reporting;
pub mod template_activation;

pub use error::{GenerationError, GenerationResult};
pub use template::{Template, TemplateContext, TemplateCompatibility};
pub use renderer::TemplateRenderer;
pub use cache::{TemplateCache, CacheStats};
pub use registry::{TemplateRegistry, RegistryEntry};
pub use boilerplate_registry::{
    BoilerplateRegistry, BoilerplateRegistryEntry, RegistryBoilerplateCompatibility,
    ChangelogEntry,
};
pub use boilerplate::{
    Boilerplate, BoilerplateFile, BoilerplateCompatibility, BoilerplateInheritance,
    BoilerplateApplier, BoilerplateApplicationResult,
};
pub use boilerplate_loader::BoilerplateLoader;
pub use precedence::{
    TemplatePriority, PrioritizedTemplate, OverrideMarker, TemplateConflict,
    ConflictResolution, TemplatePrecedenceEngine,
};
pub use conflict_resolver::{
    ConflictResolutionStrategy, ConflictResolutionRule, ConflictResolver,
    ConflictDetectionResult, ConflictDetector,
};
pub use crud_generator::{
    CrudGenerator, CrudOperation, CrudEndpointConfig, GeneratedCrudEndpoint,
    QualityGateChecks, CrudEndpointValidator,
};
pub use graphql_generator::{
    GraphQLGenerator, GraphQLOperation, GraphQLSchemaConfig, GeneratedGraphQLSchema,
    GraphQLSchemaType, GraphQLQualityGateChecks, GraphQLSchemaValidator,
};
pub use migration_generator::{
    MigrationGenerator, MigrationOperation, DatabaseDialect, MigrationConfig,
    GeneratedMigration, MigrationQualityGateChecks, MigrationValidator,
};
pub use cicd_generator::{
    CicdPlatform, DeploymentTarget, CicdConfig, GeneratedCicdConfig,
    DeploymentManifest, ObservabilityConfig,
};
pub use github_actions_generator::{
    GitHubActionsConfig, GeneratedGitHubActionsWorkflow, GitHubActionsGenerator,
};
pub use kubernetes_generator::{
    KubernetesConfig, KubernetesGenerator,
};
pub use docker_compose_generator::{
    DockerComposeConfig, DockerComposeGenerator,
};
pub use observability_generator::{
    ObservabilityGeneratorConfig, ObservabilityGenerator,
};
pub use cicd_orchestrator::CicdOrchestrator;
pub use spec_generator::{
    SpecGeneratorConfig, GeneratedSpecification, SpecificationMetadata,
    RequirementsGenerator, DesignGenerator, TaskListGenerator, SpecificationGenerator,
    SpecGenerationResult,
};
pub use orchestrator::{
    GenerationOrchestrator, GenerationConfig, GeneratedFile, GenerationOutput,
    ValidationResults, ValidationError, ValidationWarning, GenerationStatistics,
    GenerationStage,
};
pub use mode2_executor::{
    Mode2Executor, Mode2Config, Mode2Context, Mode2Result, FileRefinementResult,
    LLMClient,
};
pub use mode2_validation::{
    Mode2Validator, Mode2ValidationConfig, FileValidationResult,
};
pub use mode2_sandbox::{
    Mode2Sandbox, SandboxConfig, SandboxContext, ResourceLimits, AuditEntry,
};
pub use standards_integration::StandardsIntegration;
pub use template_testing::{
    SandboxEnvironment, SandboxState, SandboxConfig as TemplateSandboxConfig,
    ValidationResult, ValidationCheck, ValidationStatus,
    SampleProjectType, TestResult, CoverageMetrics, TemplateTestReport,
    ActivationApproval, ApprovalDecision, TemplateActivation,
};
pub use template_validator::TemplateValidator;
pub use template_test_executor::TemplateTestExecutor;
pub use template_test_reporting::{
    TestReportGenerator, ReportFormat, ActivationReadinessChecker, ActivationReadiness,
};
pub use template_activation::{
    TemplateActivationManager, ActivationAuditTrail, TemplateActivationWorkflow,
    ActivationStatusTracker, ActivationStatus,
};

/// Re-export commonly used types
pub mod prelude {
    pub use crate::generation::{
        GenerationError, GenerationResult, Template, TemplateContext, TemplateCompatibility,
        TemplateRenderer, TemplateCache, CacheStats, TemplateRegistry, RegistryEntry,
        Boilerplate, BoilerplateFile, BoilerplateCompatibility, BoilerplateInheritance,
        BoilerplateApplier, BoilerplateApplicationResult, BoilerplateLoader,
        TemplatePriority, PrioritizedTemplate, OverrideMarker, TemplateConflict,
        ConflictResolution, TemplatePrecedenceEngine,
        ConflictResolutionStrategy, ConflictResolutionRule, ConflictResolver,
        ConflictDetectionResult, ConflictDetector,
        CrudGenerator, CrudOperation, CrudEndpointConfig, GeneratedCrudEndpoint,
        QualityGateChecks, CrudEndpointValidator,
        GraphQLGenerator, GraphQLOperation, GraphQLSchemaConfig, GeneratedGraphQLSchema,
        GraphQLSchemaType, GraphQLQualityGateChecks, GraphQLSchemaValidator,
        MigrationGenerator, MigrationOperation, DatabaseDialect, MigrationConfig,
        GeneratedMigration, MigrationQualityGateChecks, MigrationValidator,
        CicdPlatform, DeploymentTarget, CicdConfig, GeneratedCicdConfig,
        DeploymentManifest, ObservabilityConfig,
        GitHubActionsConfig, GeneratedGitHubActionsWorkflow, GitHubActionsGenerator,
        KubernetesConfig, KubernetesGenerator,
        DockerComposeConfig, DockerComposeGenerator,
        ObservabilityGeneratorConfig, ObservabilityGenerator,
        CicdOrchestrator,
        SpecGeneratorConfig, GeneratedSpecification, SpecificationMetadata,
        RequirementsGenerator, DesignGenerator, TaskListGenerator, SpecificationGenerator,
        SpecGenerationResult,
        GenerationOrchestrator, GenerationConfig, GeneratedFile, GenerationOutput,
        ValidationResults, ValidationError, ValidationWarning, GenerationStatistics,
        GenerationStage,
        Mode2Executor, Mode2Config, Mode2Context, Mode2Result, FileRefinementResult,
        LLMClient,
        Mode2Validator, Mode2ValidationConfig, FileValidationResult,
        Mode2Sandbox, SandboxConfig, SandboxContext, ResourceLimits, AuditEntry,
        SandboxEnvironment, SandboxState, SandboxConfig as TemplateSandboxConfig,
        ValidationResult, ValidationCheck, ValidationStatus,
        SampleProjectType, TestResult, CoverageMetrics, TemplateTestReport,
        ActivationApproval, ApprovalDecision, TemplateActivation,
        TemplateValidator, TemplateTestExecutor,
        TestReportGenerator, ReportFormat, ActivationReadinessChecker, ActivationReadiness,
        TemplateActivationManager, ActivationAuditTrail, TemplateActivationWorkflow,
        ActivationStatusTracker, ActivationStatus,
    };
}
