//! Configuration File Generator for Enterprise Boilerplates
//!
//! This module provides generators for creating configuration files for
//! security, compliance, monitoring, and multi-tenancy features.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Security configuration generator
pub struct SecurityConfigurationGenerator;

impl SecurityConfigurationGenerator {
    /// Generate security configuration for Java/Spring Boot
    pub fn generate_spring_boot_security() -> String {
        r#"# Security Configuration
# OAuth2 and JWT configuration for Spring Boot

spring:
  security:
    oauth2:
      resourceserver:
        jwt:
          issuer-uri: ${OAUTH2_ISSUER_URI:http://localhost:8080}
          jwk-set-uri: ${OAUTH2_JWK_SET_URI:http://localhost:8080/.well-known/jwks.json}
    
    # CORS configuration
    cors:
      allowed-origins: ${CORS_ALLOWED_ORIGINS:http://localhost:3000}
      allowed-methods: GET,POST,PUT,DELETE,OPTIONS
      allowed-headers: "*"
      allow-credentials: true
      max-age: 3600

# Encryption configuration
encryption:
  algorithm: AES
  key-size: 256
  mode: GCM
  key-store-path: ${KEYSTORE_PATH:/etc/secrets/keystore.jks}
  key-store-password: ${KEYSTORE_PASSWORD}

# Secrets management
secrets:
  provider: vault
  vault-addr: ${VAULT_ADDR:http://localhost:8200}
  vault-token: ${VAULT_TOKEN}
  vault-path: ${VAULT_PATH:secret/data/enterprise}

# Authentication
auth:
  jwt:
    secret: ${JWT_SECRET}
    expiration: 3600000
    refresh-expiration: 604800000
  
  # Multi-factor authentication
  mfa:
    enabled: true
    provider: totp
    issuer: Enterprise-App

# Authorization
authorization:
  rbac:
    enabled: true
    cache-ttl: 300
  
  abac:
    enabled: false
    policy-engine: rego

# Security headers
headers:
  x-frame-options: DENY
  x-content-type-options: nosniff
  x-xss-protection: "1; mode=block"
  strict-transport-security: "max-age=31536000; includeSubDomains"
  content-security-policy: "default-src 'self'"
"#.to_string()
    }

    /// Generate security configuration for TypeScript/NestJS
    pub fn generate_nestjs_security() -> String {
        r#"// Security Configuration for NestJS
// OAuth2, JWT, and encryption setup

export const securityConfig = {
  jwt: {
    secret: process.env.JWT_SECRET || 'your-secret-key',
    expiresIn: '1h',
    refreshExpiresIn: '7d',
  },

  oauth2: {
    issuerUri: process.env.OAUTH2_ISSUER_URI || 'http://localhost:8080',
    clientId: process.env.OAUTH2_CLIENT_ID,
    clientSecret: process.env.OAUTH2_CLIENT_SECRET,
    redirectUri: process.env.OAUTH2_REDIRECT_URI,
  },

  encryption: {
    algorithm: 'aes-256-gcm',
    keySize: 256,
    keyStorePath: process.env.KEYSTORE_PATH || '/etc/secrets/keystore',
  },

  cors: {
    origin: (process.env.CORS_ALLOWED_ORIGINS || 'http://localhost:3000').split(','),
    credentials: true,
    methods: ['GET', 'POST', 'PUT', 'DELETE', 'OPTIONS'],
    allowedHeaders: ['Content-Type', 'Authorization'],
    maxAge: 3600,
  },

  mfa: {
    enabled: true,
    provider: 'totp',
    issuer: 'Enterprise-App',
  },

  rbac: {
    enabled: true,
    cacheTtl: 300,
  },

  securityHeaders: {
    'X-Frame-Options': 'DENY',
    'X-Content-Type-Options': 'nosniff',
    'X-XSS-Protection': '1; mode=block',
    'Strict-Transport-Security': 'max-age=31536000; includeSubDomains',
    'Content-Security-Policy': "default-src 'self'",
  },
};
"#.to_string()
    }

    /// Generate security configuration for Python/FastAPI
    pub fn generate_fastapi_security() -> String {
        r#"# Security Configuration for FastAPI
# OAuth2, JWT, and encryption setup

import os
from datetime import timedelta

class SecurityConfig:
    """Security configuration for FastAPI application"""
    
    # JWT Configuration
    JWT_SECRET = os.getenv("JWT_SECRET", "your-secret-key")
    JWT_ALGORITHM = "HS256"
    JWT_EXPIRATION = timedelta(hours=1)
    JWT_REFRESH_EXPIRATION = timedelta(days=7)
    
    # OAuth2 Configuration
    OAUTH2_ISSUER_URI = os.getenv("OAUTH2_ISSUER_URI", "http://localhost:8080")
    OAUTH2_CLIENT_ID = os.getenv("OAUTH2_CLIENT_ID")
    OAUTH2_CLIENT_SECRET = os.getenv("OAUTH2_CLIENT_SECRET")
    OAUTH2_REDIRECT_URI = os.getenv("OAUTH2_REDIRECT_URI")
    
    # Encryption Configuration
    ENCRYPTION_ALGORITHM = "AES"
    ENCRYPTION_KEY_SIZE = 256
    ENCRYPTION_MODE = "GCM"
    KEYSTORE_PATH = os.getenv("KEYSTORE_PATH", "/etc/secrets/keystore")
    
    # CORS Configuration
    CORS_ALLOWED_ORIGINS = os.getenv("CORS_ALLOWED_ORIGINS", "http://localhost:3000").split(",")
    CORS_ALLOW_CREDENTIALS = True
    CORS_ALLOW_METHODS = ["GET", "POST", "PUT", "DELETE", "OPTIONS"]
    CORS_ALLOW_HEADERS = ["*"]
    CORS_MAX_AGE = 3600
    
    # MFA Configuration
    MFA_ENABLED = True
    MFA_PROVIDER = "totp"
    MFA_ISSUER = "Enterprise-App"
    
    # RBAC Configuration
    RBAC_ENABLED = True
    RBAC_CACHE_TTL = 300
    
    # Security Headers
    SECURITY_HEADERS = {
        "X-Frame-Options": "DENY",
        "X-Content-Type-Options": "nosniff",
        "X-XSS-Protection": "1; mode=block",
        "Strict-Transport-Security": "max-age=31536000; includeSubDomains",
        "Content-Security-Policy": "default-src 'self'",
    }
"#.to_string()
    }
}

/// Compliance configuration generator
pub struct ComplianceConfigurationGenerator;

impl ComplianceConfigurationGenerator {
    /// Generate compliance configuration
    pub fn generate_compliance_config() -> String {
        r#"# Compliance Configuration
# Audit logging, data protection, and regulatory compliance

compliance:
  # Audit Logging Configuration
  audit:
    enabled: true
    level: INFO
    retention-days: 365
    storage: database
    
    # Events to audit
    events:
      - authentication
      - authorization
      - data-access
      - data-modification
      - configuration-change
      - security-event
      - compliance-violation
    
    # Audit log fields
    fields:
      - timestamp
      - user-id
      - action
      - resource
      - result
      - ip-address
      - user-agent
      - correlation-id
  
  # Data Protection Configuration
  data-protection:
    enabled: true
    
    # PII (Personally Identifiable Information) handling
    pii:
      detection: enabled
      masking: enabled
      encryption: enabled
      retention-days: 90
    
    # PHI (Protected Health Information) handling (if applicable)
    phi:
      detection: enabled
      masking: enabled
      encryption: enabled
      retention-days: 365
    
    # Data classification
    classification:
      public: no-encryption
      internal: encryption-required
      confidential: encryption-required
      restricted: encryption-required-with-audit
  
  # Regulatory Compliance Frameworks
  frameworks:
    - GDPR
    - HIPAA
    - SOC2
    - ISO27001
    - PCI-DSS
  
  # Consent Management
  consent:
    enabled: true
    tracking: enabled
    audit: enabled
    retention-days: 365
  
  # Data Retention Policies
  retention:
    default-days: 365
    audit-logs: 2555  # 7 years
    user-data: 365
    transaction-data: 2555
  
  # Right to be Forgotten (GDPR)
  right-to-be-forgotten:
    enabled: true
    grace-period-days: 30
    audit: enabled
  
  # Data Breach Notification
  breach-notification:
    enabled: true
    notification-days: 72
    authorities: enabled
    users: enabled
"#.to_string()
    }
}

/// Monitoring configuration generator
pub struct MonitoringConfigurationGenerator;

impl MonitoringConfigurationGenerator {
    /// Generate monitoring configuration
    pub fn generate_monitoring_config() -> String {
        r#"# Monitoring Configuration
# Structured logging, metrics collection, and distributed tracing

monitoring:
  # Structured Logging Configuration
  logging:
    enabled: true
    level: INFO
    format: json
    
    # Log aggregation
    aggregation:
      enabled: true
      provider: loki
      endpoint: ${LOKI_ENDPOINT:http://localhost:3100}
    
    # Correlation ID tracking
    correlation:
      enabled: true
      header-name: X-Correlation-ID
      propagate: true
    
    # Sensitive data redaction
    redaction:
      enabled: true
      patterns:
        - password
        - token
        - secret
        - api_key
        - credit_card
        - ssn
  
  # Metrics Collection Configuration
  metrics:
    enabled: true
    provider: prometheus
    endpoint: ${PROMETHEUS_ENDPOINT:http://localhost:9090}
    
    # Metric collection intervals
    intervals:
      application: 30s
      jvm: 30s
      database: 60s
      http: 30s
    
    # Key metrics
    metrics:
      - http_requests_total
      - http_request_duration_seconds
      - http_request_size_bytes
      - http_response_size_bytes
      - database_query_duration_seconds
      - database_connections_active
      - jvm_memory_used_bytes
      - jvm_gc_duration_seconds
      - application_errors_total
  
  # Distributed Tracing Configuration
  tracing:
    enabled: true
    provider: tempo
    endpoint: ${TEMPO_ENDPOINT:http://localhost:4317}
    
    # Sampling strategy
    sampling:
      type: probabilistic
      param: 0.1  # 10% sampling
    
    # Trace propagation
    propagation:
      format: w3c
      baggage: enabled
    
    # Trace retention
    retention-days: 30
  
  # Health Checks
  health:
    enabled: true
    interval: 30s
    timeout: 5s
    
    # Health check endpoints
    checks:
      - database
      - cache
      - external-services
      - disk-space
      - memory
  
  # Alerting Configuration
  alerting:
    enabled: true
    provider: alertmanager
    endpoint: ${ALERTMANAGER_ENDPOINT:http://localhost:9093}
    
    # Alert rules
    rules:
      - high-error-rate
      - slow-response-time
      - database-connection-pool-exhausted
      - memory-usage-high
      - disk-space-low
"#.to_string()
    }
}

/// Multi-tenancy configuration generator
pub struct MultiTenancyConfigurationGenerator;

impl MultiTenancyConfigurationGenerator {
    /// Generate multi-tenancy configuration
    pub fn generate_multi_tenancy_config() -> String {
        r#"# Multi-Tenancy Configuration
# Tenant isolation, per-tenant configuration, and resource management

multi-tenancy:
  # Tenant Isolation Configuration
  isolation:
    enabled: true
    strategy: database  # database, schema, or row-level
    
    # Database isolation
    database:
      strategy: separate-database
      connection-pool-per-tenant: true
      pool-size: 10
    
    # Schema isolation
    schema:
      strategy: separate-schema
      schema-prefix: tenant_
    
    # Row-level isolation
    row-level:
      strategy: tenant-id-column
      column-name: tenant_id
  
  # Tenant Context Management
  context:
    enabled: true
    
    # Tenant identification
    identification:
      sources:
        - header: X-Tenant-ID
        - subdomain: true
        - path: true
      
      # Tenant resolution
      resolution:
        cache: enabled
        cache-ttl: 300
  
  # Per-Tenant Configuration
  configuration:
    enabled: true
    
    # Tenant-specific settings
    settings:
      - features
      - quotas
      - rate-limits
      - security-policies
      - compliance-requirements
    
    # Configuration storage
    storage:
      provider: database
      cache: enabled
      cache-ttl: 600
  
  # Resource Management
  resources:
    enabled: true
    
    # Quotas per tenant
    quotas:
      api-calls-per-day: 1000000
      storage-gb: 100
      concurrent-users: 1000
      concurrent-requests: 100
    
    # Rate limiting
    rate-limiting:
      enabled: true
      strategy: token-bucket
      requests-per-second: 100
      burst-size: 200
  
  # Tenant Isolation Verification
  verification:
    enabled: true
    
    # Isolation checks
    checks:
      - cross-tenant-data-access
      - cross-tenant-resource-access
      - tenant-context-leakage
    
    # Audit
    audit:
      enabled: true
      log-violations: true
  
  # Tenant Lifecycle Management
  lifecycle:
    enabled: true
    
    # Tenant provisioning
    provisioning:
      auto-create: true
      initialization-script: enabled
    
    # Tenant deprovisioning
    deprovisioning:
      enabled: true
      data-retention-days: 30
      audit: enabled
"#.to_string()
    }
}

/// Configuration file generator
pub struct ConfigurationFileGenerator;

impl ConfigurationFileGenerator {
    /// Generate all configuration files for a project
    pub fn generate_all_configurations(
        technology_stack: &str,
        enabled_features: &[String],
    ) -> Result<Vec<(String, String)>, String> {
        let mut configs = Vec::new();

        // Always generate compliance and monitoring configs
        configs.push((
            "config/compliance.yml".to_string(),
            ComplianceConfigurationGenerator::generate_compliance_config(),
        ));

        configs.push((
            "config/monitoring.yml".to_string(),
            MonitoringConfigurationGenerator::generate_monitoring_config(),
        ));

        // Generate security config based on technology stack
        if enabled_features.contains(&"security".to_string()) {
            let security_config = match technology_stack {
                "java" | "kotlin" => SecurityConfigurationGenerator::generate_spring_boot_security(),
                "typescript" | "javascript" => SecurityConfigurationGenerator::generate_nestjs_security(),
                "python" => SecurityConfigurationGenerator::generate_fastapi_security(),
                _ => return Err(format!("Unsupported technology stack: {}", technology_stack)),
            };

            configs.push(("config/security.yml".to_string(), security_config));
        }

        // Generate multi-tenancy config if enabled
        if enabled_features.contains(&"multi-tenancy".to_string()) {
            configs.push((
                "config/multi-tenancy.yml".to_string(),
                MultiTenancyConfigurationGenerator::generate_multi_tenancy_config(),
            ));
        }

        Ok(configs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_security_configuration_spring_boot() {
        let config = SecurityConfigurationGenerator::generate_spring_boot_security();
        assert!(!config.is_empty());
        assert!(config.contains("spring:"));
        assert!(config.contains("security:"));
        assert!(config.contains("oauth2:"));
        assert!(config.contains("encryption:"));
    }

    #[test]
    fn test_security_configuration_nestjs() {
        let config = SecurityConfigurationGenerator::generate_nestjs_security();
        assert!(!config.is_empty());
        assert!(config.contains("export const securityConfig"));
        assert!(config.contains("jwt:"));
        assert!(config.contains("oauth2:"));
        assert!(config.contains("encryption:"));
    }

    #[test]
    fn test_security_configuration_fastapi() {
        let config = SecurityConfigurationGenerator::generate_fastapi_security();
        assert!(!config.is_empty());
        assert!(config.contains("class SecurityConfig"));
        assert!(config.contains("JWT_SECRET"));
        assert!(config.contains("OAUTH2"));
        assert!(config.contains("ENCRYPTION"));
    }

    #[test]
    fn test_compliance_configuration() {
        let config = ComplianceConfigurationGenerator::generate_compliance_config();
        assert!(!config.is_empty());
        assert!(config.contains("compliance:"));
        assert!(config.contains("audit:"));
        assert!(config.contains("data-protection:"));
        assert!(config.contains("frameworks:"));
    }

    #[test]
    fn test_monitoring_configuration() {
        let config = MonitoringConfigurationGenerator::generate_monitoring_config();
        assert!(!config.is_empty());
        assert!(config.contains("monitoring:"));
        assert!(config.contains("logging:"));
        assert!(config.contains("metrics:"));
        assert!(config.contains("tracing:"));
    }

    #[test]
    fn test_multi_tenancy_configuration() {
        let config = MultiTenancyConfigurationGenerator::generate_multi_tenancy_config();
        assert!(!config.is_empty());
        assert!(config.contains("multi-tenancy:"));
        assert!(config.contains("isolation:"));
        assert!(config.contains("context:"));
        assert!(config.contains("resources:"));
    }

    #[test]
    fn test_generate_all_configurations_java() {
        let features = vec!["security".to_string(), "multi-tenancy".to_string()];
        let result = ConfigurationFileGenerator::generate_all_configurations("java", &features);

        assert!(result.is_ok());
        let configs = result.unwrap();
        assert!(configs.len() >= 4); // compliance, monitoring, security, multi-tenancy

        // Verify file paths
        let paths: Vec<String> = configs.iter().map(|(p, _)| p.clone()).collect();
        assert!(paths.contains(&"config/compliance.yml".to_string()));
        assert!(paths.contains(&"config/monitoring.yml".to_string()));
        assert!(paths.contains(&"config/security.yml".to_string()));
        assert!(paths.contains(&"config/multi-tenancy.yml".to_string()));
    }

    #[test]
    fn test_generate_all_configurations_typescript() {
        let features = vec!["security".to_string()];
        let result = ConfigurationFileGenerator::generate_all_configurations("typescript", &features);

        assert!(result.is_ok());
        let configs = result.unwrap();
        assert!(configs.len() >= 3); // compliance, monitoring, security

        // Verify security config is TypeScript format
        let security_config = configs
            .iter()
            .find(|(p, _)| p == "config/security.yml")
            .map(|(_, c)| c);
        assert!(security_config.is_some());
        assert!(security_config.unwrap().contains("export const securityConfig"));
    }

    #[test]
    fn test_generate_all_configurations_python() {
        let features = vec!["security".to_string()];
        let result = ConfigurationFileGenerator::generate_all_configurations("python", &features);

        assert!(result.is_ok());
        let configs = result.unwrap();
        assert!(configs.len() >= 3); // compliance, monitoring, security

        // Verify security config is Python format
        let security_config = configs
            .iter()
            .find(|(p, _)| p == "config/security.yml")
            .map(|(_, c)| c);
        assert!(security_config.is_some());
        assert!(security_config.unwrap().contains("class SecurityConfig"));
    }

    #[test]
    fn test_generate_all_configurations_unsupported_stack() {
        let features = vec!["security".to_string()];
        let result = ConfigurationFileGenerator::generate_all_configurations("rust", &features);

        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Unsupported technology stack"));
    }

    #[test]
    fn test_configuration_content_not_empty() {
        let features = vec!["security".to_string(), "multi-tenancy".to_string()];
        let result = ConfigurationFileGenerator::generate_all_configurations("java", &features);

        assert!(result.is_ok());
        let configs = result.unwrap();

        // Verify all configurations have content
        for (path, content) in configs {
            assert!(!content.is_empty(), "Configuration {} should have content", path);
            assert!(content.len() > 100, "Configuration {} should have substantial content", path);
        }
    }
}
