//! Observability configuration generator
//!
//! Generates Prometheus, Grafana, and logging configurations for monitoring and observability.

use crate::infrastructure::generation::GenerationResult;
use serde::{Deserialize, Serialize};

/// Observability configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObservabilityGeneratorConfig {
    pub project_name: String,
    pub include_prometheus: bool,
    pub include_grafana: bool,
    pub include_logging: bool,
    pub include_tracing: bool,
}

/// Observability generator
pub struct ObservabilityGenerator;

impl ObservabilityGenerator {
    /// Generate Prometheus configuration
    pub fn generate_prometheus(config: &ObservabilityGeneratorConfig) -> GenerationResult<String> {
        Ok(format!(
            r#"global:
  scrape_interval: 15s
  evaluation_interval: 15s

scrape_configs:
  - job_name: '{}'
    static_configs:
      - targets: ['localhost:8080']
    metrics_path: '/metrics'

  - job_name: 'kubernetes-pods'
    kubernetes_sd_configs:
      - role: pod
    relabel_configs:
      - source_labels: [__meta_kubernetes_pod_annotation_prometheus_io_scrape]
        action: keep
        regex: true

alerting:
  alertmanagers:
    - static_configs:
        - targets: ['localhost:9093']

rule_files:
  - 'alert_rules.yml'
"#,
            config.project_name
        ))
    }

    /// Generate alert rules
    pub fn generate_alert_rules(config: &ObservabilityGeneratorConfig) -> GenerationResult<String> {
        Ok(format!(
            r#"groups:
  - name: {}
    interval: 30s
    rules:
      - alert: HighErrorRate
        expr: rate(http_requests_total{{status=~"5.."}}[5m]) > 0.05
        for: 5m
        annotations:
          summary: "High error rate detected for {}"
          description: "Error rate is {{{{ $value }}}} for {}"

      - alert: HighLatency
        expr: histogram_quantile(0.95, rate(http_request_duration_seconds_bucket[5m])) > 1
        for: 5m
        annotations:
          summary: "High latency detected for {}"
          description: "P95 latency is {{{{ $value }}}}s for {}"

      - alert: PodCrashLooping
        expr: rate(kube_pod_container_status_restarts_total[15m]) > 0.1
        for: 5m
        annotations:
          summary: "Pod crash looping detected"
          description: "Pod {{{{ $labels.pod }}}} is crash looping"
"#,
            config.project_name,
            config.project_name,
            config.project_name,
            config.project_name,
            config.project_name
        ))
    }

    /// Generate Grafana dashboard JSON
    pub fn generate_grafana_dashboard(
        config: &ObservabilityGeneratorConfig,
    ) -> GenerationResult<String> {
        Ok(format!(
            r#"{{
  "dashboard": {{
    "title": "{} - Overview",
    "panels": [
      {{
        "title": "Request Rate",
        "targets": [
          {{
            "expr": "rate(http_requests_total[5m])"
          }}
        ]
      }},
      {{
        "title": "Error Rate",
        "targets": [
          {{
            "expr": "rate(http_requests_total{{status=~\"5..\"}}[5m])"
          }}
        ]
      }},
      {{
        "title": "Latency (P95)",
        "targets": [
          {{
            "expr": "histogram_quantile(0.95, rate(http_request_duration_seconds_bucket[5m]))"
          }}
        ]
      }},
      {{
        "title": "CPU Usage",
        "targets": [
          {{
            "expr": "rate(container_cpu_usage_seconds_total[5m])"
          }}
        ]
      }},
      {{
        "title": "Memory Usage",
        "targets": [
          {{
            "expr": "container_memory_usage_bytes"
          }}
        ]
      }}
    ]
  }}
}}
"#,
            config.project_name
        ))
    }

    /// Generate logging configuration
    pub fn generate_logging_config(
        config: &ObservabilityGeneratorConfig,
    ) -> GenerationResult<String> {
        Ok(format!(
            r#"# Filebeat configuration for {}
filebeat.inputs:
- type: log
  enabled: true
  paths:
    - /var/log/app/*.log
  fields:
    service: {}
    environment: production

processors:
  - add_kubernetes_metadata:
      in_cluster: true
  - add_docker_metadata: ~

output.elasticsearch:
  hosts: ["elasticsearch:9200"]
  index: "logs-{{}}-%%{{+yyyy.MM.dd}}"

logging.level: info
logging.to_files: true
logging.files:
  path: /var/log/filebeat
  name: filebeat
  keepfiles: 7
  permissions: 0644
"#,
            config.project_name, config.project_name
        ))
    }

    /// Generate tracing configuration
    pub fn generate_tracing_config(
        config: &ObservabilityGeneratorConfig,
    ) -> GenerationResult<String> {
        Ok(format!(
            r#"# Jaeger configuration for {}
receivers:
  otlp:
    protocols:
      grpc:
        endpoint: 0.0.0.0:4317
      http:
        endpoint: 0.0.0.0:4318

processors:
  batch:
    timeout: 10s
    send_batch_size: 1024
  memory_limiter:
    check_interval: 1s
    limit_mib: 512

exporters:
  jaeger:
    endpoint: jaeger:14250
    tls:
      insecure: true

service:
  pipelines:
    traces:
      receivers: [otlp]
      processors: [memory_limiter, batch]
      exporters: [jaeger]
"#,
            config.project_name
        ))
    }
}

