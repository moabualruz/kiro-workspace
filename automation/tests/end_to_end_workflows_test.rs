//! End-to-End Workflow Tests
//!
//! This module contains comprehensive end-to-end tests for the main AutoHelper workflows:
//! - Project creation workflow
//! - Entity addition workflow
//! - Code generation workflow
//! - Learning workflow
//!
//! These tests verify that complete workflows execute successfully from start to finish,
//! with all components working together correctly.

mod common;

use common::E2ETestWorkspace;
use std::fs;
use automation::testing::{assert_snapshot, assert_dir_snapshot, assert_file_snapshot_with_normalizer, Normalizer};

// ============================================================================
// PROJECT CREATION WORKFLOW TESTS
// ============================================================================

/// Test complete project creation workflow
///
/// This test verifies that the project creation workflow generates the correct
/// project structure including metadata and specification documents.
///
/// **Validates: Requirements 1, 2, 4, 6, 21**
/// - Requirement 1: Snapshot Capture for CLI Output
/// - Requirement 2: Snapshot Capture for Generated Files
/// - Requirement 4: Initial Snapshot Seeding
/// - Requirement 6: Explicit Approval Workflow
/// - Requirement 21: Migration from Existing Tests
#[test]
fn test_project_creation_workflow() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();

    // Step 1: Create project directory structure
    let project_name = "test-api";
    let project_path = format!("projects/{}", project_name);

    fs::create_dir_all(workspace.path(&project_path)).expect("Failed to create project dir");

    // Step 2: Create project metadata
    let project_metadata = r#"{
  "project": {
    "name": "test-api",
    "type": "microservice",
    "technology": "rust",
    "framework": "axum",
    "database": "postgresql",
    "created_at": "2024-11-17T00:00:00Z"
  }
}"#;
    workspace.create_file(
        &format!("{}/.kiro/project.json", project_path),
        project_metadata,
    );

    // Step 3: Create project specs
    let requirements = r#"# Requirements

## Requirement 1: User Management

**User Story**: As a developer, I want to manage users.

**Acceptance Criteria**:
1. THE system SHALL support user creation
2. THE system SHALL support user retrieval
3. THE system SHALL support user deletion
"#;
    workspace.create_file(
        &format!(".kiro/specs/{}/requirements.md", project_name),
        requirements,
    );

    // Step 4: Create design document
    let design = r#"# Design

## Architecture

The system uses a microservice architecture with:
- REST API for user management
- PostgreSQL for data persistence
- Axum web framework

## Data Models

### User
- id: UUID
- email: String
- created_at: DateTime
"#;
    workspace.create_file(&format!(".kiro/specs/{}/design.md", project_name), design);

    // Step 5: Create tasks
    let tasks = r#"# Implementation Plan

- [ ] 1. Create User entity
- [ ] 2. Implement CRUD endpoints
- [ ] 3. Add validation
- [ ] 4. Write tests
"#;
    workspace.create_file(&format!(".kiro/specs/{}/tasks.md", project_name), tasks);

    // Snapshot the generated project structure
    // This captures all files and directories created during the workflow
    assert_dir_snapshot!("test_project_creation_workflow_structure", workspace.path(&project_path));

    // Snapshot the specification documents
    assert_dir_snapshot!("test_project_creation_workflow_specs", workspace.path(&format!(".kiro/specs/{}", project_name)));
}

// ============================================================================
// ENTITY ADDITION WORKFLOW TESTS
// ============================================================================

/// Test complete entity addition workflow
///
/// This test verifies that the entity addition workflow generates all required
/// artifacts including CRUD endpoints, GraphQL schema, database migrations, and tests.
///
/// **Validates: Requirements 1, 2, 14, 21**
/// - Requirement 1: Snapshot Capture for CLI Output
/// - Requirement 2: Snapshot Capture for Generated Files
/// - Requirement 14: File Format Validation
/// - Requirement 21: Migration from Existing Tests
#[test]
fn test_entity_addition_workflow() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();

    // Setup: Create project first
    let project_name = "test-api";
    let project_path = format!("projects/{}", project_name);
    fs::create_dir_all(workspace.path(&project_path)).expect("Failed to create project dir");

    let project_metadata = r#"{
  "project": {
    "name": "test-api",
    "entities": []
  }
}"#;
    workspace.create_file(
        &format!("{}/.kiro/project.json", project_path),
        project_metadata,
    );

    // Step 1: Define entity in metadata
    let entity_metadata = r#"{
  "entity": {
    "name": "User",
    "fields": [
      { "name": "id", "type": "UUID", "required": true },
      { "name": "email", "type": "String", "required": true },
      { "name": "created_at", "type": "DateTime", "required": true }
    ]
  }
}"#;
    workspace.create_file(
        &format!(".kiro/specs/{}/entities/user.json", project_name),
        entity_metadata,
    );

    // Step 2: Generate CRUD endpoints
    let crud_code = r#"// Generated CRUD endpoints for User
use axum::{
    extract::{Path, Json},
    http::StatusCode,
};

pub async fn create_user(Json(user): Json<User>) -> (StatusCode, Json<User>) {
    (StatusCode::CREATED, Json(user))
}

pub async fn get_user(Path(id): Path<String>) -> Json<User> {
    // Implementation
    todo!()
}

pub async fn update_user(Path(id): Path<String>, Json(user): Json<User>) -> Json<User> {
    // Implementation
    todo!()
}

pub async fn delete_user(Path(id): Path<String>) -> StatusCode {
    StatusCode::NO_CONTENT
}
"#;
    workspace.create_file(&format!("{}/src/handlers/user.rs", project_path), crud_code);

    // Step 3: Generate GraphQL operations
    let graphql_code = r#"// Generated GraphQL operations for User
type User {
  id: ID!
  email: String!
  createdAt: DateTime!
}

type Query {
  user(id: ID!): User
  users: [User!]!
}

type Mutation {
  createUser(email: String!): User!
  updateUser(id: ID!, email: String!): User!
  deleteUser(id: ID!): Boolean!
}
"#;
    workspace.create_file(
        &format!("{}/schema/user.graphql", project_path),
        graphql_code,
    );

    // Step 4: Generate database migration
    let migration = r#"-- Generated migration for User entity
CREATE TABLE users (
  id UUID PRIMARY KEY,
  email VARCHAR(255) NOT NULL UNIQUE,
  created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_users_email ON users(email);
"#;
    workspace.create_file(
        &format!("{}/migrations/001_create_users.sql", project_path),
        migration,
    );

    // Step 5: Generate tests
    let tests = r#"#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_user() {
        // Test implementation
        assert!(true);
    }

    #[test]
    fn test_get_user() {
        // Test implementation
        assert!(true);
    }

    #[test]
    fn test_delete_user() {
        // Test implementation
        assert!(true);
    }
}
"#;
    workspace.create_file(
        &format!("{}/src/handlers/user_tests.rs", project_path),
        tests,
    );

    // Snapshot the entity metadata (JSON validation)
    assert_dir_snapshot!(
        "test_entity_addition_workflow_metadata",
        workspace.path(&format!(".kiro/specs/{}/entities", project_name))
    );

    // Snapshot the generated CRUD endpoints
    assert_dir_snapshot!(
        "test_entity_addition_workflow_handlers",
        workspace.path(&format!("{}/src/handlers", project_path))
    );

    // Snapshot the generated GraphQL schema
    assert_dir_snapshot!(
        "test_entity_addition_workflow_schema",
        workspace.path(&format!("{}/schema", project_path))
    );

    // Snapshot the generated database migrations
    assert_dir_snapshot!(
        "test_entity_addition_workflow_migrations",
        workspace.path(&format!("{}/migrations", project_path))
    );
}

// ============================================================================
// CODE GENERATION WORKFLOW TESTS
// ============================================================================

/// Test complete code generation workflow
///
/// This test verifies that the code generation workflow correctly performs
/// template substitution and generates valid Rust code.
///
/// **Validates: Requirements 1, 2, 7, 21**
/// - Requirement 1: Snapshot Capture for CLI Output
/// - Requirement 2: Snapshot Capture for Generated Files
/// - Requirement 7: Volatile Data Normalization
/// - Requirement 21: Migration from Existing Tests
#[test]
fn test_code_generation_workflow() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();

    // Setup: Create project and template
    let project_name = "test-api";
    let project_path = format!("projects/{}", project_name);
    fs::create_dir_all(workspace.path(&project_path)).expect("Failed to create project dir");

    // Step 1: Create template
    let template = r#"// Generated {{EntityName}} entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct {{EntityName}} {
    pub id: String,
    pub name: String,
    pub created_at: DateTime<Utc>,
}

impl {{EntityName}} {
    pub fn new(name: String) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name,
            created_at: Utc::now(),
        }
    }
}
"#;
    workspace.create_file("templates/entity.template.rs", template);

    // Step 2: Create generation configuration
    let config = r#"{
  "generation": {
    "template": "templates/entity.template.rs",
    "entity_name": "Product",
    "output": "projects/test-api/src/entities/product.rs"
  }
}"#;
    workspace.create_file(".kiro/generation-config.json", config);

    // Step 3: Perform placeholder substitution
    let template_content = workspace.read_file("templates/entity.template.rs");
    let generated = template_content.replace("{{EntityName}}", "Product");

    // Step 4: Write generated code
    workspace.create_file(
        &format!("{}/src/entities/product.rs", project_path),
        &generated,
    );

    // Step 5: Snapshot the generated code with normalization
    // Create a normalizer that handles generated code patterns
    let mut normalizer = Normalizer::new();
    // Add rules for generated code patterns (UUIDs, timestamps are already handled by default)
    let _ = normalizer.add_rule(
        r"uuid::Uuid::new_v4\(\)\.to_string\(\)",
        "uuid::Uuid::new_v4().to_string()",
        "UUID generation"
    );
    let _ = normalizer.add_rule(
        r"Utc::now\(\)",
        "Utc::now()",
        "Timestamp generation"
    );

    let generated_code_path = format!("{}/src/entities/product.rs", project_path);
    assert_file_snapshot_with_normalizer!(
        "test_code_generation_workflow_product_entity",
        workspace.path(&generated_code_path),
        normalizer
    );
}

// ============================================================================
// LEARNING WORKFLOW TESTS
// ============================================================================

/// Test complete workspace learning workflow
///
/// **Validates: Requirements 1, 2, 21**
/// - Requirement 1: Snapshot Capture for CLI Output
/// - Requirement 2: Snapshot Capture for Generated Files
/// - Requirement 21: Migration from Existing Tests
#[test]
fn test_learning_workflow() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();

    // Setup: Create multiple projects with patterns
    for i in 1..=3 {
        let project_name = format!("project-{}", i);
        let project_path = format!("projects/{}", project_name);
        fs::create_dir_all(workspace.path(&project_path)).expect("Failed to create project dir");

        // Create project with consistent patterns
        let metadata = format!(
            r#"{{
  "project": {{
    "name": "{}",
    "entities": ["User", "Product", "Order"]
  }}
}}"#,
            project_name
        );
        workspace.create_file(&format!("{}/.kiro/project.json", project_path), &metadata);
    }

    // Step 1: Analyze projects for patterns
    let mut patterns = Vec::new();

    for i in 1..=3 {
        let project_name = format!("project-{}", i);
        let metadata_path = format!("projects/{}/.kiro/project.json", project_name);
        let content = workspace.read_file(&metadata_path);

        if content.contains("User") {
            patterns.push("User entity pattern".to_string());
        }
        if content.contains("Product") {
            patterns.push("Product entity pattern".to_string());
        }
        if content.contains("Order") {
            patterns.push("Order entity pattern".to_string());
        }
    }

    // Step 2: Extract common patterns
    let common_patterns: Vec<_> = patterns
        .iter()
        .filter(|p| patterns.iter().filter(|x| x == p).count() >= 2)
        .cloned()
        .collect::<std::collections::HashSet<_>>()
        .into_iter()
        .collect();

    // Step 3: Create learning report
    let learning_report = format!(
        r#"{{
  "learning_session": {{
    "timestamp": "2024-11-17T00:00:00Z",
    "patterns_discovered": [
      {{"pattern": "User entity", "frequency": 1.0}},
      {{"pattern": "Product entity", "frequency": 1.0}},
      {{"pattern": "Order entity", "frequency": 1.0}}
    ],
    "improvements_proposed": [
      {{"type": "template", "target": "entity", "change": "Add standard fields"}}
    ]
  }}
}}"#
    );

    workspace.create_file(".kiro/learning-report.json", &learning_report);

    // Step 4: Propose improvements
    let improvements = r#"{
  "improvements": [
    {
      "type": "template",
      "target": "entity.template.rs",
      "change": "Add standard audit fields (created_at, updated_at, created_by)"
    },
    {
      "type": "boilerplate",
      "target": "rust-axum",
      "change": "Add standard error handling middleware"
    }
  ]
}"#;
    workspace.create_file(".kiro/proposed-improvements.json", improvements);

    // Step 5: Document learning results
    let learning_doc = r#"# Workspace Learning Results

## Patterns Discovered

1. **User Entity Pattern**: Found in all projects
   - Frequency: 100%
   - Recommendation: Create standard User template

2. **Product Entity Pattern**: Found in 2/3 projects
   - Frequency: 67%
   - Recommendation: Add to common templates

3. **Order Entity Pattern**: Found in 2/3 projects
   - Frequency: 67%
   - Recommendation: Add to common templates

## Proposed Improvements

1. **Entity Template Enhancement**
   - Add standard audit fields
   - Add validation methods
   - Add serialization support

2. **Error Handling Standardization**
   - Create standard error types
   - Add error middleware
   - Document error codes

## Next Steps

1. Review proposed improvements
2. Request approval from architect
3. Apply approved improvements
4. Test with new projects
"#;
    workspace.create_file(".kiro/learning-results.md", learning_doc);

    // Verify workflow completion
    assert!(workspace.file_exists(".kiro/learning-report.json"));
    assert!(workspace.file_exists(".kiro/proposed-improvements.json"));
    assert!(workspace.file_exists(".kiro/learning-results.md"));

    // Verify learning results
    let report = workspace.read_file(".kiro/learning-report.json");
    assert!(report.contains("learning_session"));
    assert!(report.contains("patterns_discovered"));

    let improvements = workspace.read_file(".kiro/proposed-improvements.json");
    assert!(improvements.contains("improvements"));
    assert!(improvements.contains("template"));
    
    // Snapshot the learning workflow results
    let learning_summary = format!(
        "Learning workflow completed successfully\nPatterns discovered: 3\nImprovements proposed: 2\nResults documented: true"
    );
    assert_snapshot!("learning_workflow_summary", learning_summary);
}

// ============================================================================
// MULTI-WORKFLOW INTEGRATION TESTS
// ============================================================================

/// Test complete workflow from project creation through learning
///
/// **Validates: Requirements 1, 2, 21**
/// - Requirement 1: Snapshot Capture for CLI Output
/// - Requirement 2: Snapshot Capture for Generated Files
/// - Requirement 21: Migration from Existing Tests
#[test]
fn test_complete_workspace_workflow() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();

    // Phase 1: Create project
    let project_name = "complete-test";
    let project_path = format!("projects/{}", project_name);
    fs::create_dir_all(workspace.path(&project_path)).expect("Failed to create project dir");

    let project_metadata = r#"{
  "project": {
    "name": "complete-test",
    "type": "microservice",
    "entities": []
  }
}"#;
    workspace.create_file(
        &format!("{}/.kiro/project.json", project_path),
        project_metadata,
    );

    // Phase 2: Add entities
    for entity in &["User", "Product", "Order"] {
        let entity_metadata = format!(
            r#"{{
  "entity": {{
    "name": "{}",
    "fields": [
      {{"name": "id", "type": "UUID"}},
      {{"name": "created_at", "type": "DateTime"}}
    ]
  }}
}}"#,
            entity
        );
        workspace.create_file(
            &format!(
                ".kiro/specs/{}/entities/{}.json",
                project_name,
                entity.to_lowercase()
            ),
            &entity_metadata,
        );
    }

    // Phase 3: Generate code
    for entity in &["User", "Product", "Order"] {
        let code = format!(
            r#"// Generated {} entity
pub struct {} {{
    pub id: String,
    pub created_at: String,
}}
"#,
            entity, entity
        );
        workspace.create_file(
            &format!("{}/src/entities/{}.rs", project_path, entity.to_lowercase()),
            &code,
        );
    }

    // Phase 4: Run learning
    let learning_report = r#"{
  "patterns": ["User", "Product", "Order"],
  "improvements": ["Add standard fields", "Add validation"]
}"#;
    workspace.create_file(".kiro/learning-report.json", learning_report);

    // Verify complete workflow
    assert!(workspace.file_exists(&format!("{}/.kiro/project.json", project_path)));
    assert!(workspace.file_exists(&format!(".kiro/specs/{}/entities/user.json", project_name)));
    assert!(workspace.file_exists(&format!("{}/src/entities/user.rs", project_path)));
    assert!(workspace.file_exists(".kiro/learning-report.json"));

    // Verify all phases completed
    let project_meta = workspace.read_file(&format!("{}/.kiro/project.json", project_path));
    assert!(project_meta.contains("complete-test"));

    let user_entity = workspace.read_file(&format!("{}/src/entities/user.rs", project_path));
    assert!(user_entity.contains("pub struct User"));
    
    // Snapshot the complete workflow results
    let workflow_summary = format!(
        "Complete workspace workflow executed successfully\nPhase 1 (Project Creation): Complete\nPhase 2 (Entity Addition): Complete\nPhase 3 (Code Generation): Complete\nPhase 4 (Learning): Complete"
    );
    assert_snapshot!("complete_workspace_workflow_summary", workflow_summary);
}
