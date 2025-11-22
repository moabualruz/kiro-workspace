//! Enterprise feature configuration system
//!
//! Provides trait definitions and implementations for enterprise features including
//! security, compliance, monitoring, and multi-tenancy features.

use crate::infrastructure::generation::error::{GenerationError, GenerationResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Trait for enterprise feature injection and configuration
pub trait EnterpriseFeatureModule: Send + Sync {
    /// Get the feature name
    fn name(&self) -> &str;

    /// Get the feature category
    fn category(&self) -> FeatureCategory;

    /// Get feature dependencies (other feature IDs)
    fn dependencies(&self) -> Vec<String>;

    /// Inject feature into project structure
    fn inject(
        &self,
        project: &mut ProjectStructure,
        config: &FeatureConfig,
    ) -> GenerationResult<()>;

    /// Generate feature-specific configuration
    fn generate_config(&self, config: &FeatureConfig) -> GenerationResult<String>;

    /// Validate feature configuration
    fn validate_config(&self, config: &FeatureConfig) -> GenerationResult<()>;

    /// Get feature-specific parameters
    fn get_parameters(&self) -> HashMap<String, String>;
}

/// Feature category enumeration
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum FeatureCategory {
    /// Security features (authentication, authorization, encryption)
    Security,

    /// Compliance features (audit logging, data protection)
    Compliance,

    /// Monitoring features (logging, metrics, tracing)
    Monitoring,

    /// Multi-tenancy features (tenant isolation, per-tenant config)
    MultiTenancy,

    /// Governance features (standards enforcement, policy management)
    Governance,

    /// Other features
    Other,
}

impl FeatureCategory {
    /// Get category as string
    pub fn as_str(&self) -> &'static str {
        match self {
            FeatureCategory::Security => "security",
            FeatureCategory::Compliance => "compliance",
            FeatureCategory::Monitoring => "monitoring",
            FeatureCategory::MultiTenancy => "multi_tenancy",
            FeatureCategory::Governance => "governance",
            FeatureCategory::Other => "other",
        }
    }
}

impl std::fmt::Display for FeatureCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Feature configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureConfig {
    /// List of enabled features
    pub enabled_features: Vec<String>,

    /// Feature-specific parameters
    pub feature_parameters: HashMap<String, String>,

    /// Organization name
    pub organization_name: String,

    /// Compliance frameworks to enforce
    pub compliance_frameworks: Vec<String>,

    /// Additional configuration
    #[serde(default)]
    pub additional_config: HashMap<String, serde_json::Value>,
}

impl FeatureConfig {
    /// Create new feature configuration
    pub fn new(organization_name: impl Into<String>) -> Self {
        FeatureConfig {
            enabled_features: Vec::new(),
            feature_parameters: HashMap::new(),
            organization_name: organization_name.into(),
            compliance_frameworks: Vec::new(),
            additional_config: HashMap::new(),
        }
    }

    /// Enable a feature
    pub fn enable_feature(&mut self, feature_id: impl Into<String>) {
        let feature_id = feature_id.into();
        if !self.enabled_features.contains(&feature_id) {
            self.enabled_features.push(feature_id);
        }
    }

    /// Set feature parameter
    pub fn set_parameter(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.feature_parameters.insert(key.into(), value.into());
    }

    /// Get feature parameter
    pub fn get_parameter(&self, key: &str) -> Option<&String> {
        self.feature_parameters.get(key)
    }

    /// Add compliance framework
    pub fn add_compliance_framework(&mut self, framework: impl Into<String>) {
        let framework = framework.into();
        if !self.compliance_frameworks.contains(&framework) {
            self.compliance_frameworks.push(framework);
        }
    }

    /// Check if feature is enabled
    pub fn is_feature_enabled(&self, feature_id: &str) -> bool {
        self.enabled_features.contains(&feature_id.to_string())
    }
}

/// Project structure for feature injection
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectStructure {
    /// Root directory path
    pub root_path: String,

    /// Directory structure
    pub directories: Vec<DirectoryDefinition>,

    /// Files in the project
    pub files: Vec<FileDefinition>,

    /// Configuration files
    pub config_files: Vec<ConfigurationFile>,
}

impl ProjectStructure {
    /// Create new project structure
    pub fn new(root_path: impl Into<String>) -> Self {
        ProjectStructure {
            root_path: root_path.into(),
            directories: Vec::new(),
            files: Vec::new(),
            config_files: Vec::new(),
        }
    }

    /// Add directory
    pub fn add_directory(&mut self, path: impl Into<String>, description: impl Into<String>) {
        self.directories.push(DirectoryDefinition {
            path: path.into(),
            description: description.into(),
        });
    }

    /// Add file
    pub fn add_file(&mut self, path: impl Into<String>, content: impl Into<String>) {
        self.files.push(FileDefinition {
            path: path.into(),
            content: content.into(),
        });
    }

    /// Add configuration file
    pub fn add_config_file(
        &mut self,
        path: impl Into<String>,
        content: impl Into<String>,
        purpose: impl Into<String>,
    ) {
        self.config_files.push(ConfigurationFile {
            path: path.into(),
            content: content.into(),
            purpose: purpose.into(),
        });
    }
}

/// Directory definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DirectoryDefinition {
    /// Directory path
    pub path: String,

    /// Directory description
    pub description: String,
}

/// File definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileDefinition {
    /// File path
    pub path: String,

    /// File content
    pub content: String,
}

/// Configuration file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigurationFile {
    /// File path
    pub path: String,

    /// File content
    pub content: String,

    /// Purpose of the configuration file
    pub purpose: String,
}

/// Security feature module
pub struct SecurityFeatureModule;

impl EnterpriseFeatureModule for SecurityFeatureModule {
    fn name(&self) -> &str {
        "Security"
    }

    fn category(&self) -> FeatureCategory {
        FeatureCategory::Security
    }

    fn dependencies(&self) -> Vec<String> {
        Vec::new()
    }

    fn inject(
        &self,
        project: &mut ProjectStructure,
        config: &FeatureConfig,
    ) -> GenerationResult<()> {
        // Add security configuration directory
        project.add_directory("src/config/security", "Security configuration");

        // Add authentication configuration
        let auth_config = generate_authentication_config(config)?;
        project.add_config_file(
            "src/config/security/authentication.yaml",
            auth_config,
            "Authentication configuration",
        );

        // Add authorization configuration
        let authz_config = generate_authorization_config(config)?;
        project.add_config_file(
            "src/config/security/authorization.yaml",
            authz_config,
            "Authorization configuration",
        );

        // Add encryption configuration
        let encryption_config = generate_encryption_config(config)?;
        project.add_config_file(
            "src/config/security/encryption.yaml",
            encryption_config,
            "Encryption configuration",
        );

        // Add secrets management configuration
        let secrets_config = generate_secrets_config(config)?;
        project.add_config_file(
            "src/config/security/secrets.yaml",
            secrets_config,
            "Secrets management configuration",
        );

        Ok(())
    }

    fn generate_config(&self, config: &FeatureConfig) -> GenerationResult<String> {
        let mut output = String::new();
        output.push_str("# Security Feature Configuration\n");
        output.push_str(&format!("organization: {}\n", config.organization_name));
        output.push_str("\n# Authentication\n");
        output.push_str("authentication:\n");
        output.push_str("  provider: oauth2\n");
        output.push_str("  timeout: 30000\n");
        output.push_str("\n# Authorization\n");
        output.push_str("authorization:\n");
        output.push_str("  model: rbac\n");
        output.push_str("  cache_enabled: true\n");
        output.push_str("\n# Encryption\n");
        output.push_str("encryption:\n");
        output.push_str("  algorithm: AES-256\n");
        output.push_str("  key_rotation_days: 90\n");
        Ok(output)
    }

    fn validate_config(&self, config: &FeatureConfig) -> GenerationResult<()> {
        if config.organization_name.is_empty() {
            return Err(GenerationError::validation_failed(
                "Organization name is required for security features",
            ));
        }
        Ok(())
    }

    fn get_parameters(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        params.insert("provider".to_string(), "oauth2".to_string());
        params.insert("model".to_string(), "rbac".to_string());
        params.insert("algorithm".to_string(), "AES-256".to_string());
        params
    }
}

/// Compliance feature module
pub struct ComplianceFeatureModule;

impl EnterpriseFeatureModule for ComplianceFeatureModule {
    fn name(&self) -> &str {
        "Compliance"
    }

    fn category(&self) -> FeatureCategory {
        FeatureCategory::Compliance
    }

    fn dependencies(&self) -> Vec<String> {
        vec!["security".to_string()]
    }

    fn inject(
        &self,
        project: &mut ProjectStructure,
        config: &FeatureConfig,
    ) -> GenerationResult<()> {
        // Add compliance configuration directory
        project.add_directory("src/config/compliance", "Compliance configuration");

        // Add audit logging configuration
        let audit_config = generate_audit_config(config)?;
        project.add_config_file(
            "src/config/compliance/audit.yaml",
            audit_config,
            "Audit logging configuration",
        );

        // Add data protection configuration
        let data_protection_config = generate_data_protection_config(config)?;
        project.add_config_file(
            "src/config/compliance/data_protection.yaml",
            data_protection_config,
            "Data protection configuration",
        );

        // Add regulatory compliance configuration
        let regulatory_config = generate_regulatory_config(config)?;
        project.add_config_file(
            "src/config/compliance/regulatory.yaml",
            regulatory_config,
            "Regulatory compliance configuration",
        );

        Ok(())
    }

    fn generate_config(&self, config: &FeatureConfig) -> GenerationResult<String> {
        let mut output = String::new();
        output.push_str("# Compliance Feature Configuration\n");
        output.push_str(&format!("organization: {}\n", config.organization_name));
        output.push_str("\n# Audit Logging\n");
        output.push_str("audit:\n");
        output.push_str("  enabled: true\n");
        output.push_str("  retention_days: 365\n");
        output.push_str("  log_level: INFO\n");
        output.push_str("\n# Data Protection\n");
        output.push_str("data_protection:\n");
        output.push_str("  pii_detection: true\n");
        output.push_str("  encryption_at_rest: true\n");
        output.push_str("  encryption_in_transit: true\n");

        if !config.compliance_frameworks.is_empty() {
            output.push_str("\n# Compliance Frameworks\n");
            output.push_str("frameworks:\n");
            for framework in &config.compliance_frameworks {
                output.push_str(&format!("  - {}\n", framework));
            }
        }

        Ok(output)
    }

    fn validate_config(&self, config: &FeatureConfig) -> GenerationResult<()> {
        if config.organization_name.is_empty() {
            return Err(GenerationError::validation_failed(
                "Organization name is required for compliance features",
            ));
        }
        Ok(())
    }

    fn get_parameters(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        params.insert("retention_days".to_string(), "365".to_string());
        params.insert("pii_detection".to_string(), "true".to_string());
        params.insert("encryption_at_rest".to_string(), "true".to_string());
        params
    }
}

/// Monitoring feature module
pub struct MonitoringFeatureModule;

impl EnterpriseFeatureModule for MonitoringFeatureModule {
    fn name(&self) -> &str {
        "Monitoring"
    }

    fn category(&self) -> FeatureCategory {
        FeatureCategory::Monitoring
    }

    fn dependencies(&self) -> Vec<String> {
        Vec::new()
    }

    fn inject(
        &self,
        project: &mut ProjectStructure,
        config: &FeatureConfig,
    ) -> GenerationResult<()> {
        // Add monitoring configuration directory
        project.add_directory("src/config/monitoring", "Monitoring configuration");

        // Add structured logging configuration
        let logging_config = generate_logging_config(config)?;
        project.add_config_file(
            "src/config/monitoring/logging.yaml",
            logging_config,
            "Structured logging configuration",
        );

        // Add metrics collection configuration
        let metrics_config = generate_metrics_config(config)?;
        project.add_config_file(
            "src/config/monitoring/metrics.yaml",
            metrics_config,
            "Metrics collection configuration",
        );

        // Add distributed tracing configuration
        let tracing_config = generate_tracing_config(config)?;
        project.add_config_file(
            "src/config/monitoring/tracing.yaml",
            tracing_config,
            "Distributed tracing configuration",
        );

        Ok(())
    }

    fn generate_config(&self, config: &FeatureConfig) -> GenerationResult<String> {
        let mut output = String::new();
        output.push_str("# Monitoring Feature Configuration\n");
        output.push_str(&format!("organization: {}\n", config.organization_name));
        output.push_str("\n# Structured Logging\n");
        output.push_str("logging:\n");
        output.push_str("  format: json\n");
        output.push_str("  level: INFO\n");
        output.push_str("  include_correlation_id: true\n");
        output.push_str("\n# Metrics Collection\n");
        output.push_str("metrics:\n");
        output.push_str("  enabled: true\n");
        output.push_str("  interval_seconds: 60\n");
        output.push_str("  export_format: prometheus\n");
        output.push_str("\n# Distributed Tracing\n");
        output.push_str("tracing:\n");
        output.push_str("  enabled: true\n");
        output.push_str("  sample_rate: 0.1\n");
        output.push_str("  exporter: jaeger\n");
        Ok(output)
    }

    fn validate_config(&self, config: &FeatureConfig) -> GenerationResult<()> {
        if config.organization_name.is_empty() {
            return Err(GenerationError::validation_failed(
                "Organization name is required for monitoring features",
            ));
        }
        Ok(())
    }

    fn get_parameters(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        params.insert("format".to_string(), "json".to_string());
        params.insert("level".to_string(), "INFO".to_string());
        params.insert("sample_rate".to_string(), "0.1".to_string());
        params
    }
}

/// Multi-tenancy feature module
pub struct MultiTenancyFeatureModule;

impl EnterpriseFeatureModule for MultiTenancyFeatureModule {
    fn name(&self) -> &str {
        "Multi-Tenancy"
    }

    fn category(&self) -> FeatureCategory {
        FeatureCategory::MultiTenancy
    }

    fn dependencies(&self) -> Vec<String> {
        vec!["security".to_string(), "compliance".to_string()]
    }

    fn inject(
        &self,
        project: &mut ProjectStructure,
        config: &FeatureConfig,
    ) -> GenerationResult<()> {
        // Add multi-tenancy configuration directory
        project.add_directory("src/config/multi_tenancy", "Multi-tenancy configuration");

        // Add tenant isolation configuration
        let isolation_config = generate_tenant_isolation_config(config)?;
        project.add_config_file(
            "src/config/multi_tenancy/isolation.yaml",
            isolation_config,
            "Tenant isolation configuration",
        );

        // Add per-tenant configuration
        let per_tenant_config = generate_per_tenant_config(config)?;
        project.add_config_file(
            "src/config/multi_tenancy/per_tenant.yaml",
            per_tenant_config,
            "Per-tenant configuration",
        );

        Ok(())
    }

    fn generate_config(&self, config: &FeatureConfig) -> GenerationResult<String> {
        let mut output = String::new();
        output.push_str("# Multi-Tenancy Feature Configuration\n");
        output.push_str(&format!("organization: {}\n", config.organization_name));
        output.push_str("\n# Tenant Isolation\n");
        output.push_str("isolation:\n");
        output.push_str("  strategy: database\n");
        output.push_str("  enforce_row_level_security: true\n");
        output.push_str("  data_segregation: strict\n");
        output.push_str("\n# Per-Tenant Configuration\n");
        output.push_str("per_tenant:\n");
        output.push_str("  custom_domains: true\n");
        output.push_str("  custom_branding: true\n");
        output.push_str("  feature_flags: true\n");
        Ok(output)
    }

    fn validate_config(&self, config: &FeatureConfig) -> GenerationResult<()> {
        if config.organization_name.is_empty() {
            return Err(GenerationError::validation_failed(
                "Organization name is required for multi-tenancy features",
            ));
        }
        Ok(())
    }

    fn get_parameters(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        params.insert("strategy".to_string(), "database".to_string());
        params.insert("enforce_row_level_security".to_string(), "true".to_string());
        params.insert("data_segregation".to_string(), "strict".to_string());
        params
    }
}

// Helper functions for generating configuration content

fn generate_authentication_config(_config: &FeatureConfig) -> GenerationResult<String> {
    Ok(
        "# Authentication Configuration\nauthentication:\n  provider: oauth2\n  timeout: 30000\n"
            .to_string(),
    )
}

fn generate_authorization_config(_config: &FeatureConfig) -> GenerationResult<String> {
    Ok(
        "# Authorization Configuration\nauthorization:\n  model: rbac\n  cache_enabled: true\n"
            .to_string(),
    )
}

fn generate_encryption_config(_config: &FeatureConfig) -> GenerationResult<String> {
    Ok(
        "# Encryption Configuration\nencryption:\n  algorithm: AES-256\n  key_rotation_days: 90\n"
            .to_string(),
    )
}

fn generate_secrets_config(_config: &FeatureConfig) -> GenerationResult<String> {
    Ok(
        "# Secrets Management Configuration\nsecrets:\n  provider: vault\n  auto_rotation: true\n"
            .to_string(),
    )
}

fn generate_audit_config(_config: &FeatureConfig) -> GenerationResult<String> {
    Ok(
        "# Audit Logging Configuration\naudit:\n  enabled: true\n  retention_days: 365\n"
            .to_string(),
    )
}

fn generate_data_protection_config(_config: &FeatureConfig) -> GenerationResult<String> {
    Ok("# Data Protection Configuration\ndata_protection:\n  pii_detection: true\n  encryption_at_rest: true\n".to_string())
}

fn generate_regulatory_config(_config: &FeatureConfig) -> GenerationResult<String> {
    Ok("# Regulatory Compliance Configuration\nregulatory:\n  frameworks: []\n".to_string())
}

fn generate_logging_config(_config: &FeatureConfig) -> GenerationResult<String> {
    Ok("# Structured Logging Configuration\nlogging:\n  format: json\n  level: INFO\n".to_string())
}

fn generate_metrics_config(_config: &FeatureConfig) -> GenerationResult<String> {
    Ok(
        "# Metrics Collection Configuration\nmetrics:\n  enabled: true\n  interval_seconds: 60\n"
            .to_string(),
    )
}

fn generate_tracing_config(_config: &FeatureConfig) -> GenerationResult<String> {
    Ok(
        "# Distributed Tracing Configuration\ntracing:\n  enabled: true\n  sample_rate: 0.1\n"
            .to_string(),
    )
}

fn generate_tenant_isolation_config(_config: &FeatureConfig) -> GenerationResult<String> {
    Ok("# Tenant Isolation Configuration\nisolation:\n  strategy: database\n  enforce_row_level_security: true\n".to_string())
}

fn generate_per_tenant_config(_config: &FeatureConfig) -> GenerationResult<String> {
    Ok("# Per-Tenant Configuration\nper_tenant:\n  custom_domains: true\n  custom_branding: true\n".to_string())
}
