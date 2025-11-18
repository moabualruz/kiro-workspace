//! Specification generator for automatic spec creation
//!
//! This module provides functionality to generate project specifications (requirements, design, and tasks)
//! based on project metadata and business documents. Generated specifications follow industry-standard
//! patterns (EARS for requirements, structured design, and hierarchical task lists).

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

use super::GenerationError;

/// Result type for spec generation operations
pub type SpecGenerationResult<T> = Result<T, GenerationError>;

/// Specification generator configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpecGeneratorConfig {
    /// Project name
    pub project_name: String,
    /// Project description
    pub project_description: String,
    /// Architecture type (microservices, monolith, serverless)
    pub architecture: String,
    /// Technology stack
    pub technology_stack: HashMap<String, String>,
    /// Business documents path
    pub business_documents_path: Option<PathBuf>,
    /// Compliance requirements
    pub compliance_requirements: Vec<String>,
    /// Security requirements
    pub security_requirements: Vec<String>,
}

/// Generated specification containing requirements, design, and tasks
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedSpecification {
    /// Generated requirements document
    pub requirements: String,
    /// Generated design document
    pub design: String,
    /// Generated task list
    pub tasks: String,
    /// Metadata about the generation
    pub metadata: SpecificationMetadata,
}

/// Metadata about generated specification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpecificationMetadata {
    /// Generation timestamp
    pub generated_at: String,
    /// Generator version
    pub generator_version: String,
    /// Number of requirements generated
    pub requirements_count: usize,
    /// Number of design sections generated
    pub design_sections_count: usize,
    /// Number of tasks generated
    pub tasks_count: usize,
}

/// Requirements generator
#[derive(Debug)]
pub struct RequirementsGenerator {
    config: SpecGeneratorConfig,
}

impl RequirementsGenerator {
    /// Create a new requirements generator
    pub fn new(config: SpecGeneratorConfig) -> Self {
        RequirementsGenerator { config }
    }

    /// Generate requirements document
    pub fn generate(&self) -> SpecGenerationResult<String> {
        let mut requirements = String::new();

        // Add header
        requirements.push_str(&format!(
            "# {} — Requirements Specification\n\n",
            self.config.project_name
        ));

        // Add introduction
        requirements.push_str("## Introduction\n\n");
        requirements.push_str(&format!(
            "This specification defines the requirements for the {} project.\n\n",
            self.config.project_name
        ));
        requirements.push_str(&format!(
            "**Project Description**: {}\n\n",
            self.config.project_description
        ));

        // Add glossary
        requirements.push_str("## Glossary\n\n");
        requirements.push_str("- **Project**: The application or service being developed\n");
        requirements.push_str("- **Entity**: A domain object with attributes and relationships\n");
        requirements.push_str(
            "- **API**: An application programming interface for external communication\n",
        );
        requirements
            .push_str("- **Metadata**: Project configuration and structure information\n\n");

        // Add core requirements
        requirements.push_str("## Core Requirements\n\n");

        // Requirement 1: Project Setup
        requirements.push_str("### Requirement 1: Project Setup\n\n");
        requirements.push_str("**User Story**: As a developer, I want the project to be properly initialized with all necessary configuration.\n\n");
        requirements.push_str("**Acceptance Criteria**:\n\n");
        requirements
            .push_str("1. THE Project SHALL be initialized with the selected architecture\n");
        requirements.push_str("2. THE Project SHALL include all necessary configuration files\n");
        requirements.push_str("3. THE Project SHALL follow the selected technology stack\n");
        requirements.push_str("4. THE Project SHALL include CI/CD configuration\n");
        requirements.push_str("5. THE Project SHALL include deployment configuration\n\n");

        // Requirement 2: Entity Management
        requirements.push_str("### Requirement 2: Entity Management\n\n");
        requirements.push_str(
            "**User Story**: As a developer, I want to define and manage domain entities.\n\n",
        );
        requirements.push_str("**Acceptance Criteria**:\n\n");
        requirements.push_str("1. THE Project SHALL support entity definition with attributes\n");
        requirements.push_str("2. THE Project SHALL support entity relationships\n");
        requirements.push_str("3. THE Project SHALL generate CRUD operations for entities\n");
        requirements.push_str("4. THE Project SHALL generate database migrations for entities\n");
        requirements.push_str("5. THE Project SHALL validate entity definitions\n\n");

        // Requirement 3: API Generation
        requirements.push_str("### Requirement 3: API Generation\n\n");
        requirements.push_str("**User Story**: As a developer, I want REST and GraphQL APIs automatically generated.\n\n");
        requirements.push_str("**Acceptance Criteria**:\n\n");
        requirements.push_str("1. THE Project SHALL generate REST endpoints for entities\n");
        requirements.push_str("2. THE Project SHALL generate GraphQL schema and operations\n");
        requirements.push_str("3. THE Project SHALL include error handling in generated APIs\n");
        requirements.push_str("4. THE Project SHALL include validation in generated APIs\n");
        requirements.push_str(
            "5. THE Project SHALL include authentication/authorization in generated APIs\n\n",
        );

        // Add compliance requirements if any
        if !self.config.compliance_requirements.is_empty() {
            requirements.push_str("## Compliance Requirements\n\n");
            for req in self.config.compliance_requirements.iter() {
                requirements.push_str(&format!("- {}\n", req));
            }
            requirements.push_str("\n");
        }

        // Add security requirements if any
        if !self.config.security_requirements.is_empty() {
            requirements.push_str("## Security Requirements\n\n");
            for req in self.config.security_requirements.iter() {
                requirements.push_str(&format!("- {}\n", req));
            }
            requirements.push_str("\n");
        }

        Ok(requirements)
    }
}

/// Design generator
#[derive(Debug)]
pub struct DesignGenerator {
    config: SpecGeneratorConfig,
}

impl DesignGenerator {
    /// Create a new design generator
    pub fn new(config: SpecGeneratorConfig) -> Self {
        DesignGenerator { config }
    }

    /// Generate design document
    pub fn generate(&self) -> SpecGenerationResult<String> {
        let mut design = String::new();

        // Add header
        design.push_str(&format!(
            "# {} — Design Document\n\n",
            self.config.project_name
        ));

        // Add overview
        design.push_str("## Overview\n\n");
        design.push_str(&format!(
            "This document describes the design of the {} project.\n\n",
            self.config.project_name
        ));
        design.push_str(&format!(
            "**Architecture**: {}\n\n",
            self.config.architecture
        ));

        // Add architecture section
        design.push_str("## Architecture\n\n");
        design.push_str(&format!(
            "The project uses a {} architecture pattern.\n\n",
            self.config.architecture
        ));

        match self.config.architecture.as_str() {
            "microservices" => {
                design.push_str("### Microservices Architecture\n\n");
                design.push_str("- Services are independently deployable\n");
                design.push_str("- Services communicate via APIs\n");
                design.push_str("- Each service has its own database\n");
                design.push_str("- Services are organized by domain\n\n");
            }
            "monolith" => {
                design.push_str("### Monolithic Architecture\n\n");
                design.push_str("- Single deployable unit\n");
                design.push_str("- Shared database\n");
                design.push_str("- Organized by layers (presentation, business, data)\n");
                design.push_str("- Easier to develop initially, harder to scale\n\n");
            }
            "serverless" => {
                design.push_str("### Serverless Architecture\n\n");
                design.push_str("- Functions as the primary unit of deployment\n");
                design.push_str("- Event-driven execution\n");
                design.push_str("- Managed infrastructure\n");
                design.push_str("- Pay-per-execution pricing\n\n");
            }
            _ => {
                design.push_str("### Custom Architecture\n\n");
                design.push_str("- Custom architecture pattern\n\n");
            }
        }

        // Add technology stack section
        design.push_str("## Technology Stack\n\n");
        for (key, value) in &self.config.technology_stack {
            design.push_str(&format!("- **{}**: {}\n", key, value));
        }
        design.push_str("\n");

        // Add components section
        design.push_str("## Components\n\n");
        design.push_str("### Core Components\n\n");
        design.push_str("- **API Layer**: Handles HTTP requests and responses\n");
        design.push_str("- **Business Logic Layer**: Implements domain logic\n");
        design.push_str("- **Data Access Layer**: Manages database operations\n");
        design.push_str("- **Configuration**: Manages application configuration\n\n");

        // Add data models section
        design.push_str("## Data Models\n\n");
        design.push_str("Data models are defined in the project metadata and include:\n\n");
        design.push_str("- **Entities**: Domain objects with attributes and relationships\n");
        design.push_str("- **Events**: Domain events representing state changes\n");
        design.push_str("- **Value Objects**: Immutable objects representing values\n\n");

        // Add error handling section
        design.push_str("## Error Handling\n\n");
        design.push_str("- All errors are logged with context\n");
        design.push_str("- HTTP errors return appropriate status codes\n");
        design.push_str("- Validation errors are returned to the client\n");
        design.push_str("- Internal errors are logged but not exposed to clients\n\n");

        // Add testing strategy section
        design.push_str("## Testing Strategy\n\n");
        design.push_str("- **Unit Tests**: Test individual functions and methods\n");
        design.push_str("- **Integration Tests**: Test component interactions\n");
        design.push_str("- **API Tests**: Test API endpoints\n");
        design.push_str("- **Database Tests**: Test data access layer\n\n");

        Ok(design)
    }
}

/// Task list generator
#[derive(Debug)]
pub struct TaskListGenerator {
    config: SpecGeneratorConfig,
}

impl TaskListGenerator {
    /// Create a new task list generator
    pub fn new(config: SpecGeneratorConfig) -> Self {
        TaskListGenerator { config }
    }

    /// Generate task list
    pub fn generate(&self) -> SpecGenerationResult<String> {
        let mut tasks = String::new();

        // Add header
        tasks.push_str(&format!(
            "# {} — Implementation Plan\n\n",
            self.config.project_name
        ));

        // Add overview
        tasks.push_str("## Overview\n\n");
        tasks.push_str("This implementation plan breaks down the project into discrete, manageable coding tasks.\n\n");

        // Add phase 1: Setup
        tasks.push_str("## Phase 1: Project Setup\n\n");
        tasks.push_str("- [ ] 1. Initialize project structure\n");
        tasks.push_str("  - Create directory structure\n");
        tasks.push_str("  - Initialize configuration files\n");
        tasks.push_str("  - Set up build system\n");
        tasks.push_str("  - _Requirements: 1_\n\n");

        tasks.push_str("- [ ] 2. Set up development environment\n");
        tasks.push_str("  - Configure IDE/editor\n");
        tasks.push_str("  - Set up linting and formatting\n");
        tasks.push_str("  - Configure testing framework\n");
        tasks.push_str("  - _Requirements: 1_\n\n");

        // Add phase 2: Core Implementation
        tasks.push_str("## Phase 2: Core Implementation\n\n");
        tasks.push_str("- [ ] 3. Implement data models\n");
        tasks.push_str("  - Define entity structures\n");
        tasks.push_str("  - Implement validation\n");
        tasks.push_str("  - Create database schema\n");
        tasks.push_str("  - _Requirements: 2_\n\n");

        tasks.push_str("- [ ] 4. Implement API layer\n");
        tasks.push_str("  - Create REST endpoints\n");
        tasks.push_str("  - Implement GraphQL schema\n");
        tasks.push_str("  - Add error handling\n");
        tasks.push_str("  - _Requirements: 3_\n\n");

        tasks.push_str("- [ ] 5. Implement business logic\n");
        tasks.push_str("  - Implement CRUD operations\n");
        tasks.push_str("  - Implement domain logic\n");
        tasks.push_str("  - Add validation\n");
        tasks.push_str("  - _Requirements: 2, 3_\n\n");

        // Add phase 3: Testing
        tasks.push_str("## Phase 3: Testing\n\n");
        tasks.push_str("- [ ]* 6. Write unit tests\n");
        tasks.push_str("  - Test data models\n");
        tasks.push_str("  - Test business logic\n");
        tasks.push_str("  - Test API endpoints\n");
        tasks.push_str("  - _Requirements: 1, 2, 3_\n\n");

        tasks.push_str("- [ ]* 7. Write integration tests\n");
        tasks.push_str("  - Test component interactions\n");
        tasks.push_str("  - Test database operations\n");
        tasks.push_str("  - Test API integration\n");
        tasks.push_str("  - _Requirements: 1, 2, 3_\n\n");

        // Add phase 4: Deployment
        tasks.push_str("## Phase 4: Deployment\n\n");
        tasks.push_str("- [ ] 8. Set up CI/CD pipeline\n");
        tasks.push_str("  - Configure build pipeline\n");
        tasks.push_str("  - Set up automated testing\n");
        tasks.push_str("  - Configure deployment\n");
        tasks.push_str("  - _Requirements: 1_\n\n");

        tasks.push_str("- [ ] 9. Deploy to production\n");
        tasks.push_str("  - Configure production environment\n");
        tasks.push_str("  - Deploy application\n");
        tasks.push_str("  - Set up monitoring\n");
        tasks.push_str("  - _Requirements: 1_\n\n");

        Ok(tasks)
    }
}

/// Main specification generator
#[derive(Debug)]
pub struct SpecificationGenerator {
    config: SpecGeneratorConfig,
}

impl SpecificationGenerator {
    /// Create a new specification generator
    pub fn new(config: SpecGeneratorConfig) -> Self {
        SpecificationGenerator { config }
    }

    /// Generate complete specification
    pub fn generate(&self) -> SpecGenerationResult<GeneratedSpecification> {
        // Generate requirements
        let requirements_gen = RequirementsGenerator::new(self.config.clone());
        let requirements = requirements_gen.generate()?;

        // Generate design
        let design_gen = DesignGenerator::new(self.config.clone());
        let design = design_gen.generate()?;

        // Generate tasks
        let tasks_gen = TaskListGenerator::new(self.config.clone());
        let tasks = tasks_gen.generate()?;

        // Count sections
        let requirements_count = requirements
            .lines()
            .filter(|l| l.starts_with("### Requirement"))
            .count();
        let design_sections_count = design.lines().filter(|l| l.starts_with("## ")).count();
        let tasks_count = tasks.lines().filter(|l| l.starts_with("- [ ]")).count();

        let metadata = SpecificationMetadata {
            generated_at: chrono::Local::now().to_rfc3339(),
            generator_version: "1.0.0".to_string(),
            requirements_count,
            design_sections_count,
            tasks_count,
        };

        Ok(GeneratedSpecification {
            requirements,
            design,
            tasks,
            metadata,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_config() -> SpecGeneratorConfig {
        let mut tech_stack = HashMap::new();
        tech_stack.insert("language".to_string(), "rust".to_string());
        tech_stack.insert("framework".to_string(), "axum".to_string());
        tech_stack.insert("database".to_string(), "postgresql".to_string());

        SpecGeneratorConfig {
            project_name: "test-project".to_string(),
            project_description: "A test project".to_string(),
            architecture: "microservices".to_string(),
            technology_stack: tech_stack,
            business_documents_path: None,
            compliance_requirements: vec!["HIPAA".to_string()],
            security_requirements: vec!["JWT authentication".to_string()],
        }
    }

    #[test]
    fn test_requirements_generator() {
        let config = create_test_config();
        let gen = RequirementsGenerator::new(config);
        let result = gen.generate();

        assert!(result.is_ok());
        let requirements = result.unwrap();
        assert!(requirements.contains("test-project"));
        assert!(requirements.contains("Requirement 1"));
        assert!(requirements.contains("HIPAA"));
    }

    #[test]
    fn test_design_generator() {
        let config = create_test_config();
        let gen = DesignGenerator::new(config);
        let result = gen.generate();

        assert!(result.is_ok());
        let design = result.unwrap();
        assert!(design.contains("test-project"));
        assert!(design.contains("microservices"));
        assert!(design.contains("axum"));
    }

    #[test]
    fn test_task_list_generator() {
        let config = create_test_config();
        let gen = TaskListGenerator::new(config);
        let result = gen.generate();

        assert!(result.is_ok());
        let tasks = result.unwrap();
        assert!(tasks.contains("test-project"));
        assert!(tasks.contains("Phase 1"));
        assert!(tasks.contains("[ ]"));
    }

    #[test]
    fn test_specification_generator() {
        let config = create_test_config();
        let gen = SpecificationGenerator::new(config);
        let result = gen.generate();

        assert!(result.is_ok());
        let spec = result.unwrap();
        assert!(!spec.requirements.is_empty());
        assert!(!spec.design.is_empty());
        assert!(!spec.tasks.is_empty());
        assert!(spec.metadata.requirements_count > 0);
        assert!(spec.metadata.design_sections_count > 0);
        assert!(spec.metadata.tasks_count > 0);
    }
}
