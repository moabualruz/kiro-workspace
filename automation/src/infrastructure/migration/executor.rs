/// Migration executor
///
/// Executes the migration of legacy projects into workspace projects.
use super::error::{MigrationError, MigrationResult};
use super::{CodebaseAnalysis, MigrationOptions};
use std::path::{Path, PathBuf};

/// Executes migration of legacy project to workspace project
pub struct MigrationExecutor;

impl MigrationExecutor {
    /// Execute migration
    pub fn execute(
        analysis: &CodebaseAnalysis,
        options: &MigrationOptions,
        workspace_path: &Path,
    ) -> MigrationResult<PathBuf> {
        // Validate options
        Self::validate_options(options)?;

        // Create project directory
        let project_path = workspace_path.join("projects").join(&options.project_name);
        std::fs::create_dir_all(&project_path).map_err(|e| {
            MigrationError::ProjectCreationFailed(format!(
                "Failed to create project directory: {}",
                e
            ))
        })?;

        // Create project metadata
        Self::create_project_metadata(&project_path, analysis, options)?;

        // Create initial boilerplate structure
        Self::create_boilerplate_structure(&project_path, options)?;

        // Create initial specs
        Self::create_initial_specs(&project_path, analysis, options)?;

        Ok(project_path)
    }

    /// Validate migration options
    fn validate_options(options: &MigrationOptions) -> MigrationResult<()> {
        if options.project_name.is_empty() {
            return Err(MigrationError::InvalidMigrationOptions(
                "Project name cannot be empty".to_string(),
            ));
        }

        if options.target_technology.is_empty() {
            return Err(MigrationError::InvalidMigrationOptions(
                "Target technology cannot be empty".to_string(),
            ));
        }

        if options.target_framework.is_empty() {
            return Err(MigrationError::InvalidMigrationOptions(
                "Target framework cannot be empty".to_string(),
            ));
        }

        if options.target_architecture.is_empty() {
            return Err(MigrationError::InvalidMigrationOptions(
                "Target architecture cannot be empty".to_string(),
            ));
        }

        Ok(())
    }

    /// Create project metadata
    fn create_project_metadata(
        project_path: &Path,
        analysis: &CodebaseAnalysis,
        options: &MigrationOptions,
    ) -> MigrationResult<()> {
        // Create .kiro/specs directory
        let specs_path = project_path
            .join(".kiro")
            .join("specs")
            .join(&options.project_name);
        std::fs::create_dir_all(&specs_path).map_err(|e| {
            MigrationError::ProjectCreationFailed(format!(
                "Failed to create specs directory: {}",
                e
            ))
        })?;

        // Create project metadata file
        let metadata = serde_json::json!({
            "project": {
                "name": options.project_name,
                "description": options.project_description.as_ref().unwrap_or(&"Migrated project".to_string()),
                "technology_stack": {
                    "language": options.target_technology,
                    "framework": options.target_framework,
                    "database": analysis.technology_stack.database,
                    "orm": analysis.technology_stack.orm,
                    "api_style": analysis.technology_stack.api_style,
                },
                "architecture": options.target_architecture,
                "entities": analysis.domain_models.iter().map(|m| {
                    serde_json::json!({
                        "name": m.name,
                        "description": m.description,
                        "fields": m.fields.iter().map(|f| {
                            serde_json::json!({
                                "name": f.name,
                                "type": f.field_type,
                                "required": f.required,
                            })
                        }).collect::<Vec<_>>(),
                    })
                }).collect::<Vec<_>>(),
                "apis": analysis.apis.iter().map(|a| {
                    serde_json::json!({
                        "name": a.name,
                        "type": a.api_type,
                        "endpoints": a.endpoints.iter().map(|e| {
                            serde_json::json!({
                                "path": e.path,
                                "method": e.method,
                            })
                        }).collect::<Vec<_>>(),
                    })
                }).collect::<Vec<_>>(),
            }
        });

        let metadata_path = specs_path.join("metadata.json");
        let metadata_str = serde_json::to_string_pretty(&metadata).map_err(|e| {
            MigrationError::SerializationError(format!("Failed to serialize metadata: {}", e))
        })?;

        std::fs::write(&metadata_path, metadata_str).map_err(|e| {
            MigrationError::ProjectCreationFailed(format!("Failed to write metadata file: {}", e))
        })?;

        Ok(())
    }

    /// Create boilerplate structure
    fn create_boilerplate_structure(
        project_path: &Path,
        options: &MigrationOptions,
    ) -> MigrationResult<()> {
        // Create src directory
        let src_path = project_path.join("src");
        std::fs::create_dir_all(&src_path).map_err(|e| {
            MigrationError::ProjectCreationFailed(format!("Failed to create src directory: {}", e))
        })?;

        // Create subdirectories based on architecture
        match options.target_architecture.as_str() {
            "layered" => {
                std::fs::create_dir_all(src_path.join("controllers"))?;
                std::fs::create_dir_all(src_path.join("services"))?;
                std::fs::create_dir_all(src_path.join("repositories"))?;
                std::fs::create_dir_all(src_path.join("entities"))?;
                std::fs::create_dir_all(src_path.join("dto"))?;
            },
            "microservices" => {
                std::fs::create_dir_all(src_path.join("api"))?;
                std::fs::create_dir_all(src_path.join("domain"))?;
                std::fs::create_dir_all(src_path.join("infrastructure"))?;
            },
            _ => {
                std::fs::create_dir_all(src_path.join("modules"))?;
            },
        }

        // Create tests directory
        std::fs::create_dir_all(project_path.join("tests")).map_err(|e| {
            MigrationError::ProjectCreationFailed(format!(
                "Failed to create tests directory: {}",
                e
            ))
        })?;

        // Create config directory
        std::fs::create_dir_all(project_path.join("config")).map_err(|e| {
            MigrationError::ProjectCreationFailed(format!(
                "Failed to create config directory: {}",
                e
            ))
        })?;

        Ok(())
    }

    /// Create initial specs
    fn create_initial_specs(
        project_path: &Path,
        analysis: &CodebaseAnalysis,
        options: &MigrationOptions,
    ) -> MigrationResult<()> {
        let specs_path = project_path
            .join(".kiro")
            .join("specs")
            .join(&options.project_name);

        // Create requirements.md
        let requirements = format!(
            r#"# {} - Requirements

## Introduction

This project was migrated from a legacy codebase. The following requirements were extracted from the analysis.

## Glossary

- **Project**: {}
- **Technology Stack**: {} with {}
- **Architecture**: {}

## Requirements

### Requirement 1: Migrated Entities

**User Story**: As a developer, I want to work with the migrated domain entities.

**Acceptance Criteria**:

1. THE System SHALL provide access to all migrated entities
2. THE System SHALL maintain entity relationships
3. THE System SHALL validate entity data
4. THE System SHALL provide CRUD operations for all entities
5. THE System SHALL support entity queries and filtering

{}

### Requirement 2: Migrated APIs

**User Story**: As a developer, I want to use the migrated APIs.

**Acceptance Criteria**:

1. THE System SHALL expose all migrated API endpoints
2. THE System SHALL maintain API contracts
3. THE System SHALL validate API requests
4. THE System SHALL provide proper error handling
5. THE System SHALL support API versioning

{}
"#,
            options.project_name,
            options.project_name,
            options.target_technology,
            options.target_framework,
            options.target_architecture,
            Self::format_entities_requirements(&analysis.domain_models),
            Self::format_apis_requirements(&analysis.apis),
        );

        std::fs::write(specs_path.join("requirements.md"), requirements).map_err(|e| {
            MigrationError::ProjectCreationFailed(format!("Failed to write requirements.md: {}", e))
        })?;

        // Create design.md
        let design = format!(
            r#"# {} - Design

## Overview

This is the design document for the migrated project {}.

## Architecture

The project uses a {} architecture with {} framework.

### Technology Stack

- **Language**: {}
- **Framework**: {}
- **Database**: {}
- **ORM**: {}
- **API Style**: {}

### Project Structure

```
src/
├── controllers/
├── services/
├── repositories/
├── entities/
├── dto/
└── utils/

tests/
├── unit/
├── integration/
└── e2e/

config/
└── database.config.ts
```

## Domain Models

The following domain models were extracted from the legacy codebase:

{}

## APIs

The following APIs were extracted from the legacy codebase:

{}

## Next Steps

1. Review and refine the extracted domain models
2. Review and refine the extracted APIs
3. Implement business logic
4. Add comprehensive tests
5. Deploy to production
"#,
            options.project_name,
            options.project_name,
            options.target_architecture,
            options.target_framework,
            options.target_technology,
            options.target_framework,
            analysis
                .technology_stack
                .database
                .as_ref()
                .unwrap_or(&"Not detected".to_string()),
            analysis
                .technology_stack
                .orm
                .as_ref()
                .unwrap_or(&"Not detected".to_string()),
            analysis.technology_stack.api_style.join(", "),
            Self::format_entities_design(&analysis.domain_models),
            Self::format_apis_design(&analysis.apis),
        );

        std::fs::write(specs_path.join("design.md"), design).map_err(|e| {
            MigrationError::ProjectCreationFailed(format!("Failed to write design.md: {}", e))
        })?;

        // Create tasks.md
        let tasks = format!(
            r#"# {} - Implementation Tasks

## Overview

This is the implementation plan for the migrated project {}.

## Phase 1: Setup and Configuration

- [ ] 1. Set up project structure and dependencies
  - Create package.json/requirements.txt/pom.xml
  - Install dependencies
  - Configure build system
  - _Requirements: 1, 2_

- [ ] 2. Configure database and ORM
  - Set up database connection
  - Configure ORM
  - Create migrations
  - _Requirements: 1_

## Phase 2: Entity Implementation

- [ ] 3. Implement domain entities
  - Create entity classes
  - Add validation
  - Add relationships
  - _Requirements: 1_

- [ ] 4. Implement repositories
  - Create repository interfaces
  - Implement CRUD operations
  - Add query methods
  - _Requirements: 1_

## Phase 3: API Implementation

- [ ] 5. Implement API endpoints
  - Create controllers
  - Implement request/response handling
  - Add error handling
  - _Requirements: 2_

- [ ] 6. Add API documentation
  - Document endpoints
  - Add examples
  - Create API specification
  - _Requirements: 2_

## Phase 4: Testing

- [ ] 7. Write unit tests
  - Test entities
  - Test repositories
  - Test services
  - _Requirements: 1, 2_

- [ ] 8. Write integration tests
  - Test API endpoints
  - Test database operations
  - Test workflows
  - _Requirements: 1, 2_

## Phase 5: Deployment

- [ ] 9. Prepare for deployment
  - Create deployment configuration
  - Set up CI/CD
  - Create deployment documentation
  - _Requirements: 1, 2_
"#,
            options.project_name, options.project_name,
        );

        std::fs::write(specs_path.join("tasks.md"), tasks).map_err(|e| {
            MigrationError::ProjectCreationFailed(format!("Failed to write tasks.md: {}", e))
        })?;

        Ok(())
    }

    /// Format entities for requirements
    fn format_entities_requirements(entities: &[super::DomainModel]) -> String {
        if entities.is_empty() {
            return "No entities were extracted from the legacy codebase.".to_string();
        }

        let mut result = String::new();
        for entity in entities {
            result.push_str(&format!(
                "\n- **{}**: {}\n",
                entity.name,
                entity.description.as_ref().unwrap_or(&"Entity".to_string())
            ));
        }
        result
    }

    /// Format APIs for requirements
    fn format_apis_requirements(apis: &[super::APIDefinition]) -> String {
        if apis.is_empty() {
            return "No APIs were extracted from the legacy codebase.".to_string();
        }

        let mut result = String::new();
        for api in apis {
            result.push_str(&format!(
                "\n- **{}** ({}): {} endpoints\n",
                api.name,
                api.api_type,
                api.endpoints.len()
            ));
        }
        result
    }

    /// Format entities for design
    fn format_entities_design(entities: &[super::DomainModel]) -> String {
        if entities.is_empty() {
            return "No entities were extracted.".to_string();
        }

        let mut result = String::new();
        for entity in entities {
            result.push_str(&format!("\n### {}\n\n", entity.name));
            result.push_str("**Fields**:\n");
            for field in &entity.fields {
                result.push_str(&format!(
                    "- `{}`: {} {}\n",
                    field.name,
                    field.field_type,
                    if field.required {
                        "(required)"
                    } else {
                        "(optional)"
                    }
                ));
            }
        }
        result
    }

    /// Format APIs for design
    fn format_apis_design(apis: &[super::APIDefinition]) -> String {
        if apis.is_empty() {
            return "No APIs were extracted.".to_string();
        }

        let mut result = String::new();
        for api in apis {
            result.push_str(&format!("\n### {} ({})\n\n", api.name, api.api_type));
            result.push_str("**Endpoints**:\n");
            for endpoint in &api.endpoints {
                result.push_str(&format!("- `{} {}`\n", endpoint.method, endpoint.path));
            }
        }
        result
    }
}
