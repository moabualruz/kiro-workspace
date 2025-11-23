//! Code generation system
//!
//! This module provides abstractions for code generation from templates and boilerplates.
//! The generation system is responsible for deterministic, reproducible code generation
//! that respects workspace rules and architectural constraints.

pub mod boilerplate;
pub mod boilerplate_loader;
pub mod boilerplate_registry;
pub mod cache;
pub mod cicd_generator;
pub mod cicd_orchestrator;
pub mod configuration_generator;
pub mod conflict_resolver;
pub mod crud_generator;
pub mod docker_compose_generator;
pub mod documentation_generator;
pub mod enterprise_boilerplate;
pub mod enterprise_boilerplate_discovery;
pub mod enterprise_feature_config;
pub mod enterprise_feature_dependency;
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

// Re-export key types from boilerplate module
pub use boilerplate::{Boilerplate, BoilerplateFile};

// Re-export key types from enterprise boilerplate module
pub use enterprise_boilerplate::{BoilerplateMetadata, FeatureCategory};

// Re-export key types from enterprise feature config module
pub use enterprise_feature_config::FeatureConfig;

// Re-export key types from enterprise boilerplate discovery module
pub use enterprise_boilerplate_discovery::EnterpriseBoilerplateDiscovery;

// Re-export key types from error module
pub use error::{GenerationError, GenerationResult};

// Re-export key types from orchestrator module
pub use orchestrator::{
    GeneratedFile, GenerationConfig, GenerationOutput, GenerationOrchestrator, GenerationStage,
    GenerationStatistics, ValidationError, ValidationResults, ValidationWarning,
};

// Re-export key types from renderer module
pub use renderer::TemplateRenderer;

// Re-export key types from template module
pub use template::{Template, TemplateContext};

// Re-export key types from CICD generator module
pub use cicd_generator::{
    CicdConfig, CicdPlatform, DeploymentManifest, DeploymentTarget, GeneratedCicdConfig,
};

// Re-export key types from CICD orchestrator module
pub use cicd_orchestrator::CicdOrchestrator;

// Re-export key types from Docker Compose generator module
pub use docker_compose_generator::{DockerComposeConfig, DockerComposeGenerator};

// Re-export key types from GitHub Actions generator module
pub use github_actions_generator::{GitHubActionsConfig, GitHubActionsGenerator};

// Re-export key types from Kubernetes generator module
pub use kubernetes_generator::{KubernetesConfig, KubernetesGenerator};

// Re-export key types from observability generator module
pub use observability_generator::{ObservabilityGenerator, ObservabilityGeneratorConfig};

// Re-export key types from CICD generator module (for observability config)
pub use cicd_generator::ObservabilityConfig;

// Re-export key types from standards validation pipeline module
pub use standards_validation_pipeline::{
    PipelineValidationResult, StandardsValidationPipeline,
};

/// Prelude module for convenient imports
///
/// # Example
///
/// ```ignore
/// use workspace_tools::generation::prelude::*;
/// ```
pub mod prelude {
    pub use super::{
        Boilerplate, BoilerplateFile, BoilerplateMetadata, FeatureCategory, FeatureConfig,
        EnterpriseBoilerplateDiscovery, GenerationError, GenerationResult, GeneratedFile,
        GenerationConfig, GenerationOutput, GenerationOrchestrator, GenerationStage,
        GenerationStatistics, ValidationError, ValidationResults, ValidationWarning,
        TemplateRenderer, Template, TemplateContext, CicdConfig, CicdPlatform,
        DeploymentManifest, DeploymentTarget, GeneratedCicdConfig, CicdOrchestrator,
        DockerComposeConfig, DockerComposeGenerator, GitHubActionsConfig, GitHubActionsGenerator,
        KubernetesConfig, KubernetesGenerator, ObservabilityConfig, ObservabilityGenerator,
        ObservabilityGeneratorConfig, PipelineValidationResult, StandardsValidationPipeline,
    };
}
