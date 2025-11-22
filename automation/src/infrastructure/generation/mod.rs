//! Code generation system
//!
//! This module provides abstractions for code generation from templates and boilerplates.
//! The generation system is responsible for deterministic, reproducible code generation
//! that respects workspace rules and architectural constraints.

pub mod boilerplate;
pub mod boilerplate_generation_integration_tests;
pub mod boilerplate_loader;
pub mod boilerplate_registry;
pub mod cache;
pub mod configuration_generator;
pub mod enterprise_boilerplate;
pub mod enterprise_boilerplate_discovery;
pub mod enterprise_feature_config;
pub mod enterprise_feature_dependency;
pub mod cicd_generator;
pub mod cicd_orchestrator;
pub mod conflict_resolver;
pub mod crud_generator;
pub mod docker_compose_generator;
pub mod documentation_generator;
pub mod documentation_generator_property_tests;
pub mod error;
pub mod github_actions_generator;
pub mod graphql_generator;
pub mod kubernetes_generator;
pub mod llm_refinement_integration;
pub mod migration_generator;
pub mod mode2_executor;
pub mod mode2_sandbox;
pub mod mode2_validation;
pub mod observability_generator;
pub mod orchestrator;
pub mod precedence;
pub mod project_generator;
pub mod project_generator_property_tests;
pub mod project_generator_unit_tests;
pub mod registry;
pub mod renderer;
pub mod spec_generator;
pub mod standards_applier;
pub mod standards_integration;
pub mod standards_validation_integration;
pub mod standards_validation_metrics;
pub mod standards_validation_pipeline;
pub mod standards_workflow_integration;
pub mod template;
pub mod template_activation;
pub mod template_test_executor;
pub mod template_test_reporting;
pub mod template_testing;
pub mod template_validator;
pub mod technology_stack_property_tests;

pub use boilerplate::{
    Boilerplate, BoilerplateApplicationResult, BoilerplateApplier, BoilerplateCompatibility,
    BoilerplateFile, BoilerplateInheritance,
};
pub use boilerplate_loader::BoilerplateLoader;
pub use boilerplate_registry::{
    BoilerplateRegistry, BoilerplateRegistryEntry, ChangelogEntry, RegistryBoilerplateCompatibility,
};
pub use cache::{CacheStats, TemplateCache};
pub use configuration_generator::{
    ComplianceConfigurationGenerator, ConfigurationFileGenerator, MonitoringConfigurationGenerator,
    MultiTenancyConfigurationGenerator, SecurityConfigurationGenerator,
};
pub use enterprise_boilerplate::{
    BoilerplateMetadata, EnterpriseFeature, FeatureCategory, TechnologyStack,
};
pub use enterprise_boilerplate_discovery::{
    CacheStatistics, EnterpriseBoilerplateDiscovery,
};
pub use enterprise_feature_config::{
    ComplianceFeatureModule, ConfigurationFile, DirectoryDefinition, EnterpriseFeatureModule,
    FeatureCategory as FeatureConfigCategory, FeatureConfig, FileDefinition, MonitoringFeatureModule,
    MultiTenancyFeatureModule, ProjectStructure, SecurityFeatureModule,
};
pub use enterprise_feature_dependency::{
    FeatureCompatibilityValidator, FeatureDependencyGraph,
};
pub use cicd_generator::{
    CicdConfig, CicdPlatform, DeploymentManifest, DeploymentTarget, GeneratedCicdConfig,
    ObservabilityConfig,
};
pub use cicd_orchestrator::CicdOrchestrator;
pub use conflict_resolver::{
    ConflictDetectionResult, ConflictDetector, ConflictResolutionRule, ConflictResolutionStrategy,
    ConflictResolver,
};
pub use crud_generator::{
    CrudEndpointConfig, CrudEndpointValidator, CrudGenerator, CrudOperation, GeneratedCrudEndpoint,
    QualityGateChecks,
};
pub use docker_compose_generator::{DockerComposeConfig, DockerComposeGenerator};
pub use documentation_generator::{
    DocumentationGenerator, DocumentationGeneratorConfig, EnterpriseDocumentation,
};
pub use error::{GenerationError, GenerationResult};
pub use github_actions_generator::{
    GeneratedGitHubActionsWorkflow, GitHubActionsConfig, GitHubActionsGenerator,
};
pub use graphql_generator::{
    GeneratedGraphQLSchema, GraphQLGenerator, GraphQLOperation, GraphQLQualityGateChecks,
    GraphQLSchemaConfig, GraphQLSchemaType, GraphQLSchemaValidator,
};
pub use kubernetes_generator::{KubernetesConfig, KubernetesGenerator};
pub use llm_refinement_integration::{
    FileRefinementResult, LLMRefinementConfig, LLMRefinementIntegration,
};
pub use migration_generator::{
    DatabaseDialect, GeneratedMigration, MigrationConfig, MigrationGenerator, MigrationOperation,
    MigrationQualityGateChecks, MigrationValidator,
};
pub use mode2_executor::{
    LLMClient, Mode2Config, Mode2Context, Mode2Executor, Mode2Result,
};
pub use mode2_sandbox::{AuditEntry, Mode2Sandbox, ResourceLimits, SandboxConfig, SandboxContext};
pub use mode2_validation::{FileValidationResult, Mode2ValidationConfig, Mode2Validator};
pub use observability_generator::{ObservabilityGenerator, ObservabilityGeneratorConfig};
pub use orchestrator::{
    GeneratedFile, GenerationConfig, GenerationOrchestrator, GenerationOutput, GenerationStage,
    GenerationStatistics, ValidationError, ValidationResults, ValidationWarning,
};
pub use precedence::{
    ConflictResolution, OverrideMarker, PrioritizedTemplate, TemplateConflict,
    TemplatePrecedenceEngine, TemplatePriority,
};
pub use project_generator::{
    CICDFile, ConfigurationFile as ProjectConfigurationFile,
    DirectoryDefinition as ProjectDirectoryDefinition,
    DocumentationFile, FileDefinition as ProjectFileDefinition, GeneratedProject,
    GenerationConfig as ProjectGenerationConfig, ProjectGenerator, ProjectMetadata,
    ProjectStructure as ProjectProjectStructure, SourceFile,
};
pub use registry::{RegistryEntry, TemplateRegistry};
pub use renderer::TemplateRenderer;
pub use spec_generator::{
    DesignGenerator, GeneratedSpecification, RequirementsGenerator, SpecGenerationResult,
    SpecGeneratorConfig, SpecificationGenerator, SpecificationMetadata, TaskListGenerator,
};
pub use standards_applier::{
    ArchitecturalPattern, ComplianceResult, ComplianceViolation, EnforcementLevel,
    GovernanceRule, LayerDefinition, ProjectInfo, StandardsApplier, ViolationSeverity,
};
pub use standards_integration::StandardsIntegration;
pub use standards_validation_integration::{
    StandardsValidationExtension, StandardsValidationIntegration,
};
pub use standards_validation_metrics::{
    MetricsCollector, MetricsSummary, ValidationMetrics,
};
pub use standards_validation_pipeline::{
    PipelineValidationResult, StandardsValidationPipeline,
};
pub use standards_workflow_integration::{
    StandardsWorkflowConfig, StandardsWorkflowIntegration, StandardsWorkflowResult,
};
pub use template::{Template, TemplateCompatibility, TemplateContext};
pub use template_activation::{
    ActivationAuditTrail, ActivationStatus, ActivationStatusTracker, TemplateActivationManager,
    TemplateActivationWorkflow,
};
pub use template_test_executor::TemplateTestExecutor;
pub use template_test_reporting::{
    ActivationReadiness, ActivationReadinessChecker, ReportFormat, TestReportGenerator,
};
pub use template_testing::{
    ActivationApproval, ApprovalDecision, CoverageMetrics, SampleProjectType,
    SandboxConfig as TemplateSandboxConfig, SandboxEnvironment, SandboxState, TemplateActivation,
    TemplateTestReport, TestResult, ValidationCheck, ValidationResult, ValidationStatus,
};
pub use template_validator::TemplateValidator;

/// Re-export commonly used types
pub mod prelude {
    pub use crate::infrastructure::generation::{
        ActivationApproval, ActivationAuditTrail, ActivationReadiness, ActivationReadinessChecker,
        ActivationStatus, ActivationStatusTracker, ApprovalDecision, AuditEntry, Boilerplate,
        BoilerplateApplicationResult, BoilerplateApplier, BoilerplateCompatibility,
        BoilerplateFile, BoilerplateInheritance, BoilerplateLoader, BoilerplateMetadata,
        CacheStats, CacheStatistics, CicdConfig,
        CicdOrchestrator, CicdPlatform, ComplianceFeatureModule, ConfigurationFile,
        ConflictDetectionResult, ConflictDetector,
        ConflictResolution, ConflictResolutionRule, ConflictResolutionStrategy, ConflictResolver,
        CoverageMetrics, CrudEndpointConfig, CrudEndpointValidator, CrudGenerator, CrudOperation,
        DatabaseDialect, DeploymentManifest, DeploymentTarget, DesignGenerator,
        DirectoryDefinition, DockerComposeConfig, DockerComposeGenerator, DocumentationGenerator,
        DocumentationGeneratorConfig, EnterpriseBoilerplateDiscovery,
        EnterpriseDocumentation, EnterpriseFeature, EnterpriseFeatureModule, FeatureCategory, FeatureCompatibilityValidator,
        FeatureConfig, FeatureDependencyGraph, FileDefinition,
        FileRefinementResult, FileValidationResult,
        GeneratedCicdConfig, GeneratedCrudEndpoint, GeneratedFile, GeneratedGitHubActionsWorkflow,
        GeneratedGraphQLSchema, GeneratedMigration, GeneratedSpecification, GenerationConfig,
        GenerationError, GenerationOrchestrator, GenerationOutput, GenerationResult,
        GenerationStage, GenerationStatistics, GitHubActionsConfig, GitHubActionsGenerator,
        GraphQLGenerator, GraphQLOperation, GraphQLQualityGateChecks, GraphQLSchemaConfig,
        GraphQLSchemaType, GraphQLSchemaValidator, KubernetesConfig, KubernetesGenerator,
        LLMClient, MigrationConfig, MigrationGenerator, MigrationOperation,
        MigrationQualityGateChecks, MigrationValidator, Mode2Config, Mode2Context, Mode2Executor,
        Mode2Result, Mode2Sandbox, Mode2ValidationConfig, Mode2Validator, MonitoringFeatureModule,
        MultiTenancyFeatureModule, ObservabilityConfig,
        ObservabilityGenerator, ObservabilityGeneratorConfig, OverrideMarker, PrioritizedTemplate,
        ProjectStructure, QualityGateChecks, RegistryEntry, ReportFormat, RequirementsGenerator,
        ResourceLimits, SampleProjectType, SandboxConfig, SandboxConfig as TemplateSandboxConfig,
        SandboxContext, SandboxEnvironment, SandboxState, SecurityFeatureModule,
        SpecGenerationResult, SpecGeneratorConfig,
        SpecificationGenerator, SpecificationMetadata, ArchitecturalPattern, ComplianceResult,
        ComplianceViolation, EnforcementLevel, GovernanceRule, LayerDefinition, ProjectInfo,
        StandardsApplier, ViolationSeverity, StandardsValidationExtension,
        StandardsValidationIntegration, StandardsValidationPipeline, StandardsWorkflowConfig,
        StandardsWorkflowIntegration, StandardsWorkflowResult, TaskListGenerator,
        MetricsCollector, MetricsSummary, ValidationMetrics, Template,
        TemplateActivation, TemplateActivationManager, TemplateActivationWorkflow, TemplateCache,
        TemplateCompatibility, TemplateConflict, TemplateContext, TemplatePrecedenceEngine,
        TemplatePriority, TemplateRegistry, TemplateRenderer, TemplateTestExecutor,
        TemplateTestReport, TemplateValidator, TestReportGenerator, TestResult, TechnologyStack,
        ValidationCheck, ValidationError, ValidationResult, ValidationResults, ValidationStatus,
        ValidationWarning,
    };
}

