//! Enterprise feature configuration system
//!
//! Provides trait definitions and implementations for enterprise features including
//! security, compliance, monitoring, and multi-tenancy features.

use crate::generation::error::{GenerationError, GenerationResult};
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
    fn inject(&self, project: &mut ProjectStructure, config: &FeatureConfig) -> GenerationResult<()>;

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

    fn inject(&self, project: &mut ProjectStructure, config: &FeatureConfig) -> GenerationResult<()> {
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

    fn inject(&self, project: &mut ProjectStructure, config: &FeatureConfig) -> GenerationResult<()> {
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

    fn inject(&self, project: &mut ProjectStructure, config: &FeatureConfig) -> GenerationResult<()> {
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

    fn inject(&self, project: &mut ProjectStructure, config: &FeatureConfig) -> GenerationResult<()> {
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
    Ok("# Authentication Configuration\nauthentication:\n  provider: oauth2\n  timeout: 30000\n".to_string())
}

fn generate_authorization_config(_config: &FeatureConfig) -> GenerationResult<String> {
    Ok("# Authorization Configuration\nauthorization:\n  model: rbac\n  cache_enabled: true\n".to_string())
}

fn generate_encryption_config(_config: &FeatureConfig) -> GenerationResult<String> {
    Ok("# Encryption Configuration\nencryption:\n  algorithm: AES-256\n  key_rotation_days: 90\n".to_string())
}

fn generate_secrets_config(_config: &FeatureConfig) -> GenerationResult<String> {
    Ok("# Secrets Management Configuration\nsecrets:\n  provider: vault\n  auto_rotation: true\n".to_string())
}

fn generate_audit_config(_config: &FeatureConfig) -> GenerationResult<String> {
    Ok("# Audit Logging Configuration\naudit:\n  enabled: true\n  retention_days: 365\n".to_string())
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
    Ok("# Metrics Collection Configuration\nmetrics:\n  enabled: true\n  interval_seconds: 60\n".to_string())
}

fn generate_tracing_config(_config: &FeatureConfig) -> GenerationResult<String> {
    Ok("# Distributed Tracing Configuration\ntracing:\n  enabled: true\n  sample_rate: 0.1\n".to_string())
}

fn generate_tenant_isolation_config(_config: &FeatureConfig) -> GenerationResult<String> {
    Ok("# Tenant Isolation Configuration\nisolation:\n  strategy: database\n  enforce_row_level_security: true\n".to_string())
}

fn generate_per_tenant_config(_config: &FeatureConfig) -> GenerationResult<String> {
    Ok("# Per-Tenant Configuration\nper_tenant:\n  custom_domains: true\n  custom_branding: true\n".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_feature_config_creation() {
        let config = FeatureConfig::new("TestOrg");
        assert_eq!(config.organization_name, "TestOrg");
        assert!(config.enabled_features.is_empty());
    }

    #[test]
    fn test_feature_config_enable_feature() {
        let mut config = FeatureConfig::new("TestOrg");
        config.enable_feature("security");
        assert!(config.is_feature_enabled("security"));
    }

    #[test]
    fn test_feature_config_set_parameter() {
        let mut config = FeatureConfig::new("TestOrg");
        config.set_parameter("key", "value");
        assert_eq!(config.get_parameter("key"), Some(&"value".to_string()));
    }

    #[test]
    fn test_security_feature_module() {
        let module = SecurityFeatureModule;
        assert_eq!(module.name(), "Security");
        assert_eq!(module.category(), FeatureCategory::Security);
        assert!(module.dependencies().is_empty());
    }

    #[test]
    fn test_security_feature_module_validate_config() {
        let module = SecurityFeatureModule;
        let config = FeatureConfig::new("TestOrg");
        assert!(module.validate_config(&config).is_ok());
    }

    #[test]
    fn test_security_feature_module_validate_config_empty_org() {
        let module = SecurityFeatureModule;
        let config = FeatureConfig::new("");
        assert!(module.validate_config(&config).is_err());
    }

    #[test]
    fn test_compliance_feature_module() {
        let module = ComplianceFeatureModule;
        assert_eq!(module.name(), "Compliance");
        assert_eq!(module.category(), FeatureCategory::Compliance);
        assert_eq!(module.dependencies(), vec!["security".to_string()]);
    }

    #[test]
    fn test_monitoring_feature_module() {
        let module = MonitoringFeatureModule;
        assert_eq!(module.name(), "Monitoring");
        assert_eq!(module.category(), FeatureCategory::Monitoring);
        assert!(module.dependencies().is_empty());
    }

    #[test]
    fn test_multi_tenancy_feature_module() {
        let module = MultiTenancyFeatureModule;
        assert_eq!(module.name(), "Multi-Tenancy");
        assert_eq!(module.category(), FeatureCategory::MultiTenancy);
        assert_eq!(
            module.dependencies(),
            vec!["security".to_string(), "compliance".to_string()]
        );
    }

    #[test]
    fn test_project_structure_creation() {
        let project = ProjectStructure::new("/path/to/project");
        assert_eq!(project.root_path, "/path/to/project");
        assert!(project.directories.is_empty());
        assert!(project.files.is_empty());
    }

    #[test]
    fn test_project_structure_add_directory() {
        let mut project = ProjectStructure::new("/path/to/project");
        project.add_directory("src", "Source code");
        assert_eq!(project.directories.len(), 1);
        assert_eq!(project.directories[0].path, "src");
    }

    #[test]
    fn test_project_structure_add_file() {
        let mut project = ProjectStructure::new("/path/to/project");
        project.add_file("README.md", "# Project");
        assert_eq!(project.files.len(), 1);
        assert_eq!(project.files[0].path, "README.md");
    }

    #[test]
    fn test_project_structure_add_config_file() {
        let mut project = ProjectStructure::new("/path/to/project");
        project.add_config_file("config.yaml", "key: value", "Configuration");
        assert_eq!(project.config_files.len(), 1);
        assert_eq!(project.config_files[0].path, "config.yaml");
    }

    #[test]
    fn test_security_feature_inject() {
        let module = SecurityFeatureModule;
        let mut project = ProjectStructure::new("/path/to/project");
        let config = FeatureConfig::new("TestOrg");
        
        assert!(module.inject(&mut project, &config).is_ok());
        assert!(!project.directories.is_empty());
        assert!(!project.config_files.is_empty());
    }

    #[test]
    fn test_compliance_feature_inject() {
        let module = ComplianceFeatureModule;
        let mut project = ProjectStructure::new("/path/to/project");
        let config = FeatureConfig::new("TestOrg");
        
        assert!(module.inject(&mut project, &config).is_ok());
        assert!(!project.directories.is_empty());
        assert!(!project.config_files.is_empty());
    }

    #[test]
    fn test_monitoring_feature_inject() {
        let module = MonitoringFeatureModule;
        let mut project = ProjectStructure::new("/path/to/project");
        let config = FeatureConfig::new("TestOrg");
        
        assert!(module.inject(&mut project, &config).is_ok());
        assert!(!project.directories.is_empty());
        assert!(!project.config_files.is_empty());
    }

    #[test]
    fn test_multi_tenancy_feature_inject() {
        let module = MultiTenancyFeatureModule;
        let mut project = ProjectStructure::new("/path/to/project");
        let config = FeatureConfig::new("TestOrg");
        
        assert!(module.inject(&mut project, &config).is_ok());
        assert!(!project.directories.is_empty());
        assert!(!project.config_files.is_empty());
    }
}

#[cfg(test)]
mod property_tests {
    use super::*;

    /// Property 2: Feature Consistency
    /// *For any* enterprise feature module, the same features SHALL be injected
    /// consistently across all generated projects using that module, regardless
    /// of generation order or timing.
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_feature_consistency_security_module_idempotent() {
        let module = SecurityFeatureModule;
        let config = FeatureConfig::new("TestOrg");

        // First injection
        let mut project1 = ProjectStructure::new("/path/to/project1");
        assert!(module.inject(&mut project1, &config).is_ok());
        let config_count_1 = project1.config_files.len();
        let dir_count_1 = project1.directories.len();

        // Second injection (should be identical)
        let mut project2 = ProjectStructure::new("/path/to/project2");
        assert!(module.inject(&mut project2, &config).is_ok());
        let config_count_2 = project2.config_files.len();
        let dir_count_2 = project2.directories.len();

        // Verify consistency
        assert_eq!(config_count_1, config_count_2);
        assert_eq!(dir_count_1, dir_count_2);
    }

    /// Property 2: Feature Consistency - Compliance module
    /// *For any* compliance feature module, the same features SHALL be injected
    /// consistently across all generated projects.
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_feature_consistency_compliance_module_idempotent() {
        let module = ComplianceFeatureModule;
        let config = FeatureConfig::new("TestOrg");

        // First injection
        let mut project1 = ProjectStructure::new("/path/to/project1");
        assert!(module.inject(&mut project1, &config).is_ok());
        let config_count_1 = project1.config_files.len();

        // Second injection (should be identical)
        let mut project2 = ProjectStructure::new("/path/to/project2");
        assert!(module.inject(&mut project2, &config).is_ok());
        let config_count_2 = project2.config_files.len();

        // Verify consistency
        assert_eq!(config_count_1, config_count_2);
    }

    /// Property 2: Feature Consistency - Monitoring module
    /// *For any* monitoring feature module, the same features SHALL be injected
    /// consistently across all generated projects.
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_feature_consistency_monitoring_module_idempotent() {
        let module = MonitoringFeatureModule;
        let config = FeatureConfig::new("TestOrg");

        // First injection
        let mut project1 = ProjectStructure::new("/path/to/project1");
        assert!(module.inject(&mut project1, &config).is_ok());
        let config_count_1 = project1.config_files.len();

        // Second injection (should be identical)
        let mut project2 = ProjectStructure::new("/path/to/project2");
        assert!(module.inject(&mut project2, &config).is_ok());
        let config_count_2 = project2.config_files.len();

        // Verify consistency
        assert_eq!(config_count_1, config_count_2);
    }

    /// Property 2: Feature Consistency - Multi-tenancy module
    /// *For any* multi-tenancy feature module, the same features SHALL be injected
    /// consistently across all generated projects.
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_feature_consistency_multi_tenancy_module_idempotent() {
        let module = MultiTenancyFeatureModule;
        let config = FeatureConfig::new("TestOrg");

        // First injection
        let mut project1 = ProjectStructure::new("/path/to/project1");
        assert!(module.inject(&mut project1, &config).is_ok());
        let config_count_1 = project1.config_files.len();

        // Second injection (should be identical)
        let mut project2 = ProjectStructure::new("/path/to/project2");
        assert!(module.inject(&mut project2, &config).is_ok());
        let config_count_2 = project2.config_files.len();

        // Verify consistency
        assert_eq!(config_count_1, config_count_2);
    }

    /// Property 2: Feature Consistency - Feature names are consistent
    /// *For any* enterprise feature module, the name SHALL remain consistent
    /// across all invocations.
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_feature_consistency_names_constant() {
        let modules: Vec<Box<dyn EnterpriseFeatureModule>> = vec![
            Box::new(SecurityFeatureModule),
            Box::new(ComplianceFeatureModule),
            Box::new(MonitoringFeatureModule),
            Box::new(MultiTenancyFeatureModule),
        ];

        for module in modules {
            let name1 = module.name();
            let name2 = module.name();
            let name3 = module.name();

            // Verify name is consistent across multiple calls
            assert_eq!(name1, name2);
            assert_eq!(name2, name3);
        }
    }

    /// Property 2: Feature Consistency - Feature categories are consistent
    /// *For any* enterprise feature module, the category SHALL remain consistent
    /// across all invocations.
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_feature_consistency_categories_constant() {
        let security_module = SecurityFeatureModule;
        let compliance_module = ComplianceFeatureModule;
        let monitoring_module = MonitoringFeatureModule;
        let multi_tenancy_module = MultiTenancyFeatureModule;

        // Verify categories are consistent
        assert_eq!(security_module.category(), FeatureCategory::Security);
        assert_eq!(security_module.category(), FeatureCategory::Security);

        assert_eq!(compliance_module.category(), FeatureCategory::Compliance);
        assert_eq!(compliance_module.category(), FeatureCategory::Compliance);

        assert_eq!(monitoring_module.category(), FeatureCategory::Monitoring);
        assert_eq!(monitoring_module.category(), FeatureCategory::Monitoring);

        assert_eq!(multi_tenancy_module.category(), FeatureCategory::MultiTenancy);
        assert_eq!(multi_tenancy_module.category(), FeatureCategory::MultiTenancy);
    }

    /// Property 2: Feature Consistency - Dependencies are consistent
    /// *For any* enterprise feature module, the dependencies SHALL remain consistent
    /// across all invocations.
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_feature_consistency_dependencies_constant() {
        let security_module = SecurityFeatureModule;
        let compliance_module = ComplianceFeatureModule;
        let monitoring_module = MonitoringFeatureModule;
        let multi_tenancy_module = MultiTenancyFeatureModule;

        // Verify dependencies are consistent
        let security_deps_1 = security_module.dependencies();
        let security_deps_2 = security_module.dependencies();
        assert_eq!(security_deps_1, security_deps_2);

        let compliance_deps_1 = compliance_module.dependencies();
        let compliance_deps_2 = compliance_module.dependencies();
        assert_eq!(compliance_deps_1, compliance_deps_2);
        assert_eq!(compliance_deps_1, vec!["security".to_string()]);

        let monitoring_deps_1 = monitoring_module.dependencies();
        let monitoring_deps_2 = monitoring_module.dependencies();
        assert_eq!(monitoring_deps_1, monitoring_deps_2);

        let multi_tenancy_deps_1 = multi_tenancy_module.dependencies();
        let multi_tenancy_deps_2 = multi_tenancy_module.dependencies();
        assert_eq!(multi_tenancy_deps_1, multi_tenancy_deps_2);
        assert_eq!(
            multi_tenancy_deps_1,
            vec!["security".to_string(), "compliance".to_string()]
        );
    }

    /// Property 2: Feature Consistency - Configuration generation is deterministic
    /// *For any* enterprise feature module and configuration, the generated
    /// configuration SHALL be identical across multiple invocations.
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_feature_consistency_config_generation_deterministic() {
        let module = SecurityFeatureModule;
        let config = FeatureConfig::new("TestOrg");

        // Generate configuration multiple times
        let config1 = module.generate_config(&config).unwrap();
        let config2 = module.generate_config(&config).unwrap();
        let config3 = module.generate_config(&config).unwrap();

        // Verify all configurations are identical
        assert_eq!(config1, config2);
        assert_eq!(config2, config3);
    }

    /// Property 2: Feature Consistency - Feature parameters are consistent
    /// *For any* enterprise feature module, the parameters SHALL remain consistent
    /// across all invocations.
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_feature_consistency_parameters_constant() {
        let security_module = SecurityFeatureModule;
        let compliance_module = ComplianceFeatureModule;
        let monitoring_module = MonitoringFeatureModule;
        let multi_tenancy_module = MultiTenancyFeatureModule;

        // Verify parameters are consistent
        let security_params_1 = security_module.get_parameters();
        let security_params_2 = security_module.get_parameters();
        assert_eq!(security_params_1, security_params_2);

        let compliance_params_1 = compliance_module.get_parameters();
        let compliance_params_2 = compliance_module.get_parameters();
        assert_eq!(compliance_params_1, compliance_params_2);

        let monitoring_params_1 = monitoring_module.get_parameters();
        let monitoring_params_2 = monitoring_module.get_parameters();
        assert_eq!(monitoring_params_1, monitoring_params_2);

        let multi_tenancy_params_1 = multi_tenancy_module.get_parameters();
        let multi_tenancy_params_2 = multi_tenancy_module.get_parameters();
        assert_eq!(multi_tenancy_params_1, multi_tenancy_params_2);
    }

    /// Property 2: Feature Consistency - Feature config validation is consistent
    /// *For any* feature configuration, validation SHALL produce the same result
    /// across multiple invocations.
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_feature_consistency_validation_idempotent() {
        let module = SecurityFeatureModule;
        let config = FeatureConfig::new("TestOrg");

        // Validate multiple times
        let result1 = module.validate_config(&config);
        let result2 = module.validate_config(&config);
        let result3 = module.validate_config(&config);

        // All results should be the same
        assert_eq!(result1.is_ok(), result2.is_ok());
        assert_eq!(result2.is_ok(), result3.is_ok());
    }

    /// Property 2: Feature Consistency - Feature config validation fails consistently
    /// *For any* invalid feature configuration, validation SHALL consistently fail
    /// across multiple invocations.
    ///
    /// **Feature: enterprise-boilerplates, Property 2: Feature Consistency**
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_feature_consistency_validation_fails_consistently() {
        let module = SecurityFeatureModule;
        let config = FeatureConfig::new(""); // Empty organization name

        // Validate multiple times
        let result1 = module.validate_config(&config);
        let result2 = module.validate_config(&config);
        let result3 = module.validate_config(&config);

        // All results should fail
        assert!(result1.is_err());
        assert!(result2.is_err());
        assert!(result3.is_err());
    }
}
