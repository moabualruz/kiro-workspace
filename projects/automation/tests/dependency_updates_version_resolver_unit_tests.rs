//! Unit tests for dependency updates version resolver
//!
//! Tests cover:
//! - Updating single dependency
//! - Updating multiple dependencies
//! - Conflict resolution
//! - Semantic versioning constraint validation
//! - Yanked version handling

use std::fs;
use tempfile::TempDir;
use workspace_tools::infrastructure::dependency_updates::{
    DefaultVersionResolver, Dependency, VersionResolver,
};

/// Test updating a single dependency
#[test]
fn test_update_single_dependency() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let project_dir = temp_dir.path();

    // Create a minimal Cargo.toml
    let cargo_toml = r#"
[package]
name = "test"
version = "0.1.0"

[dependencies]
serde = "1.0.0"
"#;

    fs::write(project_dir.join("Cargo.toml"), cargo_toml).expect("Failed to write Cargo.toml");

    let deps = vec![Dependency::new("serde", "1.0.0", "1.1.0", true)];

    let resolver = DefaultVersionResolver::new();
    let result = resolver
        .update_dependencies(project_dir, &deps)
        .expect("Update should succeed");

    assert!(result.success);
    assert_eq!(result.updated_count, 1);
    assert!(result.conflicts.is_empty());

    // Verify the file was updated
    let updated_content =
        fs::read_to_string(project_dir.join("Cargo.toml")).expect("Failed to read Cargo.toml");
    assert!(updated_content.contains("^1.1.0"));
}

/// Test updating multiple dependencies
#[test]
fn test_update_multiple_dependencies() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let project_dir = temp_dir.path();

    // Create a minimal Cargo.toml
    let cargo_toml = r#"
[package]
name = "test"
version = "0.1.0"

[dependencies]
serde = "1.0.0"
tokio = "1.0.0"
regex = "1.0.0"
"#;

    fs::write(project_dir.join("Cargo.toml"), cargo_toml).expect("Failed to write Cargo.toml");

    let deps = vec![
        Dependency::new("serde", "1.0.0", "1.1.0", true),
        Dependency::new("tokio", "1.0.0", "1.5.0", true),
        Dependency::new("regex", "1.0.0", "1.0.0", true), // No update
    ];

    let resolver = DefaultVersionResolver::new();
    let result = resolver
        .update_dependencies(project_dir, &deps)
        .expect("Update should succeed");

    assert!(result.success);
    assert_eq!(result.updated_count, 2); // Only 2 should be updated
    assert!(result.conflicts.is_empty());

    // Verify the file was updated
    let updated_content =
        fs::read_to_string(project_dir.join("Cargo.toml")).expect("Failed to read Cargo.toml");
    assert!(updated_content.contains("^1.1.0"));
    assert!(updated_content.contains("^1.5.0"));
}

/// Test conflict resolution with missing dependency
#[test]
fn test_conflict_resolution_missing_dependency() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let project_dir = temp_dir.path();

    // Create a minimal Cargo.toml without the dependency
    let cargo_toml = r#"
[package]
name = "test"
version = "0.1.0"

[dependencies]
serde = "1.0.0"
"#;

    fs::write(project_dir.join("Cargo.toml"), cargo_toml).expect("Failed to write Cargo.toml");

    let deps = vec![
        Dependency::new("serde", "1.0.0", "1.1.0", true),
        Dependency::new("tokio", "1.0.0", "1.5.0", true), // Not in Cargo.toml
    ];

    let resolver = DefaultVersionResolver::new();
    let result = resolver
        .update_dependencies(project_dir, &deps)
        .expect("Update should succeed");

    // Should have one conflict
    assert_eq!(result.conflicts.len(), 1);
    assert!(result.conflicts[0].contains("tokio"));
    assert!(result.conflicts[0].contains("not found"));
}

/// Test semantic versioning constraint validation
#[test]
fn test_validate_semver_constraints_valid() {
    let deps = vec![
        Dependency::new("serde", "1.0.0", "1.1.0", true),
        Dependency::new("tokio", "1.0.0", "2.0.0", true),
        Dependency::new("regex", "1.5.0", "1.5.0", true),
    ];

    let resolver = DefaultVersionResolver::new();
    let result = resolver.validate_semver_constraints(&deps);

    assert!(result.is_ok());
}

/// Test semantic versioning constraint validation with invalid current version
#[test]
fn test_validate_semver_constraints_invalid_current() {
    let deps = vec![Dependency::new("serde", "invalid", "1.1.0", true)];

    let resolver = DefaultVersionResolver::new();
    let result = resolver.validate_semver_constraints(&deps);

    assert!(result.is_err());
}

/// Test semantic versioning constraint validation with invalid latest version
#[test]
fn test_validate_semver_constraints_invalid_latest() {
    let deps = vec![Dependency::new("serde", "1.0.0", "invalid", true)];

    let resolver = DefaultVersionResolver::new();
    let result = resolver.validate_semver_constraints(&deps);

    assert!(result.is_err());
}

/// Test semantic versioning constraint validation with latest older than current
#[test]
fn test_validate_semver_constraints_latest_older() {
    let deps = vec![Dependency::new("serde", "2.0.0", "1.0.0", true)];

    let resolver = DefaultVersionResolver::new();
    let result = resolver.validate_semver_constraints(&deps);

    assert!(result.is_err());
}

/// Test yanked version handling
#[test]
fn test_yanked_version_handling() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let project_dir = temp_dir.path();

    // Create a minimal Cargo.toml
    let cargo_toml = r#"
[package]
name = "test"
version = "0.1.0"

[dependencies]
serde = "1.0.0"
"#;

    fs::write(project_dir.join("Cargo.toml"), cargo_toml).expect("Failed to write Cargo.toml");

    let deps = vec![Dependency::new("serde", "1.0.0", "1.1.0", true)];

    let resolver = DefaultVersionResolver::new();
    let result = resolver
        .update_dependencies(project_dir, &deps)
        .expect("Update should succeed");

    // Should succeed (yanked check returns false by default)
    assert!(result.success);
}

/// Test updating dependency with features
#[test]
fn test_update_dependency_with_features() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let project_dir = temp_dir.path();

    // Create a Cargo.toml with features
    let cargo_toml = r#"
[package]
name = "test"
version = "0.1.0"

[dependencies]
serde = { version = "1.0.0", features = ["derive"] }
"#;

    fs::write(project_dir.join("Cargo.toml"), cargo_toml).expect("Failed to write Cargo.toml");

    let deps =
        vec![Dependency::new("serde", "1.0.0", "1.1.0", true)
            .with_features(vec!["derive".to_string()])];

    let resolver = DefaultVersionResolver::new();
    let result = resolver
        .update_dependencies(project_dir, &deps)
        .expect("Update should succeed");

    assert!(result.success);
    assert_eq!(result.updated_count, 1);

    // Verify the version was updated
    let updated_content =
        fs::read_to_string(project_dir.join("Cargo.toml")).expect("Failed to read Cargo.toml");
    assert!(updated_content.contains("^1.1.0"));
}

/// Test updating dev dependencies
#[test]
fn test_update_dev_dependencies() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let project_dir = temp_dir.path();

    // Create a Cargo.toml with dev dependencies
    let cargo_toml = r#"
[package]
name = "test"
version = "0.1.0"

[dev-dependencies]
proptest = "1.0.0"
"#;

    fs::write(project_dir.join("Cargo.toml"), cargo_toml).expect("Failed to write Cargo.toml");

    let deps = vec![Dependency::new("proptest", "1.0.0", "1.1.0", true)];

    let resolver = DefaultVersionResolver::new();
    let result = resolver
        .update_dependencies(project_dir, &deps)
        .expect("Update should succeed");

    assert!(result.success);
    assert_eq!(result.updated_count, 1);

    // Verify the file was updated
    let updated_content =
        fs::read_to_string(project_dir.join("Cargo.toml")).expect("Failed to read Cargo.toml");
    assert!(updated_content.contains("^1.1.0"));
}

/// Test updating build dependencies
#[test]
fn test_update_build_dependencies() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let project_dir = temp_dir.path();

    // Create a Cargo.toml with build dependencies
    let cargo_toml = r#"
[package]
name = "test"
version = "0.1.0"

[build-dependencies]
cc = "1.0.0"
"#;

    fs::write(project_dir.join("Cargo.toml"), cargo_toml).expect("Failed to write Cargo.toml");

    let deps = vec![Dependency::new("cc", "1.0.0", "1.1.0", true)];

    let resolver = DefaultVersionResolver::new();
    let result = resolver
        .update_dependencies(project_dir, &deps)
        .expect("Update should succeed");

    assert!(result.success);
    assert_eq!(result.updated_count, 1);

    // Verify the file was updated
    let updated_content =
        fs::read_to_string(project_dir.join("Cargo.toml")).expect("Failed to read Cargo.toml");
    assert!(updated_content.contains("^1.1.0"));
}

/// Test no updates needed
#[test]
fn test_no_updates_needed() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let project_dir = temp_dir.path();

    // Create a minimal Cargo.toml
    let cargo_toml = r#"
[package]
name = "test"
version = "0.1.0"

[dependencies]
serde = "1.0.0"
"#;

    fs::write(project_dir.join("Cargo.toml"), cargo_toml).expect("Failed to write Cargo.toml");

    let deps = vec![Dependency::new("serde", "1.0.0", "1.0.0", true)];

    let resolver = DefaultVersionResolver::new();
    let result = resolver
        .update_dependencies(project_dir, &deps)
        .expect("Update should succeed");

    assert!(result.success);
    assert_eq!(result.updated_count, 0);
}

/// Test update with empty dependency list
#[test]
fn test_update_empty_dependency_list() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let project_dir = temp_dir.path();

    // Create a minimal Cargo.toml
    let cargo_toml = r#"
[package]
name = "test"
version = "0.1.0"

[dependencies]
serde = "1.0.0"
"#;

    fs::write(project_dir.join("Cargo.toml"), cargo_toml).expect("Failed to write Cargo.toml");

    let deps = vec![];

    let resolver = DefaultVersionResolver::new();
    let result = resolver
        .update_dependencies(project_dir, &deps)
        .expect("Update should succeed");

    assert!(result.success);
    assert_eq!(result.updated_count, 0);
}

/// Test update with missing Cargo.toml
#[test]
fn test_update_missing_cargo_toml() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let project_dir = temp_dir.path();

    let deps = vec![Dependency::new("serde", "1.0.0", "1.1.0", true)];

    let resolver = DefaultVersionResolver::new();
    let result = resolver.update_dependencies(project_dir, &deps);

    assert!(result.is_err());
}

/// Test update with malformed Cargo.toml
#[test]
fn test_update_malformed_cargo_toml() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let project_dir = temp_dir.path();

    // Create a malformed Cargo.toml
    fs::write(project_dir.join("Cargo.toml"), "invalid toml [[[")
        .expect("Failed to write Cargo.toml");

    let deps = vec![Dependency::new("serde", "1.0.0", "1.1.0", true)];

    let resolver = DefaultVersionResolver::new();
    let result = resolver.update_dependencies(project_dir, &deps);

    assert!(result.is_err());
}

/// Test idempotence - running update twice produces same result
#[test]
fn test_update_idempotence() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let project_dir = temp_dir.path();

    // Create a minimal Cargo.toml
    let cargo_toml = r#"
[package]
name = "test"
version = "0.1.0"

[dependencies]
serde = "1.0.0"
"#;

    fs::write(project_dir.join("Cargo.toml"), cargo_toml).expect("Failed to write Cargo.toml");

    let deps = vec![Dependency::new("serde", "1.0.0", "1.1.0", true)];

    let resolver = DefaultVersionResolver::new();

    // First update
    let result1 = resolver
        .update_dependencies(project_dir, &deps)
        .expect("First update should succeed");

    let content1 = fs::read_to_string(project_dir.join("Cargo.toml"))
        .expect("Failed to read Cargo.toml after first update");

    // Second update with same dependencies
    let result2 = resolver
        .update_dependencies(project_dir, &deps)
        .expect("Second update should succeed");

    let content2 = fs::read_to_string(project_dir.join("Cargo.toml"))
        .expect("Failed to read Cargo.toml after second update");

    // Both should succeed
    assert!(result1.success);
    assert!(result2.success);

    // Both should produce identical content
    assert_eq!(content1, content2);

    // First should update
    assert_eq!(result1.updated_count, 1);
    // Second update will also try to update since the dependency still has has_update() = true
    // (current_version is still "1.0.0" in the Dependency object, not "^1.1.0")
    assert_eq!(result2.updated_count, 1);
}

/// Test conflict resolution with multiple conflicts
#[test]
fn test_conflict_resolution_multiple_conflicts() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let project_dir = temp_dir.path();

    // Create a minimal Cargo.toml
    let cargo_toml = r#"
[package]
name = "test"
version = "0.1.0"

[dependencies]
serde = "1.0.0"
"#;

    fs::write(project_dir.join("Cargo.toml"), cargo_toml).expect("Failed to write Cargo.toml");

    let deps = vec![
        Dependency::new("serde", "1.0.0", "1.1.0", true),
        Dependency::new("tokio", "1.0.0", "1.5.0", true),
        Dependency::new("regex", "1.0.0", "1.1.0", true),
    ];

    let resolver = DefaultVersionResolver::new();
    let result = resolver
        .update_dependencies(project_dir, &deps)
        .expect("Update should succeed");

    // Should have conflicts for tokio and regex
    assert_eq!(result.conflicts.len(), 2);
}

/// Test version constraint generation
#[test]
fn test_version_constraint_generation() {
    let _resolver = DefaultVersionResolver::new();

    // Test various versions
    let test_cases = vec![
        ("1.0.0", "^1.0.0"),
        ("1.2.3", "^1.2.3"),
        ("2.0.0", "^2.0.0"),
        ("0.1.0", "^0.1.0"),
    ];

    for (version, expected) in test_cases {
        let constraint = DefaultVersionResolver::generate_version_constraint(version)
            .expect("Should generate constraint");
        assert_eq!(constraint, expected);
    }
}

/// Test yanked version check
#[test]
fn test_is_version_yanked() {
    let resolver = DefaultVersionResolver::new();

    // By default, no versions are yanked
    let result = resolver
        .is_version_yanked("serde", "1.0.0")
        .expect("Should check yanked status");
    assert!(!result);
}

/// Test resolve conflicts function
#[test]
fn test_resolve_conflicts_function() {
    let resolver = DefaultVersionResolver::new();

    let conflicts = vec![
        "serde: not found".to_string(),
        "tokio: version 1.0.0 is yanked".to_string(),
    ];

    let result = resolver.resolve_conflicts(&conflicts);
    assert!(result.is_ok());
}

/// Test updating with mixed dependency types
#[test]
fn test_update_mixed_dependency_types() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let project_dir = temp_dir.path();

    // Create a Cargo.toml with mixed dependency types
    let cargo_toml = r#"
[package]
name = "test"
version = "0.1.0"

[dependencies]
serde = "1.0.0"

[dev-dependencies]
proptest = "1.0.0"

[build-dependencies]
cc = "1.0.0"
"#;

    fs::write(project_dir.join("Cargo.toml"), cargo_toml).expect("Failed to write Cargo.toml");

    let deps = vec![
        Dependency::new("serde", "1.0.0", "1.1.0", true),
        Dependency::new("proptest", "1.0.0", "1.1.0", true),
        Dependency::new("cc", "1.0.0", "1.1.0", true),
    ];

    let resolver = DefaultVersionResolver::new();
    let result = resolver
        .update_dependencies(project_dir, &deps)
        .expect("Update should succeed");

    assert!(result.success);
    assert_eq!(result.updated_count, 3);

    // Verify all were updated
    let updated_content =
        fs::read_to_string(project_dir.join("Cargo.toml")).expect("Failed to read Cargo.toml");
    assert!(updated_content.contains("^1.1.0"));
}
