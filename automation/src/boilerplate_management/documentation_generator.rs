//! Documentation generator for enterprise boilerplates

use crate::boilerplate_management::{BoilerplateResult, DocumentationFile, GeneratedProject};
use std::collections::HashMap;

/// Documentation generator for enterprise projects
pub struct DocumentationGenerator;

impl DocumentationGenerator {
    /// Generate documentation for a project
    pub fn generate_documentation(
        project: &GeneratedProject,
        boilerplate_name: &str,
    ) -> BoilerplateResult<Vec<DocumentationFile>> {
        let mut docs = Vec::new();

        // Generate architecture guide
        docs.push(DocumentationFile {
            path: "docs/ARCHITECTURE.md".to_string(),
            content: Self::generate_architecture_guide(boilerplate_name),
        });

        // Generate feature guide
        docs.push(DocumentationFile {
            path: "docs/FEATURES.md".to_string(),
            content: Self::generate_feature_guide(&project.applied_standards),
        });

        // Generate security guide
        docs.push(DocumentationFile {
            path: "docs/SECURITY.md".to_string(),
            content: Self::generate_security_guide(),
        });

        // Generate compliance guide
        docs.push(DocumentationFile {
            path: "docs/COMPLIANCE.md".to_string(),
            content: Self::generate_compliance_guide(),
        });

        // Generate deployment guide
        docs.push(DocumentationFile {
            path: "docs/DEPLOYMENT.md".to_string(),
            content: Self::generate_deployment_guide(),
        });

        // Generate README
        docs.push(DocumentationFile {
            path: "README.md".to_string(),
            content: Self::generate_readme(boilerplate_name),
        });

        Ok(docs)
    }

    /// Generate architecture guide
    fn generate_architecture_guide(boilerplate_name: &str) -> String {
        format!(
            "# Architecture Guide\n\n\
             ## Overview\n\n\
             This document describes the architecture of the {} boilerplate.\n\n\
             ## Components\n\n\
             - **API Layer**: Handles HTTP requests and responses\n\
             - **Business Logic**: Core application logic\n\
             - **Data Access**: Database operations\n\
             - **Configuration**: Application configuration\n\n\
             ## Design Patterns\n\n\
             - **Layered Architecture**: Clear separation of concerns\n\
             - **Dependency Injection**: Loose coupling between components\n\
             - **Repository Pattern**: Data access abstraction\n\n\
             ## Best Practices\n\n\
             - Follow SOLID principles\n\
             - Write testable code\n\
             - Document complex logic\n",
            boilerplate_name
        )
    }

    /// Generate feature guide
    fn generate_feature_guide(features: &[String]) -> String {
        let mut guide = "# Feature Guide\n\n## Included Features\n\n".to_string();

        for feature in features {
            guide.push_str(&format!("### {}\n\n", feature));
            guide.push_str(&format!("The {} feature is included in this boilerplate.\n\n", feature));
        }

        guide.push_str("## Configuration\n\n\
                       Each feature can be configured through the configuration files in the `config/` directory.\n");

        guide
    }

    /// Generate security guide
    fn generate_security_guide() -> String {
        "# Security Guide\n\n\
         ## Authentication\n\n\
         This boilerplate includes JWT-based authentication.\n\n\
         ## Authorization\n\n\
         Role-based access control (RBAC) is implemented.\n\n\
         ## Encryption\n\n\
         Sensitive data is encrypted using AES-256.\n\n\
         ## Best Practices\n\n\
         - Never commit secrets to version control\n\
         - Use environment variables for sensitive configuration\n\
         - Regularly update dependencies\n\
         - Implement rate limiting\n\
         - Use HTTPS for all communications\n"
            .to_string()
    }

    /// Generate compliance guide
    fn generate_compliance_guide() -> String {
        "# Compliance Guide\n\n\
         ## Audit Logging\n\n\
         All operations are logged for audit purposes.\n\n\
         ## Data Protection\n\n\
         Personal data is protected according to applicable regulations.\n\n\
         ## Retention Policies\n\n\
         Data is retained according to configured retention policies.\n\n\
         ## Compliance Checks\n\n\
         Regular compliance checks are performed to ensure adherence to standards.\n"
            .to_string()
    }

    /// Generate deployment guide
    fn generate_deployment_guide() -> String {
        "# Deployment Guide\n\n\
         ## Prerequisites\n\n\
         - Docker\n\
         - Kubernetes (optional)\n\
         - Environment variables configured\n\n\
         ## Deployment Steps\n\n\
         1. Build the Docker image\n\
         2. Push to container registry\n\
         3. Deploy to Kubernetes or Docker Swarm\n\
         4. Configure environment variables\n\
         5. Run database migrations\n\
         6. Verify deployment\n\n\
         ## Monitoring\n\n\
         Monitor application health using the provided health check endpoints.\n"
            .to_string()
    }

    /// Generate README
    fn generate_readme(boilerplate_name: &str) -> String {
        format!(
            "# {}\n\n\
             ## Overview\n\n\
             This is an enterprise-grade boilerplate for building scalable applications.\n\n\
             ## Features\n\n\
             - Security: JWT authentication, RBAC, encryption\n\
             - Compliance: Audit logging, data protection\n\
             - Monitoring: Structured logging, metrics, tracing\n\
             - Multi-tenancy: Tenant isolation, per-tenant configuration\n\n\
             ## Getting Started\n\n\
             1. Clone the repository\n\
             2. Install dependencies\n\
             3. Configure environment variables\n\
             4. Run the application\n\n\
             ## Documentation\n\n\
             - [Architecture](docs/ARCHITECTURE.md)\n\
             - [Features](docs/FEATURES.md)\n\
             - [Security](docs/SECURITY.md)\n\
             - [Compliance](docs/COMPLIANCE.md)\n\
             - [Deployment](docs/DEPLOYMENT.md)\n\n\
             ## License\n\n\
             MIT\n",
            boilerplate_name
        )
    }
}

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

        assert_eq!(docs.len(), 6);
        assert!(docs.iter().any(|d| d.path == "docs/ARCHITECTURE.md"));
        assert!(docs.iter().any(|d| d.path == "docs/FEATURES.md"));
        assert!(docs.iter().any(|d| d.path == "docs/SECURITY.md"));
        assert!(docs.iter().any(|d| d.path == "docs/COMPLIANCE.md"));
        assert!(docs.iter().any(|d| d.path == "docs/DEPLOYMENT.md"));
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
    }
}
