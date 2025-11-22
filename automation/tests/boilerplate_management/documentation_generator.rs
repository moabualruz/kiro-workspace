#[cfg(test)]
mod tests {
    use super::*;
    use crate::boilerplate_management::ProjectStructure;

    fn create_test_project() -> GeneratedProject {
        GeneratedProject {
            root_path: "./test-project".to_string(),
            structure: ProjectStructure {
                root: "test-project".to_string(),
                directories: vec!["src".to_string(), "config".to_string()],
            },
            configuration_files: vec![],
            source_files: vec![],
            documentation_files: vec![],
            cicd_files: vec![],
            applied_standards: vec!["security".to_string(), "compliance".to_string()],
            compliance_status: crate::boilerplate_management::ComplianceStatus::Compliant,
        }
    }

    #[test]
    fn test_generate_documentation() {
        let project = create_test_project();
        let docs = DocumentationGenerator::generate_documentation(&project, "Test Boilerplate")
            .unwrap();

        assert_eq!(docs.len(), 9);
        assert!(docs.iter().any(|d| d.path == "docs/ARCHITECTURE.md"));
        assert!(docs.iter().any(|d| d.path == "docs/FEATURES.md"));
        assert!(docs.iter().any(|d| d.path == "docs/SECURITY.md"));
        assert!(docs.iter().any(|d| d.path == "docs/COMPLIANCE.md"));
        assert!(docs.iter().any(|d| d.path == "docs/DEPLOYMENT.md"));
        assert!(docs.iter().any(|d| d.path == "docs/OPERATIONS.md"));
        assert!(docs.iter().any(|d| d.path == "docs/TROUBLESHOOTING.md"));
        assert!(docs.iter().any(|d| d.path == "docs/CODE_DOCUMENTATION.md"));
        assert!(docs.iter().any(|d| d.path == "README.md"));
    }

    #[test]
    fn test_architecture_guide_content() {
        let guide = DocumentationGenerator::generate_architecture_guide("Test Boilerplate");
        assert!(guide.contains("Architecture Guide"));
        assert!(guide.contains("Components"));
        assert!(guide.contains("Design Patterns"));
    }

    #[test]
    fn test_feature_guide_content() {
        let features = vec!["security".to_string(), "compliance".to_string()];
        let guide = DocumentationGenerator::generate_feature_guide(&features);
        assert!(guide.contains("Feature Guide"));
        assert!(guide.contains("security"));
        assert!(guide.contains("compliance"));
    }

    #[test]
    fn test_security_guide_content() {
        let guide = DocumentationGenerator::generate_security_guide();
        assert!(guide.contains("Security Guide"));
        assert!(guide.contains("Authentication"));
        assert!(guide.contains("Encryption"));
    }

    #[test]
    fn test_compliance_guide_content() {
        let guide = DocumentationGenerator::generate_compliance_guide();
        assert!(guide.contains("Compliance Guide"));
        assert!(guide.contains("Audit Logging"));
        assert!(guide.contains("Data Protection"));
    }

    #[test]
    fn test_deployment_guide_content() {
        let guide = DocumentationGenerator::generate_deployment_guide();
        assert!(guide.contains("Deployment Guide"));
        assert!(guide.contains("Prerequisites"));
        assert!(guide.contains("Deployment Steps"));
    }

    #[test]
    fn test_readme_content() {
        let readme = DocumentationGenerator::generate_readme("Test Boilerplate");
        assert!(readme.contains("Test Boilerplate"));
        assert!(readme.contains("Features"));
        assert!(readme.contains("Getting Started"));
        assert!(readme.contains("Deployment"));
        assert!(readme.contains("Operations"));
        assert!(readme.contains("Troubleshooting"));
    }

    #[test]
    fn test_operations_guide_content() {
        let guide = DocumentationGenerator::generate_operations_guide();
        assert!(guide.contains("Operations Guide"));
        assert!(guide.contains("Startup and Shutdown"));
        assert!(guide.contains("Configuration Management"));
        assert!(guide.contains("Database Operations"));
        assert!(guide.contains("Log Management"));
        assert!(guide.contains("Performance Monitoring"));
        assert!(guide.contains("Maintenance Tasks"));
        assert!(guide.contains("Incident Response"));
    }

    #[test]
    fn test_troubleshooting_guide_content() {
        let guide = DocumentationGenerator::generate_troubleshooting_guide();
        assert!(guide.contains("Troubleshooting Guide"));
        assert!(guide.contains("Common Issues and Solutions"));
        assert!(guide.contains("Application Won't Start"));
        assert!(guide.contains("Database Connection Errors"));
        assert!(guide.contains("High Memory Usage"));
        assert!(guide.contains("Debugging Techniques"));
        assert!(guide.contains("Getting Help"));
    }

    #[test]
    fn test_code_documentation_guide_content() {
        let guide = DocumentationGenerator::generate_code_documentation_guide();
        assert!(guide.contains("Code Documentation Guide"));
        assert!(guide.contains("Documentation Standards"));
        assert!(guide.contains("Module Documentation"));
        assert!(guide.contains("Function Documentation"));
        assert!(guide.contains("Enterprise Feature Documentation"));
        assert!(guide.contains("Best Practices"));
    }

    #[test]
    fn test_deployment_guide_enhanced_content() {
        let guide = DocumentationGenerator::generate_deployment_guide();
        assert!(guide.contains("Deployment Guide"));
        assert!(guide.contains("Prerequisites"));
        assert!(guide.contains("Build the Docker Image"));
        assert!(guide.contains("Push to Container Registry"));
        assert!(guide.contains("Deploy to Kubernetes"));
        assert!(guide.contains("Health Checks"));
        assert!(guide.contains("Rollback Procedures"));
    }

    #[test]
    fn test_documentation_completeness_all_sections_present() {
        let project = create_test_project();
        let docs = DocumentationGenerator::generate_documentation(&project, "Complete Boilerplate")
            .unwrap();

        // Verify all required documentation sections are present
        let paths: Vec<&str> = docs.iter().map(|d| d.path.as_str()).collect();
        
        // Architecture and design documentation
        assert!(paths.contains(&"docs/ARCHITECTURE.md"), "Missing architecture documentation");
        assert!(paths.contains(&"docs/FEATURES.md"), "Missing features documentation");
        
        // Security and compliance documentation
        assert!(paths.contains(&"docs/SECURITY.md"), "Missing security documentation");
        assert!(paths.contains(&"docs/COMPLIANCE.md"), "Missing compliance documentation");
        
        // Operations and deployment documentation
        assert!(paths.contains(&"docs/DEPLOYMENT.md"), "Missing deployment documentation");
        assert!(paths.contains(&"docs/OPERATIONS.md"), "Missing operations documentation");
        
        // Support and troubleshooting documentation
        assert!(paths.contains(&"docs/TROUBLESHOOTING.md"), "Missing troubleshooting documentation");
        assert!(paths.contains(&"docs/CODE_DOCUMENTATION.md"), "Missing code documentation guide");
        
        // Project overview
        assert!(paths.contains(&"README.md"), "Missing README");
    }

    #[test]
    fn test_documentation_includes_best_practices_guidance() {
        // Test architecture guide includes best practices
        let arch_guide = DocumentationGenerator::generate_architecture_guide("Test");
        assert!(arch_guide.contains("Best Practices"), "Architecture guide missing best practices section");
        assert!(arch_guide.contains("SOLID principles"), "Architecture guide missing SOLID principles");
        assert!(arch_guide.contains("testable code"), "Architecture guide missing testability guidance");

        // Test security guide includes best practices
        let security_guide = DocumentationGenerator::generate_security_guide();
        assert!(security_guide.contains("Best Practices"), "Security guide missing best practices section");
        assert!(security_guide.contains("Never commit secrets"), "Security guide missing secrets guidance");
        assert!(security_guide.contains("HTTPS"), "Security guide missing HTTPS guidance");

        // Test operations guide includes best practices
        let ops_guide = DocumentationGenerator::generate_operations_guide();
        assert!(ops_guide.contains("Maintenance Tasks"), "Operations guide missing maintenance guidance");
        assert!(ops_guide.contains("Daily"), "Operations guide missing daily maintenance tasks");
        assert!(ops_guide.contains("Weekly"), "Operations guide missing weekly maintenance tasks");
        assert!(ops_guide.contains("Monthly"), "Operations guide missing monthly maintenance tasks");

        // Test code documentation guide includes best practices
        let code_doc_guide = DocumentationGenerator::generate_code_documentation_guide();
        assert!(code_doc_guide.contains("Best Practices"), "Code documentation guide missing best practices");
        assert!(code_doc_guide.contains("Keep comments up-to-date"), "Code documentation guide missing update guidance");
        assert!(code_doc_guide.contains("Explain why, not what"), "Code documentation guide missing explanation guidance");
    }

    #[test]
    fn test_documentation_includes_configuration_guidance() {
        // Test operations guide includes configuration guidance
        let ops_guide = DocumentationGenerator::generate_operations_guide();
        assert!(ops_guide.contains("Configuration Management"), "Operations guide missing configuration section");
        assert!(ops_guide.contains("Environment Variables"), "Operations guide missing environment variables guidance");
        assert!(ops_guide.contains("Configuration Files"), "Operations guide missing configuration files guidance");
        assert!(ops_guide.contains("NODE_ENV"), "Operations guide missing NODE_ENV configuration");
        assert!(ops_guide.contains("DATABASE_URL"), "Operations guide missing DATABASE_URL configuration");
        assert!(ops_guide.contains("JWT_SECRET"), "Operations guide missing JWT_SECRET configuration");

        // Test deployment guide includes configuration guidance
        let deploy_guide = DocumentationGenerator::generate_deployment_guide();
        assert!(deploy_guide.contains("Configure Environment Variables"), "Deployment guide missing environment configuration");
        assert!(deploy_guide.contains("ConfigMap"), "Deployment guide missing ConfigMap guidance");

        // Test code documentation guide includes configuration documentation
        let code_doc_guide = DocumentationGenerator::generate_code_documentation_guide();
        assert!(code_doc_guide.contains("Configuration Documentation"), "Code documentation guide missing configuration section");
        assert!(code_doc_guide.contains("Configuration Files"), "Code documentation guide missing configuration files guidance");
    }

    #[test]
    fn test_documentation_includes_inline_code_documentation() {
        let code_doc_guide = DocumentationGenerator::generate_code_documentation_guide();
        
        // Verify inline documentation standards are documented
        assert!(code_doc_guide.contains("Module Documentation"), "Missing module documentation standard");
        assert!(code_doc_guide.contains("Function Documentation"), "Missing function documentation standard");
        assert!(code_doc_guide.contains("Class Documentation"), "Missing class documentation standard");
        assert!(code_doc_guide.contains("Complex Logic Comments"), "Missing complex logic comments standard");
        
        // Verify enterprise feature documentation is included
        assert!(code_doc_guide.contains("Enterprise Feature Documentation"), "Missing enterprise feature documentation section");
        assert!(code_doc_guide.contains("Security Features"), "Missing security feature documentation guidance");
        assert!(code_doc_guide.contains("Compliance Features"), "Missing compliance feature documentation guidance");
        assert!(code_doc_guide.contains("Monitoring Features"), "Missing monitoring feature documentation guidance");
        
        // Verify JSDoc/documentation comment examples are present
        assert!(code_doc_guide.contains("/**"), "Missing documentation comment examples");
        assert!(code_doc_guide.contains("@param"), "Missing @param documentation");
        assert!(code_doc_guide.contains("@returns"), "Missing @returns documentation");
        assert!(code_doc_guide.contains("@throws"), "Missing @throws documentation");
        assert!(code_doc_guide.contains("@example"), "Missing @example documentation");
    }

    #[test]
    fn test_documentation_content_not_empty() {
        let project = create_test_project();
        let docs = DocumentationGenerator::generate_documentation(&project, "Test Boilerplate")
            .unwrap();

        // Verify all documentation files have content
        for doc in docs {
            assert!(!doc.content.is_empty(), "Documentation file {} has empty content", doc.path);
            assert!(doc.content.len() > 100, "Documentation file {} has insufficient content", doc.path);
        }
    }

    #[test]
    fn test_readme_includes_documentation_links() {
        let readme = DocumentationGenerator::generate_readme("Test Boilerplate");
        
        // Verify README includes links to all major documentation sections
        assert!(readme.contains("[Architecture]"), "README missing architecture link");
        assert!(readme.contains("[Features]"), "README missing features link");
        assert!(readme.contains("[Security]"), "README missing security link");
        assert!(readme.contains("[Compliance]"), "README missing compliance link");
        assert!(readme.contains("[Deployment]"), "README missing deployment link");
        assert!(readme.contains("[Operations]"), "README missing operations link");
        assert!(readme.contains("[Troubleshooting]"), "README missing troubleshooting link");
        assert!(readme.contains("[Code Documentation]"), "README missing code documentation link");
    }

    #[test]
    fn test_security_guide_includes_all_security_topics() {
        let guide = DocumentationGenerator::generate_security_guide();
        
        // Verify all security topics are covered
        assert!(guide.contains("Authentication"), "Security guide missing authentication");
        assert!(guide.contains("Authorization"), "Security guide missing authorization");
        assert!(guide.contains("Encryption"), "Security guide missing encryption");
        assert!(guide.contains("Best Practices"), "Security guide missing best practices");
        assert!(guide.contains("JWT"), "Security guide missing JWT information");
        assert!(guide.contains("RBAC"), "Security guide missing RBAC information");
        assert!(guide.contains("AES-256"), "Security guide missing encryption algorithm");
    }

    #[test]
    fn test_compliance_guide_includes_all_compliance_topics() {
        let guide = DocumentationGenerator::generate_compliance_guide();
        
        // Verify all compliance topics are covered
        assert!(guide.contains("Audit Logging"), "Compliance guide missing audit logging");
        assert!(guide.contains("Data Protection"), "Compliance guide missing data protection");
        assert!(guide.contains("Retention Policies"), "Compliance guide missing retention policies");
        assert!(guide.contains("Compliance Checks"), "Compliance guide missing compliance checks");
    }

    #[test]
    fn test_troubleshooting_guide_includes_common_issues() {
        let guide = DocumentationGenerator::generate_troubleshooting_guide();
        
        // Verify common issues are documented
        assert!(guide.contains("Application Won't Start"), "Troubleshooting guide missing startup issues");
        assert!(guide.contains("Database Connection Errors"), "Troubleshooting guide missing database issues");
        assert!(guide.contains("High Memory Usage"), "Troubleshooting guide missing memory issues");
        assert!(guide.contains("High CPU Usage"), "Troubleshooting guide missing CPU issues");
        assert!(guide.contains("Slow Requests"), "Troubleshooting guide missing performance issues");
        assert!(guide.contains("Authentication Failures"), "Troubleshooting guide missing auth issues");
        assert!(guide.contains("Permission Denied Errors"), "Troubleshooting guide missing permission issues");
        
        // Verify solutions are provided
        assert!(guide.contains("Solutions"), "Troubleshooting guide missing solutions");
        assert!(guide.contains("Debugging Techniques"), "Troubleshooting guide missing debugging techniques");
    }

    #[test]
    fn test_deployment_guide_includes_all_deployment_steps() {
        let guide = DocumentationGenerator::generate_deployment_guide();
        
        // Verify all deployment steps are documented
        assert!(guide.contains("Prerequisites"), "Deployment guide missing prerequisites");
        assert!(guide.contains("Build the Docker Image"), "Deployment guide missing build step");
        assert!(guide.contains("Push to Container Registry"), "Deployment guide missing push step");
        assert!(guide.contains("Deploy to Kubernetes"), "Deployment guide missing deployment step");
        assert!(guide.contains("Configure Environment Variables"), "Deployment guide missing configuration step");
        assert!(guide.contains("Run Database Migrations"), "Deployment guide missing migration step");
        assert!(guide.contains("Verify Deployment"), "Deployment guide missing verification step");
        
        // Verify health checks are documented
        assert!(guide.contains("Health Checks"), "Deployment guide missing health checks");
        assert!(guide.contains("/health"), "Deployment guide missing health endpoint");
        assert!(guide.contains("/health/ready"), "Deployment guide missing readiness endpoint");
        assert!(guide.contains("/health/live"), "Deployment guide missing liveness endpoint");
    }

    #[test]
    fn test_operations_guide_includes_all_operational_topics() {
        let guide = DocumentationGenerator::generate_operations_guide();
        
        // Verify all operational topics are covered
        assert!(guide.contains("Startup and Shutdown"), "Operations guide missing startup/shutdown");
        assert!(guide.contains("Configuration Management"), "Operations guide missing configuration");
        assert!(guide.contains("Database Operations"), "Operations guide missing database operations");
        assert!(guide.contains("Log Management"), "Operations guide missing log management");
        assert!(guide.contains("Performance Monitoring"), "Operations guide missing performance monitoring");
        assert!(guide.contains("Maintenance Tasks"), "Operations guide missing maintenance tasks");
        assert!(guide.contains("Incident Response"), "Operations guide missing incident response");
    }

    #[test]
    fn test_feature_guide_includes_all_features() {
        let features = vec![
            "security".to_string(),
            "compliance".to_string(),
            "monitoring".to_string(),
            "multi-tenancy".to_string(),
        ];
        let guide = DocumentationGenerator::generate_feature_guide(&features);
        
        // Verify all features are documented
        for feature in &features {
            assert!(guide.contains(feature), "Feature guide missing {}", feature);
        }
        
        // Verify configuration guidance is included
        assert!(guide.contains("Configuration"), "Feature guide missing configuration guidance");
        assert!(guide.contains("config/"), "Feature guide missing config directory reference");
    }

    #[test]
    fn test_architecture_guide_includes_design_patterns() {
        let guide = DocumentationGenerator::generate_architecture_guide("Test");
        
        // Verify design patterns are documented
        assert!(guide.contains("Design Patterns"), "Architecture guide missing design patterns section");
        assert!(guide.contains("Layered Architecture"), "Architecture guide missing layered architecture");
        assert!(guide.contains("Dependency Injection"), "Architecture guide missing dependency injection");
        assert!(guide.contains("Repository Pattern"), "Architecture guide missing repository pattern");
    }

    #[test]
    fn test_architecture_guide_includes_components() {
        let guide = DocumentationGenerator::generate_architecture_guide("Test");
        
        // Verify components are documented
        assert!(guide.contains("Components"), "Architecture guide missing components section");
        assert!(guide.contains("API Layer"), "Architecture guide missing API layer");
        assert!(guide.contains("Business Logic"), "Architecture guide missing business logic");
        assert!(guide.contains("Data Access"), "Architecture guide missing data access");
        assert!(guide.contains("Configuration"), "Architecture guide missing configuration");
    }
}

