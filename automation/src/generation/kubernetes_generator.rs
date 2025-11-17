//! Kubernetes manifest generator
//!
//! Generates Kubernetes deployment manifests including Deployment, Service, ConfigMap,
//! and Ingress resources.

use crate::generation::{GenerationError, GenerationResult};
use serde::{Deserialize, Serialize};

/// Kubernetes manifest configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KubernetesConfig {
    pub project_name: String,
    pub namespace: String,
    pub image: String,
    pub replicas: u32,
    pub port: u16,
    pub cpu_request: String,
    pub memory_request: String,
    pub cpu_limit: String,
    pub memory_limit: String,
}

/// Kubernetes manifest generator
pub struct KubernetesGenerator;

impl KubernetesGenerator {
    /// Generate Deployment manifest
    pub fn generate_deployment(config: &KubernetesConfig) -> GenerationResult<String> {
        Ok(format!(
            r#"apiVersion: apps/v1
kind: Deployment
metadata:
  name: {}
  namespace: {}
  labels:
    app: {}
spec:
  replicas: {}
  selector:
    matchLabels:
      app: {}
  template:
    metadata:
      labels:
        app: {}
    spec:
      containers:
      - name: {}
        image: {}
        ports:
        - containerPort: {}
        resources:
          requests:
            cpu: {}
            memory: {}
          limits:
            cpu: {}
            memory: {}
        livenessProbe:
          httpGet:
            path: /health
            port: {}
          initialDelaySeconds: 30
          periodSeconds: 10
        readinessProbe:
          httpGet:
            path: /ready
            port: {}
          initialDelaySeconds: 5
          periodSeconds: 5
"#,
            config.project_name,
            config.namespace,
            config.project_name,
            config.replicas,
            config.project_name,
            config.project_name,
            config.project_name,
            config.image,
            config.port,
            config.cpu_request,
            config.memory_request,
            config.cpu_limit,
            config.memory_limit,
            config.port,
            config.port,
        ))
    }

    /// Generate Service manifest
    pub fn generate_service(config: &KubernetesConfig) -> GenerationResult<String> {
        Ok(format!(
            r#"apiVersion: v1
kind: Service
metadata:
  name: {}-service
  namespace: {}
  labels:
    app: {}
spec:
  type: ClusterIP
  ports:
  - port: 80
    targetPort: {}
    protocol: TCP
  selector:
    app: {}
"#,
            config.project_name,
            config.namespace,
            config.project_name,
            config.port,
            config.project_name,
        ))
    }

    /// Generate ConfigMap manifest
    pub fn generate_configmap(config: &KubernetesConfig) -> GenerationResult<String> {
        Ok(format!(
            r#"apiVersion: v1
kind: ConfigMap
metadata:
  name: {}-config
  namespace: {}
data:
  APP_NAME: {}
  APP_PORT: "{}"
  LOG_LEVEL: "info"
"#,
            config.project_name, config.namespace, config.project_name, config.port,
        ))
    }

    /// Generate Ingress manifest
    pub fn generate_ingress(config: &KubernetesConfig) -> GenerationResult<String> {
        Ok(format!(
            r#"apiVersion: networking.k8s.io/v1
kind: Ingress
metadata:
  name: {}-ingress
  namespace: {}
  annotations:
    kubernetes.io/ingress.class: nginx
spec:
  rules:
  - host: {}.example.com
    http:
      paths:
      - path: /
        pathType: Prefix
        backend:
          service:
            name: {}-service
            port:
              number: 80
"#,
            config.project_name, config.namespace, config.project_name, config.project_name,
        ))
    }

    /// Generate HorizontalPodAutoscaler manifest
    pub fn generate_hpa(config: &KubernetesConfig) -> GenerationResult<String> {
        Ok(format!(
            r#"apiVersion: autoscaling/v2
kind: HorizontalPodAutoscaler
metadata:
  name: {}-hpa
  namespace: {}
spec:
  scaleTargetRef:
    apiVersion: apps/v1
    kind: Deployment
    name: {}
  minReplicas: 2
  maxReplicas: 10
  metrics:
  - type: Resource
    resource:
      name: cpu
      target:
        type: Utilization
        averageUtilization: 70
  - type: Resource
    resource:
      name: memory
      target:
        type: Utilization
        averageUtilization: 80
"#,
            config.project_name, config.namespace, config.project_name,
        ))
    }
}
