//! CI/CD generator tests

#[cfg(test)]
mod tests {
    use workspace_tools::generation::{
        CicdConfig, CicdPlatform, DeploymentTarget, CicdOrchestrator,
        GitHubActionsConfig, GitHubActionsGenerator,
        KubernetesConfig, KubernetesGenerator,
        DockerComposeConfig, DockerComposeGenerator,
        ObservabilityGeneratorConfig, ObservabilityGenerator,
    };

    #[test]
    fn test_github_actions_build_workflow_generation() {
        let config = GitHubActionsConfig {
            project_name: "test-app".to_string(),
            language: "typescript".to_string(),
            framework: "nestjs".to_string(),
            include_security_scan: true,
            include_coverage: true,
            deployment_enabled: true,
        };

        let result = GitHubActionsGenerator::generate_build_workflow(&config);
        assert!(result.is_ok());

        let workflow = result.unwrap();
        assert_eq!(workflow.filename, ".github/workflows/build.yml");
        assert!(workflow.content.contains("name: Build"));
        assert!(workflow.content.contains("npm run build"));
    }

    #[test]
    fn test_github_actions_test_workflow_generation() {
        let config = GitHubActionsConfig {
            project_name: "test-app".to_string(),
            language: "rust".to_string(),
            framework: "axum".to_string(),
            include_security_scan: true,
            include_coverage: true,
            deployment_enabled: true,
        };

        let result = GitHubActionsGenerator::generate_test_workflow(&config);
        assert!(result.is_ok());

        let workflow = result.unwrap();
        assert_eq!(workflow.filename, ".github/workflows/test.yml");
        assert!(workflow.content.contains("name: Test"));
        assert!(workflow.content.contains("cargo test"));
    }

    #[test]
    fn test_github_actions_deploy_workflow_generation() {
        let config = GitHubActionsConfig {
            project_name: "test-app".to_string(),
            language: "python".to_string(),
            framework: "fastapi".to_string(),
            include_security_scan: true,
            include_coverage: true,
            deployment_enabled: true,
        };

        let result = GitHubActionsGenerator::generate_deploy_workflow(&config);
        assert!(result.is_ok());

        let workflow = result.unwrap();
        assert_eq!(workflow.filename, ".github/workflows/deploy.yml");
        assert!(workflow.content.contains("name: Deploy"));
    }

    #[test]
    fn test_kubernetes_deployment_generation() {
        let config = KubernetesConfig {
            project_name: "test-app".to_string(),
            namespace: "default".to_string(),
            image: "test-app:latest".to_string(),
            replicas: 3,
            port: 8080,
            cpu_request: "100m".to_string(),
            memory_request: "128Mi".to_string(),
            cpu_limit: "500m".to_string(),
            memory_limit: "512Mi".to_string(),
        };

        let result = KubernetesGenerator::generate_deployment(&config);
        assert!(result.is_ok());

        let manifest = result.unwrap();
        assert!(manifest.contains("kind: Deployment"));
        assert!(manifest.contains("test-app"));
        assert!(manifest.contains("replicas: 3"));
        assert!(manifest.contains("livenessProbe"));
        assert!(manifest.contains("readinessProbe"));
    }

    #[test]
    fn test_kubernetes_service_generation() {
        let config = KubernetesConfig {
            project_name: "test-app".to_string(),
            namespace: "default".to_string(),
            image: "test-app:latest".to_string(),
            replicas: 3,
            port: 8080,
            cpu_request: "100m".to_string(),
            memory_request: "128Mi".to_string(),
            cpu_limit: "500m".to_string(),
            memory_limit: "512Mi".to_string(),
        };

        let result = KubernetesGenerator::generate_service(&config);
        assert!(result.is_ok());

        let manifest = result.unwrap();
        assert!(manifest.contains("kind: Service"));
        assert!(manifest.contains("test-app-service"));
        assert!(manifest.contains("type: ClusterIP"));
    }

    #[test]
    fn test_kubernetes_configmap_generation() {
        let config = KubernetesConfig {
            project_name: "test-app".to_string(),
            namespace: "default".to_string(),
            image: "test-app:latest".to_string(),
            replicas: 3,
            port: 8080,
            cpu_request: "100m".to_string(),
            memory_request: "128Mi".to_string(),
            cpu_limit: "500m".to_string(),
            memory_limit: "512Mi".to_string(),
        };

        let result = KubernetesGenerator::generate_configmap(&config);
        assert!(result.is_ok());

        let manifest = result.unwrap();
        assert!(manifest.contains("kind: ConfigMap"));
        assert!(manifest.contains("test-app-config"));
    }

    #[test]
    fn test_kubernetes_ingress_generation() {
        let config = KubernetesConfig {
            project_name: "test-app".to_string(),
            namespace: "default".to_string(),
            image: "test-app:latest".to_string(),
            replicas: 3,
            port: 8080,
            cpu_request: "100m".to_string(),
            memory_request: "128Mi".to_string(),
            cpu_limit: "500m".to_string(),
            memory_limit: "512Mi".to_string(),
        };

        let result = KubernetesGenerator::generate_ingress(&config);
        assert!(result.is_ok());

        let manifest = result.unwrap();
        assert!(manifest.contains("kind: Ingress"));
        assert!(manifest.contains("test-app-ingress"));
    }

    #[test]
    fn test_kubernetes_hpa_generation() {
        let config = KubernetesConfig {
            project_name: "test-app".to_string(),
            namespace: "default".to_string(),
            image: "test-app:latest".to_string(),
            replicas: 3,
            port: 8080,
            cpu_request: "100m".to_string(),
            memory_request: "128Mi".to_string(),
            cpu_limit: "500m".to_string(),
            memory_limit: "512Mi".to_string(),
        };

        let result = KubernetesGenerator::generate_hpa(&config);
        assert!(result.is_ok());

        let manifest = result.unwrap();
        assert!(manifest.contains("kind: HorizontalPodAutoscaler"));
        assert!(manifest.contains("test-app-hpa"));
    }

    #[test]
    fn test_docker_compose_generation() {
        let config = DockerComposeConfig {
            project_name: "test-app".to_string(),
            image: "test-app:latest".to_string(),
            port: 8080,
            environment_vars: vec![
                ("NODE_ENV".to_string(), "production".to_string()),
            ],
            include_database: true,
            database_type: Some("postgresql".to_string()),
        };

        let result = DockerComposeGenerator::generate(&config);
        assert!(result.is_ok());

        let compose = result.unwrap();
        assert!(compose.contains("version: '3.8'"));
        assert!(compose.contains("test-app"));
        assert!(compose.contains("postgres"));
    }

    #[test]
    fn test_prometheus_configuration_generation() {
        let config = ObservabilityGeneratorConfig {
            project_name: "test-app".to_string(),
            include_prometheus: true,
            include_grafana: true,
            include_logging: true,
            include_tracing: true,
        };

        let result = ObservabilityGenerator::generate_prometheus(&config);
        assert!(result.is_ok());

        let prometheus_config = result.unwrap();
        assert!(prometheus_config.contains("global:"));
        assert!(prometheus_config.contains("scrape_configs:"));
        assert!(prometheus_config.contains("test-app"));
    }

    #[test]
    fn test_alert_rules_generation() {
        let config = ObservabilityGeneratorConfig {
            project_name: "test-app".to_string(),
            include_prometheus: true,
            include_grafana: true,
            include_logging: true,
            include_tracing: true,
        };

        let result = ObservabilityGenerator::generate_alert_rules(&config);
        assert!(result.is_ok());

        let alert_rules = result.unwrap();
        assert!(alert_rules.contains("groups:"));
        assert!(alert_rules.contains("HighErrorRate"));
        assert!(alert_rules.contains("HighLatency"));
    }

    #[test]
    fn test_grafana_dashboard_generation() {
        let config = ObservabilityGeneratorConfig {
            project_name: "test-app".to_string(),
            include_prometheus: true,
            include_grafana: true,
            include_logging: true,
            include_tracing: true,
        };

        let result = ObservabilityGenerator::generate_grafana_dashboard(&config);
        assert!(result.is_ok());

        let dashboard = result.unwrap();
        assert!(dashboard.contains("dashboard"));
        assert!(dashboard.contains("test-app"));
        assert!(dashboard.contains("Request Rate"));
    }

    #[test]
    fn test_cicd_orchestrator_github_actions_kubernetes() {
        let config = CicdConfig {
            platform: CicdPlatform::GitHubActions,
            deployment_target: DeploymentTarget::Kubernetes,
            project_name: "test-app".to_string(),
            language: "typescript".to_string(),
            framework: "nestjs".to_string(),
        };

        let result = CicdOrchestrator::generate(&config);
        assert!(result.is_ok());

        let generated = result.unwrap();
        assert_eq!(generated.platform, CicdPlatform::GitHubActions);
        assert_eq!(generated.deployment_target, DeploymentTarget::Kubernetes);
        assert!(!generated.pipeline_config.is_empty());
        assert!(!generated.deployment_manifests.is_empty());
        assert!(generated.observability_config.metrics_enabled);
    }

    #[test]
    fn test_cicd_orchestrator_gitlab_docker_compose() {
        let config = CicdConfig {
            platform: CicdPlatform::GitLabCi,
            deployment_target: DeploymentTarget::DockerCompose,
            project_name: "test-app".to_string(),
            language: "python".to_string(),
            framework: "fastapi".to_string(),
        };

        let result = CicdOrchestrator::generate(&config);
        assert!(result.is_ok());

        let generated = result.unwrap();
        assert_eq!(generated.platform, CicdPlatform::GitLabCi);
        assert_eq!(generated.deployment_target, DeploymentTarget::DockerCompose);
        assert!(generated.pipeline_config.contains("stages:"));
    }

    #[test]
    fn test_cicd_orchestrator_jenkins_terraform() {
        let config = CicdConfig {
            platform: CicdPlatform::Jenkins,
            deployment_target: DeploymentTarget::Terraform,
            project_name: "test-app".to_string(),
            language: "go".to_string(),
            framework: "gin".to_string(),
        };

        let result = CicdOrchestrator::generate(&config);
        assert!(result.is_ok());

        let generated = result.unwrap();
        assert_eq!(generated.platform, CicdPlatform::Jenkins);
        assert_eq!(generated.deployment_target, DeploymentTarget::Terraform);
        assert!(generated.pipeline_config.contains("pipeline"));
    }

    #[test]
    fn test_cicd_orchestrator_azure_serverless() {
        let config = CicdConfig {
            platform: CicdPlatform::AzurePipelines,
            deployment_target: DeploymentTarget::Serverless,
            project_name: "test-app".to_string(),
            language: "javascript".to_string(),
            framework: "express".to_string(),
        };

        let result = CicdOrchestrator::generate(&config);
        assert!(result.is_ok());

        let generated = result.unwrap();
        assert_eq!(generated.platform, CicdPlatform::AzurePipelines);
        assert_eq!(generated.deployment_target, DeploymentTarget::Serverless);
        assert!(generated.pipeline_config.contains("stages:"));
    }
}
