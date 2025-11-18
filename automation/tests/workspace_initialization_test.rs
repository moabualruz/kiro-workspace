//! Integration tests for workspace initialization
//!
//! Tests the complete workspace initialization workflow including directory
//! structure creation, metadata initialization, and governance document generation.

use std::path::PathBuf;
use tempfile::TempDir;
use workspace_tools::core::prelude::*;
use workspace_tools::storage::{FileSystem, LocalFileSystem};

#[tokio::test]
async fn test_personal_workspace_initialization() {
    let temp_dir = TempDir::new().unwrap();
    let root_dir = temp_dir.path().to_path_buf();

    let config =
        InitializationConfig::new("test-personal", WorkspaceType::Personal, root_dir.clone());
    let initializer = WorkspaceInitializer::new(config).unwrap();
    let fs = LocalFileSystem;

    let result = initializer.initialize(&fs).await.unwrap();

    assert!(result.is_new);
    assert_eq!(result.identity.workspace_type, WorkspaceType::Personal);
    assert_eq!(result.identity.name, "test-personal");
    assert_eq!(result.version, "1.0.0");
    assert!(!result.directories_created.is_empty());
    assert!(!result.files_created.is_empty());
}

#[tokio::test]
async fn test_commercial_workspace_initialization() {
    let temp_dir = TempDir::new().unwrap();
    let root_dir = temp_dir.path().to_path_buf();

    let config = InitializationConfig::new(
        "test-commercial",
        WorkspaceType::Commercial,
        root_dir.clone(),
    )
    .with_organization("acme-corp");
    let initializer = WorkspaceInitializer::new(config).unwrap();
    let fs = LocalFileSystem;

    let result = initializer.initialize(&fs).await.unwrap();

    assert!(result.is_new);
    assert_eq!(result.identity.workspace_type, WorkspaceType::Commercial);
    assert_eq!(result.identity.organization, Some("acme-corp".to_string()));
}

#[tokio::test]
async fn test_open_source_workspace_initialization() {
    let temp_dir = TempDir::new().unwrap();
    let root_dir = temp_dir.path().to_path_buf();

    let config = InitializationConfig::new("test-oss", WorkspaceType::OpenSource, root_dir.clone())
        .with_community("apache");
    let initializer = WorkspaceInitializer::new(config).unwrap();
    let fs = LocalFileSystem;

    let result = initializer.initialize(&fs).await.unwrap();

    assert!(result.is_new);
    assert_eq!(result.identity.workspace_type, WorkspaceType::OpenSource);
    assert_eq!(result.identity.community, Some("apache".to_string()));
}

#[tokio::test]
async fn test_directory_structure_created() {
    let temp_dir = TempDir::new().unwrap();
    let root_dir = temp_dir.path().to_path_buf();

    let config = InitializationConfig::new("test-dirs", WorkspaceType::Personal, root_dir.clone());
    let initializer = WorkspaceInitializer::new(config).unwrap();
    let fs = LocalFileSystem;

    let _result = initializer.initialize(&fs).await.unwrap();

    // Verify directories exist
    let required_dirs = vec![
        "projects",
        "shared",
        "boilerplates",
        "templates",
        "knowledge-base",
        "best-practices",
        "operations",
        "checklists",
        "style-guides",
        ".kiro",
        ".kiro/specs",
        ".kiro/steering",
        ".kiro/settings",
    ];

    for dir in required_dirs {
        let path = root_dir.join(dir);
        assert!(
            fs.exists(&path).await.unwrap(),
            "Directory {} should exist",
            dir
        );
    }
}

#[tokio::test]
async fn test_metadata_files_created() {
    let temp_dir = TempDir::new().unwrap();
    let root_dir = temp_dir.path().to_path_buf();

    let config =
        InitializationConfig::new("test-metadata", WorkspaceType::Personal, root_dir.clone());
    let initializer = WorkspaceInitializer::new(config).unwrap();
    let fs = LocalFileSystem;

    let _result = initializer.initialize(&fs).await.unwrap();

    // Verify metadata files exist
    let metadata_files = vec![
        ".kiro/settings/workspace.yaml",
        ".kiro/settings/compatibility-matrix.yaml",
        ".kiro/settings/namespace-registry.yaml",
    ];

    for file in metadata_files {
        let path = root_dir.join(file);
        assert!(
            fs.exists(&path).await.unwrap(),
            "File {} should exist",
            file
        );
    }
}

#[tokio::test]
async fn test_governance_documents_created() {
    let temp_dir = TempDir::new().unwrap();
    let root_dir = temp_dir.path().to_path_buf();

    let config =
        InitializationConfig::new("test-governance", WorkspaceType::Personal, root_dir.clone());
    let initializer = WorkspaceInitializer::new(config).unwrap();
    let fs = LocalFileSystem;

    let _result = initializer.initialize(&fs).await.unwrap();

    // Verify governance documents exist
    let governance_files = vec!["GOVERNANCE.md", "CONTRIBUTING.md", "CONFLICT-RESOLUTION.md"];

    for file in governance_files {
        let path = root_dir.join(file);
        assert!(
            fs.exists(&path).await.unwrap(),
            "File {} should exist",
            file
        );
    }
}

#[tokio::test]
async fn test_workspace_metadata_content() {
    let temp_dir = TempDir::new().unwrap();
    let root_dir = temp_dir.path().to_path_buf();

    let config =
        InitializationConfig::new("test-content", WorkspaceType::Personal, root_dir.clone());
    let initializer = WorkspaceInitializer::new(config).unwrap();
    let fs = LocalFileSystem;

    let _result = initializer.initialize(&fs).await.unwrap();

    // Read and verify workspace.yaml content
    let workspace_file = root_dir.join(".kiro/settings/workspace.yaml");
    let bytes = fs.read(&workspace_file).await.unwrap();
    let content = String::from_utf8(bytes).unwrap();

    assert!(content.contains("workspace:"));
    assert!(content.contains("identity:"));
    assert!(content.contains("version:"));
    assert!(content.contains("namespace:"));
}

#[tokio::test]
async fn test_governance_document_content_personal() {
    let temp_dir = TempDir::new().unwrap();
    let root_dir = temp_dir.path().to_path_buf();

    let config = InitializationConfig::new(
        "test-gov-personal",
        WorkspaceType::Personal,
        root_dir.clone(),
    );
    let initializer = WorkspaceInitializer::new(config).unwrap();
    let fs = LocalFileSystem;

    let _result = initializer.initialize(&fs).await.unwrap();

    // Read and verify GOVERNANCE.md content
    let governance_file = root_dir.join("GOVERNANCE.md");
    let bytes = fs.read(&governance_file).await.unwrap();
    let content = String::from_utf8(bytes).unwrap();

    assert!(content.contains("Governance"));
    assert!(content.contains("personal"));
}

#[tokio::test]
async fn test_governance_document_content_commercial() {
    let temp_dir = TempDir::new().unwrap();
    let root_dir = temp_dir.path().to_path_buf();

    let config = InitializationConfig::new(
        "test-gov-commercial",
        WorkspaceType::Commercial,
        root_dir.clone(),
    )
    .with_organization("test-org");
    let initializer = WorkspaceInitializer::new(config).unwrap();
    let fs = LocalFileSystem;

    let _result = initializer.initialize(&fs).await.unwrap();

    // Read and verify GOVERNANCE.md content
    let governance_file = root_dir.join("GOVERNANCE.md");
    let bytes = fs.read(&governance_file).await.unwrap();
    let content = String::from_utf8(bytes).unwrap();

    assert!(content.contains("Governance"));
    assert!(content.contains("commercial"));
    assert!(content.contains("Compliance"));
}

#[tokio::test]
async fn test_idempotent_initialization() {
    let temp_dir = TempDir::new().unwrap();
    let root_dir = temp_dir.path().to_path_buf();

    let config =
        InitializationConfig::new("test-idempotent", WorkspaceType::Personal, root_dir.clone());
    let initializer = WorkspaceInitializer::new(config).unwrap();
    let fs = LocalFileSystem;

    // First initialization
    let result1 = initializer.initialize(&fs).await.unwrap();
    assert!(result1.is_new);

    // Second initialization (should not fail)
    let result2 = initializer.initialize(&fs).await.unwrap();
    assert!(!result2.is_new);

    // Verify files still exist
    let workspace_file = root_dir.join(".kiro/settings/workspace.yaml");
    assert!(fs.exists(&workspace_file).await.unwrap());
}

#[tokio::test]
async fn test_initialization_config_validation_personal() {
    let config = InitializationConfig::new("test", WorkspaceType::Personal, "/tmp");
    assert!(config.validate().is_ok());
}

#[tokio::test]
async fn test_initialization_config_validation_commercial_missing_org() {
    let config = InitializationConfig::new("test", WorkspaceType::Commercial, "/tmp");
    assert!(config.validate().is_err());
}

#[tokio::test]
async fn test_initialization_config_validation_commercial_with_org() {
    let config = InitializationConfig::new("test", WorkspaceType::Commercial, "/tmp")
        .with_organization("org");
    assert!(config.validate().is_ok());
}

#[tokio::test]
async fn test_initialization_config_validation_opensource_missing_community() {
    let config = InitializationConfig::new("test", WorkspaceType::OpenSource, "/tmp");
    assert!(config.validate().is_err());
}

#[tokio::test]
async fn test_initialization_config_validation_opensource_with_community() {
    let config = InitializationConfig::new("test", WorkspaceType::OpenSource, "/tmp")
        .with_community("community");
    assert!(config.validate().is_ok());
}

#[tokio::test]
async fn test_workspace_identity_namespace_root() {
    let temp_dir = TempDir::new().unwrap();
    let root_dir = temp_dir.path().to_path_buf();

    let config = InitializationConfig::new("test-ns", WorkspaceType::Personal, root_dir.clone());
    let initializer = WorkspaceInitializer::new(config).unwrap();
    let identity = initializer.create_identity();

    assert_eq!(identity.namespace_root(), "personal");
}

#[tokio::test]
async fn test_workspace_identity_namespace_root_commercial() {
    let temp_dir = TempDir::new().unwrap();
    let root_dir = temp_dir.path().to_path_buf();

    let config =
        InitializationConfig::new("test-ns-com", WorkspaceType::Commercial, root_dir.clone())
            .with_organization("acme");
    let initializer = WorkspaceInitializer::new(config).unwrap();
    let identity = initializer.create_identity();

    assert_eq!(identity.namespace_root(), "com.acme");
}

#[tokio::test]
async fn test_workspace_identity_namespace_root_opensource() {
    let temp_dir = TempDir::new().unwrap();
    let root_dir = temp_dir.path().to_path_buf();

    let config =
        InitializationConfig::new("test-ns-oss", WorkspaceType::OpenSource, root_dir.clone())
            .with_community("apache");
    let initializer = WorkspaceInitializer::new(config).unwrap();
    let identity = initializer.create_identity();

    assert_eq!(identity.namespace_root(), "org.apache");
}
