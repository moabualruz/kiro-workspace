//! CI/CD configuration generator
//!
//! Generates CI/CD pipeline configurations, deployment manifests, and observability
//! configurations for projects. Supports multiple platforms and deployment targets.

use serde::{Deserialize, Serialize};

/// CI/CD platform type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CicdPlatform {
    GitHubActions,
    GitLabCi,
    Jenkins,
    AzurePipelines,
}

/// Deployment target type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DeploymentTarget {
    Kubernetes,
    DockerCompose,
    Terraform,
    Serverless,
}

/// CI/CD configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CicdConfig {
    pub platform: CicdPlatform,
    pub deployment_target: DeploymentTarget,
    pub project_name: String,
    pub language: String,
    pub framework: String,
}


impl CicdPlatform {
    /// Get the platform name
    pub fn name(&self) -> &'static str {
        match self {
            CicdPlatform::GitHubActions => "github_actions",
            CicdPlatform::GitLabCi => "gitlab_ci",
            CicdPlatform::Jenkins => "jenkins",
            CicdPlatform::AzurePipelines => "azure_pipelines",
        }
    }
}

impl DeploymentTarget {
    /// Get the target name
    pub fn name(&self) -> &'static str {
        match self {
            DeploymentTarget::Kubernetes => "kubernetes",
            DeploymentTarget::DockerCompose => "docker_compose",
            DeploymentTarget::Terraform => "terraform",
            DeploymentTarget::Serverless => "serverless",
        }
    }
}

/// Generated CI/CD configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedCicdConfig {
    pub platform: CicdPlatform,
    pub deployment_target: DeploymentTarget,
    pub pipeline_config: String,
    pub deployment_manifests: Vec<DeploymentManifest>,
    pub observability_config: ObservabilityConfig,
}

/// Deployment manifest
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeploymentManifest {
    pub filename: String,
    pub content: String,
    pub manifest_type: String,
}

/// Observability configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObservabilityConfig {
    pub metrics_enabled: bool,
    pub logging_enabled: bool,
    pub tracing_enabled: bool,
    pub prometheus_config: Option<String>,
    pub grafana_dashboards: Vec<String>,
    pub alert_rules: Vec<String>,
}
