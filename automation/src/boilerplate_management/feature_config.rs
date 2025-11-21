//! Feature configuration and injection

use crate::boilerplate_management::{
    BoilerplateError, BoilerplateResult, EnterpriseFeature, GeneratedProject, ValidationResult,
};
use std::collections::HashMap;

/// Feature configurator for enterprise features
pub struct FeatureConfigurator;

impl FeatureConfigurator {
    /// Validate feature compatibility
    pub fn validate_compatibility(features: &[EnterpriseFeature]) -> BoilerplateResult<ValidationResult> {
        let mut errors = Vec::new();
        let mut warnings = Vec::new();

        // Check for circular dependencies
        for feature in features {
            for dep in &feature.dependencies {
                if !features.iter().any(|f| &f.name == dep) {
                    errors.push(format!(
                        "Feature '{}' depends on '{}' which is not available",
                        feature.name, dep
                    ));
                }
            }
        }

        // Check for conflicting features
        let conflicting_pairs = vec![
            ("basic-auth", "oauth2"),
            ("local-storage", "cloud-storage"),
        ];

        for (feature1, feature2) in conflicting_pairs {
            let has_feature1 = features.iter().any(|f| f.name == feature1);
            let has_feature2 = features.iter().any(|f| f.name == feature2);

            if has_feature1 && has_feature2 {
                warnings.push(format!(
                    "Features '{}' and '{}' may conflict",
                    feature1, feature2
                ));
            }
        }

        Ok(ValidationResult {
            is_valid: errors.is_empty(),
            errors,
            warnings,
        })
    }

    /// Inject security features into project
    pub fn inject_security_features(
        project: &mut GeneratedProject,
        config: &HashMap<String, String>,
    ) -> BoilerplateResult<()> {
        // Add security configuration files
        let security_config = format!(
            "# Security Configuration\n\
             # Authentication: {}\n\
             # Encryption: {}\n\
             # Rate Limiting: {}",
            config.get("auth_type").unwrap_or(&"jwt".to_string()),
            config.get("encryption").unwrap_or(&"aes256".to_string()),
            config.get("rate_limiting").unwrap_or(&"enabled".to_string())
        );

        project.configuration_files.push(crate::boilerplate_management::ConfigurationFile {
            path: "config/security.yaml".to_string(),
            content: security_config,
        });

        Ok(())
    }

    /// Inject compliance features into project
    pub fn inject_compliance_features(
        project: &mut GeneratedProject,
        config: &HashMap<String, String>,
    ) -> BoilerplateResult<()> {
        // Add compliance configuration files
        let compliance_config = format!(
            "# Compliance Configuration\n\
             # Audit Logging: {}\n\
             # Data Protection: {}\n\
             # Retention Policy: {}",
            config.get("audit_logging").unwrap_or(&"enabled".to_string()),
            config.get("data_protection").unwrap_or(&"enabled".to_string()),
            config.get("retention_days").unwrap_or(&"90".to_string())
        );

        project.configuration_files.push(crate::boilerplate_management::ConfigurationFile {
            path: "config/compliance.yaml".to_string(),
            content: compliance_config,
        });

        Ok(())
    }

    /// Inject monitoring features into project
    pub fn inject_monitoring_features(
        project: &mut GeneratedProject,
        config: &HashMap<String, String>,
    ) -> BoilerplateResult<()> {
        // Add monitoring configuration files
        let monitoring_config = format!(
            "# Monitoring Configuration\n\
             # Logging: {}\n\
             # Metrics: {}\n\
             # Tracing: {}",
            config.get("logging").unwrap_or(&"enabled".to_string()),
            config.get("metrics").unwrap_or(&"prometheus".to_string()),
            config.get("tracing").unwrap_or(&"jaeger".to_string())
        );

        project.configuration_files.push(crate::boilerplate_management::ConfigurationFile {
            path: "config/monitoring.yaml".to_string(),
            content: monitoring_config,
        });

        Ok(())
    }

    /// Inject multi-tenancy features into project
    pub fn inject_multi_tenancy_features(
        project: &mut GeneratedProject,
        config: &HashMap<String, String>,
    ) -> BoilerplateResult<()> {
        // Add multi-tenancy configuration files
        let multi_tenancy_config = format!(
            "# Multi-Tenancy Configuration\n\
             # Isolation Level: {}\n\
             # Tenant Resolution: {}\n\
             # Data Segregation: {}",
            config.get("isolation_level").unwrap_or(&"database".to_string()),
            config.get("tenant_resolution").unwrap_or(&"header".to_string()),
            config.get("data_segregation").unwrap_or(&"enabled".to_string())
        );

        project.configuration_files.push(crate::boilerplate_management::ConfigurationFile {
            path: "config/multi-tenancy.yaml".to_string(),
            content: multi_tenancy_config,
        });

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_compatibility_valid() {
        let features = vec![
            EnterpriseFeature {
                name: "security".to_string(),
                description: "Security features".to_string(),
                enabled_by_default: true,
                dependencies: vec![],
                config: HashMap::new(),
            },
            EnterpriseFeature {
                name: "logging".to_string(),
                description: "Logging features".to_string(),
                enabled_by_default: true,
                dependencies: vec!["security".to_string()],
                config: HashMap::new(),
            },
        ];

        let result = FeatureConfigurator::validate_compatibility(&features).unwrap();
        assert!(result.is_valid);
        assert!(result.errors.is_empty());
    }

    #[test]
    fn test_validate_compatibility_missing_dependency() {
        let features = vec![EnterpriseFeature {
            name: "logging".to_string(),
            description: "Logging features".to_string(),
            enabled_by_default: true,
            dependencies: vec!["nonexistent".to_string()],
            config: HashMap::new(),
        }];

        let result = FeatureConfigurator::validate_compatibility(&features).unwrap();
        assert!(!result.is_valid);
        assert!(!result.errors.is_empty());
    }

    #[test]
    fn test_inject_security_features() {
        let mut project = create_test_project();
        let mut config = HashMap::new();
        config.insert("auth_type".to_string(), "oauth2".to_string());

        assert!(FeatureConfigurator::inject_security_features(&mut project, &config).is_ok());
        assert!(project
            .configuration_files
            .iter()
            .any(|f| f.path == "config/security.yaml"));
    }

    fn create_test_project() -> GeneratedProject {
        GeneratedProject {
            root_path: "/test/project".to_string(),
            structure: crate::boilerplate_management::ProjectStructure {
                root: "project".to_string(),
                directories: vec!["src".to_string(), "config".to_string()],
            },
            configuration_files: vec![],
            source_files: vec![],
            documentation_files: vec![],
            cicd_files: vec![],
            applied_standards: vec![],
            compliance_status: crate::boilerplate_management::ComplianceStatus::Pending,
        }
    }
}
