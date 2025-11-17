//! CI/CD orchestrator
//!
//! Orchestrates CI/CD configuration generation across multiple platforms and deployment targets.

use crate::generation::{
    CicdConfig, CicdPlatform, DeploymentTarget, DockerComposeConfig, DockerComposeGenerator,
    GeneratedCicdConfig, GenerationError, GenerationResult, GitHubActionsConfig,
    GitHubActionsGenerator, KubernetesConfig, KubernetesGenerator, ObservabilityGenerator,
    ObservabilityGeneratorConfig, DeploymentManifest, ObservabilityConfig,
};

/// CI/CD orchestrator for generating complete CI/CD configurations
pub struct CicdOrchestrator;

impl CicdOrchestrator {
    /// Generate complete CI/CD configuration
    pub fn generate(config: &CicdConfig) -> GenerationResult<GeneratedCicdConfig> {
        // Generate pipeline configuration
        let pipeline_config = Self::generate_pipeline(&config)?;

        // Generate deployment manifests
        let deployment_manifests = Self::generate_deployment_manifests(&config)?;

        // Generate observability configuration
        let observability_config = Self::generate_observability(&config)?;

        Ok(GeneratedCicdConfig {
            platform: config.platform,
            deployment_target: config.deployment_target,
            pipeline_config,
            deployment_manifests,
            observability_config,
        })
    }

    fn generate_pipeline(config: &CicdConfig) -> GenerationResult<String> {
        match config.platform {
            CicdPlatform::GitHubActions => {
                let gh_config = GitHubActionsConfig {
                    project_name: config.project_name.clone(),
                    language: config.language.clone(),
                    framework: config.framework.clone(),
                    include_security_scan: true,
                    include_coverage: true,
                    deployment_enabled: true,
                };

                let build_workflow = GitHubActionsGenerator::generate_build_workflow(&gh_config)?;
                Ok(build_workflow.content)
            }
            CicdPlatform::GitLabCi => {
                Ok(Self::generate_gitlab_ci(&config)?)
            }
            CicdPlatform::Jenkins => {
                Ok(Self::generate_jenkinsfile(&config)?)
            }
            CicdPlatform::AzurePipelines => {
                Ok(Self::generate_azure_pipelines(&config)?)
            }
        }
    }

    fn generate_deployment_manifests(config: &CicdConfig) -> GenerationResult<Vec<DeploymentManifest>> {
        match config.deployment_target {
            DeploymentTarget::Kubernetes => {
                let k8s_config = KubernetesConfig {
                    project_name: config.project_name.clone(),
                    namespace: "default".to_string(),
                    image: format!("{}:latest", config.project_name),
                    replicas: 3,
                    port: 8080,
                    cpu_request: "100m".to_string(),
                    memory_request: "128Mi".to_string(),
                    cpu_limit: "500m".to_string(),
                    memory_limit: "512Mi".to_string(),
                };

                let mut manifests = vec![];

                manifests.push(DeploymentManifest {
                    filename: "k8s/deployment.yaml".to_string(),
                    content: KubernetesGenerator::generate_deployment(&k8s_config)?,
                    manifest_type: "Deployment".to_string(),
                });

                manifests.push(DeploymentManifest {
                    filename: "k8s/service.yaml".to_string(),
                    content: KubernetesGenerator::generate_service(&k8s_config)?,
                    manifest_type: "Service".to_string(),
                });

                manifests.push(DeploymentManifest {
                    filename: "k8s/configmap.yaml".to_string(),
                    content: KubernetesGenerator::generate_configmap(&k8s_config)?,
                    manifest_type: "ConfigMap".to_string(),
                });

                manifests.push(DeploymentManifest {
                    filename: "k8s/ingress.yaml".to_string(),
                    content: KubernetesGenerator::generate_ingress(&k8s_config)?,
                    manifest_type: "Ingress".to_string(),
                });

                manifests.push(DeploymentManifest {
                    filename: "k8s/hpa.yaml".to_string(),
                    content: KubernetesGenerator::generate_hpa(&k8s_config)?,
                    manifest_type: "HorizontalPodAutoscaler".to_string(),
                });

                Ok(manifests)
            }
            DeploymentTarget::DockerCompose => {
                let dc_config = DockerComposeConfig {
                    project_name: config.project_name.clone(),
                    image: format!("{}:latest", config.project_name),
                    port: 8080,
                    environment_vars: vec![
                        ("NODE_ENV".to_string(), "production".to_string()),
                        ("LOG_LEVEL".to_string(), "info".to_string()),
                    ],
                    include_database: true,
                    database_type: Some("postgresql".to_string()),
                };

                Ok(vec![DeploymentManifest {
                    filename: "docker-compose.yml".to_string(),
                    content: DockerComposeGenerator::generate(&dc_config)?,
                    manifest_type: "DockerCompose".to_string(),
                }])
            }
            DeploymentTarget::Terraform => {
                Ok(vec![DeploymentManifest {
                    filename: "terraform/main.tf".to_string(),
                    content: Self::generate_terraform_config(&config)?,
                    manifest_type: "Terraform".to_string(),
                }])
            }
            DeploymentTarget::Serverless => {
                Ok(vec![DeploymentManifest {
                    filename: "serverless.yml".to_string(),
                    content: Self::generate_serverless_config(&config)?,
                    manifest_type: "Serverless".to_string(),
                }])
            }
        }
    }

    fn generate_observability(config: &CicdConfig) -> GenerationResult<ObservabilityConfig> {
        let obs_config = ObservabilityGeneratorConfig {
            project_name: config.project_name.clone(),
            include_prometheus: true,
            include_grafana: true,
            include_logging: true,
            include_tracing: true,
        };

        let prometheus_config = ObservabilityGenerator::generate_prometheus(&obs_config)?;
        let alert_rules = vec![ObservabilityGenerator::generate_alert_rules(&obs_config)?];
        let grafana_dashboards = vec![ObservabilityGenerator::generate_grafana_dashboard(&obs_config)?];

        Ok(ObservabilityConfig {
            metrics_enabled: true,
            logging_enabled: true,
            tracing_enabled: true,
            prometheus_config: Some(prometheus_config),
            grafana_dashboards,
            alert_rules,
        })
    }

    fn generate_gitlab_ci(config: &CicdConfig) -> GenerationResult<String> {
        Ok(format!(
            r#"stages:
  - build
  - test
  - deploy

build:
  stage: build
  image: {}:latest
  script:
    - echo "Building {}"
  artifacts:
    paths:
      - dist/

test:
  stage: test
  image: {}:latest
  script:
    - echo "Running tests for {}"
  coverage: '/Coverage: \d+\.\d+%/'

deploy:
  stage: deploy
  image: {}:latest
  script:
    - echo "Deploying {} to production"
  only:
    - main
"#,
            config.language,
            config.project_name,
            config.language,
            config.project_name,
            config.language,
            config.project_name
        ))
    }

    fn generate_jenkinsfile(config: &CicdConfig) -> GenerationResult<String> {
        Ok(format!(
            r#"pipeline {{
    agent any
    
    stages {{
        stage('Build') {{
            steps {{
                echo 'Building {}'
            }}
        }}
        stage('Test') {{
            steps {{
                echo 'Running tests for {}'
            }}
        }}
        stage('Deploy') {{
            steps {{
                echo 'Deploying {} to production'
            }}
        }}
    }}
    
    post {{
        always {{
            echo 'Pipeline completed'
        }}
    }}
}}
"#,
            config.project_name, config.project_name, config.project_name
        ))
    }

    fn generate_azure_pipelines(config: &CicdConfig) -> GenerationResult<String> {
        Ok(format!(
            r#"trigger:
  - main
  - develop

pool:
  vmImage: 'ubuntu-latest'

stages:
  - stage: Build
    jobs:
      - job: BuildJob
        steps:
          - script: echo Building {}
            displayName: 'Build'

  - stage: Test
    jobs:
      - job: TestJob
        steps:
          - script: echo Running tests for {}
            displayName: 'Test'

  - stage: Deploy
    jobs:
      - job: DeployJob
        steps:
          - script: echo Deploying {} to production
            displayName: 'Deploy'
"#,
            config.project_name, config.project_name, config.project_name
        ))
    }

    fn generate_terraform_config(config: &CicdConfig) -> GenerationResult<String> {
        Ok(format!(
            r#"terraform {{
  required_version = ">= 1.0"
  required_providers {{
    aws = {{
      source  = "hashicorp/aws"
      version = "~> 5.0"
    }}
  }}
}}

provider "aws" {{
  region = var.aws_region
}}

resource "aws_ecs_cluster" "{}" {{
  name = "{}-cluster"
}}

resource "aws_ecs_task_definition" "{}" {{
  family                   = "{}"
  network_mode             = "awsvpc"
  requires_compatibilities = ["FARGATE"]
  cpu                      = "256"
  memory                   = "512"

  container_definitions = jsonencode([
    {{
      name      = "{}"
      image     = "{}:latest"
      essential = true
      portMappings = [
        {{
          containerPort = 8080
          hostPort      = 8080
          protocol      = "tcp"
        }}
      ]
    }}
  ])
}}
"#,
            config.project_name,
            config.project_name,
            config.project_name,
            config.project_name,
            config.project_name,
            config.project_name
        ))
    }

    fn generate_serverless_config(config: &CicdConfig) -> GenerationResult<String> {
        Ok(format!(
            r#"service: {}

frameworkVersion: '3'

provider:
  name: aws
  runtime: nodejs18.x
  region: us-east-1
  environment:
    NODE_ENV: production

functions:
  api:
    handler: src/handler.main
    events:
      - http:
          path: /
          method: ANY
      - http:
          path: /{{proxy+}}
          method: ANY

plugins:
  - serverless-plugin-tracing
  - serverless-plugin-warmup
"#,
            config.project_name
        ))
    }
}
