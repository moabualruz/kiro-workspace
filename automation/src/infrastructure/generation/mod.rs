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
pub mod cicd_generator;
pub mod cicd_orchestrator;
pub mod configuration_generator;
pub mod conflict_resolver;
pub mod crud_generator;
pub mod docker_compose_generator;
pub mod documentation_generator;
pub mod documentation_generator_property_tests;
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
pub mod technology_stack_property_tests;
pub mod template;
pub mod template_activation;
pub mod template_test_executor;
pub mod template_test_reporting;
pub mod template_testing;
pub mod template_validator;

pub use boilerplate::{Boilerplate, BoilerplateFile};
pub use cicd_generator::{
    CicdConfig, CicdPlatform, DeploymentManifest, DeploymentTarget, GeneratedCicdConfig,
    ObservabilityConfig,
};
pub use docker_compose_generator::{DockerComposeConfig, DockerComposeGenerator};
pub use enterprise_boilerplate::{BoilerplateMetadata, FeatureCategory};
pub use enterprise_boilerplate_discovery::EnterpriseBoilerplateDiscovery;
pub use enterprise_feature_config::FeatureConfig;
pub use error::{GenerationError, GenerationResult};
pub use github_actions_generator::{GitHubActionsConfig, GitHubActionsGenerator};
pub use kubernetes_generator::{KubernetesConfig, KubernetesGenerator};
pub use observability_generator::{ObservabilityGenerator, ObservabilityGeneratorConfig};
pub use orchestrator::{
    GeneratedFile, GenerationConfig, GenerationOutput, GenerationStage, GenerationStatistics,
    ValidationError, ValidationResults, ValidationWarning,
};
pub use renderer::TemplateRenderer;
pub use standards_validation_pipeline::{PipelineValidationResult, StandardsValidationPipeline};
pub use template::{Template, TemplateContext};

/// Re-export commonly used types
pub mod prelude {}
