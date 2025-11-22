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

