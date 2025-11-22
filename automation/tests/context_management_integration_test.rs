use serde_json::json;
use std::fs;
use tempfile::TempDir;
use workspace_tools::workflow::context::WorkflowContext as ContextWorkflowContext;
use workspace_tools::workflow::context::ContextApplier;
use workspace_tools::workflow::context::ContextLoader;
use workspace_tools::workflow::context::ContextType;
use workspace_tools::workflow::context::ContextValidator;
use workspace_tools::workflow::context_applier::DefaultContextApplier;
use workspace_tools::workflow::context_validator::DefaultContextValidator;
use workspace_tools::workflow::context_loader::FileSystemContextLoader;

/// Test context loading from filesystem
#[test]
fn test_context_loading_from_filesystem() {
    let temp_dir = TempDir::new().unwrap();

    // Create context directory structure
    let business_dir = temp_dir
        .path()
        .join(".kiro/specs/project-1/context/business");
    fs::create_dir_all(&business_dir).unwrap();

    // Create a business context file
    let requirements_file = business_dir.join("requirements.md");
    fs::write(
        &requirements_file,
        "# Business Requirements\n\nUser authentication is required",
    )
    .unwrap();

    // Load context
    let loader = FileSystemContextLoader::new(temp_dir.path().to_path_buf());
    let items = loader
        .load_context("project-1", &ContextType::Business)
        .unwrap();

    // Verify
    assert_eq!(items.len(), 1);
    assert!(items[0].content.contains("Business Requirements"));
}

/// Test loading all context types
#[test]
fn test_load_all_context_types() {
    let temp_dir = TempDir::new().unwrap();

    // Create multiple context types
    let business_dir = temp_dir
        .path()
        .join(".kiro/specs/project-1/context/business");
    let domain_dir = temp_dir.path().join(".kiro/specs/project-1/context/domain");
    let technical_dir = temp_dir
        .path()
        .join(".kiro/specs/project-1/context/technical");

    fs::create_dir_all(&business_dir).unwrap();
    fs::create_dir_all(&domain_dir).unwrap();
    fs::create_dir_all(&technical_dir).unwrap();

    fs::write(
        business_dir.join("requirements.md"),
        "Business requirements",
    )
    .unwrap();
    fs::write(domain_dir.join("glossary.md"), "Domain glossary").unwrap();
    fs::write(
        technical_dir.join("constraints.md"),
        "Technical constraints",
    )
    .unwrap();

    // Load all context
    let loader = FileSystemContextLoader::new(temp_dir.path().to_path_buf());
    let all_context = loader.load_all_context("project-1").unwrap();

    // Verify
    assert_eq!(all_context.len(), 3);
    assert!(all_context.contains_key(&ContextType::Business));
    assert!(all_context.contains_key(&ContextType::Domain));
    assert!(all_context.contains_key(&ContextType::Technical));
}

/// Test context validation
#[test]
fn test_context_validation() {
    let temp_dir = TempDir::new().unwrap();

    // Create context
    let business_dir = temp_dir
        .path()
        .join(".kiro/specs/project-1/context/business");
    fs::create_dir_all(&business_dir).unwrap();
    fs::write(
        business_dir.join("requirements.md"),
        "Business requirements",
    )
    .unwrap();

    // Load and validate
    let loader = FileSystemContextLoader::new(temp_dir.path().to_path_buf());
    let items = loader
        .load_context("project-1", &ContextType::Business)
        .unwrap();

    let validator = DefaultContextValidator::default();
    let result = validator.validate(&items);

    // Verify
    assert!(result.is_valid);
    assert!(result.completeness_score > 0.0);
}

/// Test context validation with empty content
#[test]
fn test_context_validation_empty_content() {
    let temp_dir = TempDir::new().unwrap();

    // Create empty context file
    let business_dir = temp_dir
        .path()
        .join(".kiro/specs/project-1/context/business");
    fs::create_dir_all(&business_dir).unwrap();
    fs::write(business_dir.join("empty.md"), "").unwrap();

    // Load and validate
    let loader = FileSystemContextLoader::new(temp_dir.path().to_path_buf());
    let items = loader
        .load_context("project-1", &ContextType::Business)
        .unwrap();

    let validator = DefaultContextValidator::default();
    let result = validator.validate(&items);

    // Verify - should be invalid due to empty content
    assert!(!result.is_valid);
    assert!(!result.errors.is_empty());
}

/// Test context validation with sensitive data
#[test]
fn test_context_validation_sensitive_data() {
    let temp_dir = TempDir::new().unwrap();

    // Create context with sensitive data
    let compliance_dir = temp_dir
        .path()
        .join(".kiro/specs/project-1/context/compliance");
    fs::create_dir_all(&compliance_dir).unwrap();
    fs::write(
        compliance_dir.join("security.md"),
        "Database password: secret123",
    )
    .unwrap();

    // Load and validate
    let loader = FileSystemContextLoader::new(temp_dir.path().to_path_buf());
    let items = loader
        .load_context("project-1", &ContextType::Compliance)
        .unwrap();

    let validator = DefaultContextValidator::default();
    let result = validator.validate(&items);

    // Verify - should have compliance errors
    assert!(!result.errors.is_empty());
    assert!(result.errors.iter().any(|e| e.contains("sensitive")));
}

/// Test context application to workflow
#[test]
fn test_context_application_to_workflow() {
    let temp_dir = TempDir::new().unwrap();

    // Create context
    let business_dir = temp_dir
        .path()
        .join(".kiro/specs/project-1/context/business");
    fs::create_dir_all(&business_dir).unwrap();
    fs::write(
        business_dir.join("requirements.md"),
        "Business requirements",
    )
    .unwrap();

    // Load context
    let loader = FileSystemContextLoader::new(temp_dir.path().to_path_buf());
    let all_context = loader.load_all_context("project-1").unwrap();

    // Create workflow context
    let mut workflow_context =
        ContextWorkflowContext::new("project-1".to_string(), "analysis".to_string());
    for (context_type, items) in all_context {
        for item in items {
            workflow_context.add_item(context_type.clone(), item);
        }
    }

    // Apply to workflow state
    let applier = DefaultContextApplier::new();
    let mut workflow_state = json!({});
    applier
        .apply_to_workflow(&workflow_context, &mut workflow_state)
        .unwrap();

    // Verify
    assert!(workflow_state.get("context").is_some());
}

/// Test context application to generation
#[test]
fn test_context_application_to_generation() {
    let temp_dir = TempDir::new().unwrap();

    // Create technical context
    let technical_dir = temp_dir
        .path()
        .join(".kiro/specs/project-1/context/technical");
    fs::create_dir_all(&technical_dir).unwrap();
    fs::write(
        technical_dir.join("constraints.md"),
        "performance: high\nsecurity: strict",
    )
    .unwrap();

    // Load context
    let loader = FileSystemContextLoader::new(temp_dir.path().to_path_buf());
    let all_context = loader.load_all_context("project-1").unwrap();

    // Create workflow context
    let mut workflow_context =
        ContextWorkflowContext::new("project-1".to_string(), "generation".to_string());
    for (context_type, items) in all_context {
        for item in items {
            workflow_context.add_item(context_type.clone(), item);
        }
    }

    // Apply to generation config
    let applier = DefaultContextApplier::new();
    let mut generation_config = json!({});
    applier
        .apply_to_generation(&workflow_context, &mut generation_config)
        .unwrap();

    // Verify
    assert!(generation_config.get("context_constraints").is_some());
}

/// Test context constraint application
#[test]
fn test_context_constraint_application() {
    let temp_dir = TempDir::new().unwrap();

    // Create technical context
    let technical_dir = temp_dir
        .path()
        .join(".kiro/specs/project-1/context/technical");
    fs::create_dir_all(&technical_dir).unwrap();
    fs::write(
        technical_dir.join("constraints.md"),
        "performance: high\nsecurity: strict",
    )
    .unwrap();

    // Load context
    let loader = FileSystemContextLoader::new(temp_dir.path().to_path_buf());
    let all_context = loader.load_all_context("project-1").unwrap();

    // Create workflow context
    let mut workflow_context =
        ContextWorkflowContext::new("project-1".to_string(), "generation".to_string());
    for (context_type, items) in all_context {
        for item in items {
            workflow_context.add_item(context_type.clone(), item);
        }
    }

    // Apply constraints
    let applier = DefaultContextApplier::new();
    let mut constraints = Vec::new();
    applier
        .apply_constraints(&workflow_context, &mut constraints)
        .unwrap();

    // Verify
    assert!(!constraints.is_empty());
    assert!(constraints.iter().any(|c: &String| c.contains("performance")));
}

/// Test context workflow integration
#[test]
fn test_context_workflow_integration() {
    let temp_dir = TempDir::new().unwrap();

    // Create context
    let business_dir = temp_dir
        .path()
        .join(".kiro/specs/project-1/context/business");
    fs::create_dir_all(&business_dir).unwrap();
    fs::write(
        business_dir.join("requirements.md"),
        "Business requirements",
    )
    .unwrap();

    // Load context
    let loader = FileSystemContextLoader::new(temp_dir.path().to_path_buf());
    let all_context = loader.load_all_context("project-1").unwrap();

    // Create workflow context
    let mut workflow_context =
        ContextWorkflowContext::new("project-1".to_string(), "analysis".to_string());
    for (context_type, items) in all_context {
        for item in items {
            workflow_context.add_item(context_type.clone(), item);
        }
    }

    // Verify workflow context
    assert_eq!(workflow_context.project_id, "project-1");
    assert_eq!(workflow_context.phase, "analysis");
    assert!(!workflow_context.get_all_items().is_empty());
}

/// Test context completeness score
#[test]
fn test_context_completeness_score() {
    let temp_dir = TempDir::new().unwrap();

    // Create multiple context types
    let business_dir = temp_dir
        .path()
        .join(".kiro/specs/project-1/context/business");
    let domain_dir = temp_dir.path().join(".kiro/specs/project-1/context/domain");
    let technical_dir = temp_dir
        .path()
        .join(".kiro/specs/project-1/context/technical");

    fs::create_dir_all(&business_dir).unwrap();
    fs::create_dir_all(&domain_dir).unwrap();
    fs::create_dir_all(&technical_dir).unwrap();

    fs::write(
        business_dir.join("requirements.md"),
        "Business requirements",
    )
    .unwrap();
    fs::write(domain_dir.join("glossary.md"), "Domain glossary").unwrap();
    fs::write(
        technical_dir.join("constraints.md"),
        "Technical constraints",
    )
    .unwrap();

    // Load all context
    let loader = FileSystemContextLoader::new(temp_dir.path().to_path_buf());
    let all_context = loader.load_all_context("project-1").unwrap();

    // Collect all items
    let mut all_items = Vec::new();
    for (_, items) in all_context {
        all_items.extend(items);
    }

    // Validate completeness
    let validator = DefaultContextValidator::default();
    let completeness = validator.validate_completeness(&all_items);

    // Verify - should have high completeness score with all context types
    assert!(completeness > 0.5);
}
