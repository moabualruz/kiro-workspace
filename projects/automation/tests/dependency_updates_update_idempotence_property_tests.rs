//! Property-based tests for dependency updates update idempotence
//!
//! **Feature: f6-dependency-updates, Property 4: Update Idempotence**
//!
//! Tests that running the update process twice with the same input produces
//! identical Cargo.toml and Cargo.lock files.
//!
//! **Validates: Requirements F6-2.1, F6-2.3**

use proptest::prelude::*;
use std::fs;
use std::path::Path;
use tempfile::TempDir;
use workspace_tools::infrastructure::dependency_updates::{
    DefaultVersionResolver, Dependency, VersionResolver,
};

/// Strategy for generating valid dependency names
fn dependency_name_strategy() -> impl Strategy<Value = String> {
    r"[a-z][a-z0-9_]{0,20}".prop_map(|s| s.to_string())
}

/// Strategy for generating valid semantic versions
fn semver_strategy() -> impl Strategy<Value = String> {
    (1..10u32, 0..20u32, 0..20u32)
        .prop_map(|(major, minor, patch)| format!("{}.{}.{}", major, minor, patch))
}

/// Cargo.toml cannot hold two dependencies with the same name, so the generated set must not
/// repeat one.
fn unique_updates_strategy(
    size: std::ops::Range<usize>,
) -> impl Strategy<Value = Vec<(String, String, String)>> {
    prop::collection::vec(dependency_update_strategy(), size).prop_filter(
        "dependency names must be unique",
        |updates| {
            let mut names = std::collections::HashSet::new();
            updates
                .iter()
                .all(|(name, _, _)| names.insert(name.clone()))
        },
    )
}

/// Strategy for generating dependency updates
fn dependency_update_strategy() -> impl Strategy<Value = (String, String, String)> {
    (
        dependency_name_strategy(),
        semver_strategy(),
        semver_strategy(),
    )
        .prop_filter(
            "latest version must be >= current version",
            |(_, current, latest)| {
                let current_parts: Vec<u32> =
                    current.split('.').filter_map(|s| s.parse().ok()).collect();
                let latest_parts: Vec<u32> =
                    latest.split('.').filter_map(|s| s.parse().ok()).collect();

                if current_parts.len() != 3 || latest_parts.len() != 3 {
                    return false;
                }

                // Compare versions
                for i in 0..3 {
                    if latest_parts[i] > current_parts[i] {
                        return true;
                    } else if latest_parts[i] < current_parts[i] {
                        return false;
                    }
                }
                true
            },
        )
}

/// Creates a minimal Cargo.toml with the given dependencies
fn create_cargo_toml(project_dir: &Path, deps: &[(String, String)]) -> std::io::Result<()> {
    let mut content = String::from(
        r#"[package]
name = "test-project"
version = "0.1.0"
edition = "2021"

[dependencies]
"#,
    );

    for (name, version) in deps {
        content.push_str(&format!("{} = \"{}\"\n", name, version));
    }

    fs::write(project_dir.join("Cargo.toml"), content)
}

proptest! {
    #[test]
    fn prop_update_idempotence(
        updates in unique_updates_strategy(1..5)
    ) {
        // Create temporary directory
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let project_dir = temp_dir.path();

        // Create initial Cargo.toml with current versions
        let initial_deps: Vec<(String, String)> = updates
            .iter()
            .map(|(name, current, _)| (name.clone(), current.clone()))
            .collect();

        create_cargo_toml(project_dir, &initial_deps)
            .expect("Failed to create Cargo.toml");

        // Create Dependency objects for update
        let dependencies: Vec<Dependency> = updates
            .iter()
            .map(|(name, current, latest)| {
                Dependency::new(name.clone(), current.clone(), latest.clone(), true)
            })
            .collect();

        // Create resolver
        let resolver = DefaultVersionResolver::new();

        // First update
        let result1 = resolver
            .update_dependencies(project_dir, &dependencies)
            .expect("First update should succeed");

        let content1 = fs::read_to_string(project_dir.join("Cargo.toml"))
            .expect("Failed to read Cargo.toml after first update");

        // Second update with same dependencies
        let result2 = resolver
            .update_dependencies(project_dir, &dependencies)
            .expect("Second update should succeed");

        let content2 = fs::read_to_string(project_dir.join("Cargo.toml"))
            .expect("Failed to read Cargo.toml after second update");

        // Both updates should succeed
        prop_assert!(result1.success, "First update should succeed");
        prop_assert!(result2.success, "Second update should succeed");

        // Both should produce identical Cargo.toml content
        prop_assert_eq!(
            content1, content2,
            "Running update twice should produce identical Cargo.toml"
        );

        // Both should update the same number of dependencies
        prop_assert_eq!(
            result1.updated_count, result2.updated_count,
            "Both updates should update the same number of dependencies"
        );
    }
}

proptest! {
    #[test]
    fn prop_update_idempotence_no_changes(
        updates in unique_updates_strategy(1..5)
    ) {
        // Create temporary directory
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let project_dir = temp_dir.path();

        // Create initial Cargo.toml with current versions
        let initial_deps: Vec<(String, String)> = updates
            .iter()
            .map(|(name, current, _)| (name.clone(), current.clone()))
            .collect();

        create_cargo_toml(project_dir, &initial_deps)
            .expect("Failed to create Cargo.toml");

        // Create Dependency objects for update
        let dependencies: Vec<Dependency> = updates
            .iter()
            .map(|(name, current, latest)| {
                Dependency::new(name.clone(), current.clone(), latest.clone(), true)
            })
            .collect();

        // Create resolver
        let resolver = DefaultVersionResolver::new();

        // First update
        resolver
            .update_dependencies(project_dir, &dependencies)
            .expect("First update should succeed");

        let content_after_first = fs::read_to_string(project_dir.join("Cargo.toml"))
            .expect("Failed to read Cargo.toml after first update");

        // Create new dependencies with latest versions as current
        let updated_dependencies: Vec<Dependency> = updates
            .iter()
            .map(|(name, _, latest)| {
                Dependency::new(name.clone(), latest.clone(), latest.clone(), true)
            })
            .collect();

        // Second update with no changes needed
        let result = resolver
            .update_dependencies(project_dir, &updated_dependencies)
            .expect("Second update should succeed");

        let content_after_second = fs::read_to_string(project_dir.join("Cargo.toml"))
            .expect("Failed to read Cargo.toml after second update");

        // Second update should not change anything
        prop_assert_eq!(
            content_after_first, content_after_second,
            "Update with no changes should not modify Cargo.toml"
        );

        // Second update should report 0 updates
        prop_assert_eq!(
            result.updated_count, 0,
            "Update with no changes should report 0 updates"
        );
    }
}

proptest! {
    #[test]
    fn prop_update_idempotence_multiple_runs(
        updates in unique_updates_strategy(1..3)
    ) {
        // Create temporary directory
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let project_dir = temp_dir.path();

        // Create initial Cargo.toml with current versions
        let initial_deps: Vec<(String, String)> = updates
            .iter()
            .map(|(name, current, _)| (name.clone(), current.clone()))
            .collect();

        create_cargo_toml(project_dir, &initial_deps)
            .expect("Failed to create Cargo.toml");

        // Create Dependency objects for update
        let dependencies: Vec<Dependency> = updates
            .iter()
            .map(|(name, current, latest)| {
                Dependency::new(name.clone(), current.clone(), latest.clone(), true)
            })
            .collect();

        // Create resolver
        let resolver = DefaultVersionResolver::new();

        // Run update 5 times
        let mut contents = Vec::new();
        for i in 0..5 {
            let result = resolver
                .update_dependencies(project_dir, &dependencies)
                .unwrap_or_else(|_| panic!("Update {} should succeed", i + 1));

            prop_assert!(result.success, "Update {} should succeed", i + 1);

            let content = fs::read_to_string(project_dir.join("Cargo.toml"))
                .unwrap_or_else(|_| panic!("Failed to read Cargo.toml after update {}", i + 1));

            contents.push(content);
        }

        // All contents should be identical
        for i in 1..contents.len() {
            prop_assert_eq!(
                &contents[0], &contents[i],
                "Update {} should produce identical result to first update",
                i + 1
            );
        }
    }
}

proptest! {
    #[test]
    fn prop_update_idempotence_preserves_sections(
        updates in unique_updates_strategy(1..3)
    ) {
        // Create temporary directory
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let project_dir = temp_dir.path();

        // Create Cargo.toml with additional sections
        let mut content = String::from(
            r#"[package]
name = "test-project"
version = "0.1.0"
edition = "2021"
description = "Test project"
authors = ["Test Author"]

[dependencies]
"#,
        );

        for (name, current, _) in &updates {
            content.push_str(&format!("{} = \"{}\"\n", name, current));
        }

        content.push_str(
            r#"
[dev-dependencies]
proptest = "1.0"

[profile.release]
opt-level = 3
"#,
        );

        fs::write(project_dir.join("Cargo.toml"), &content)
            .expect("Failed to write Cargo.toml");

        // Create Dependency objects for update
        let dependencies: Vec<Dependency> = updates
            .iter()
            .map(|(name, current, latest)| {
                Dependency::new(name.clone(), current.clone(), latest.clone(), true)
            })
            .collect();

        // Create resolver
        let resolver = DefaultVersionResolver::new();

        // Update
        resolver
            .update_dependencies(project_dir, &dependencies)
            .expect("Update should succeed");

        let updated_content = fs::read_to_string(project_dir.join("Cargo.toml"))
            .expect("Failed to read Cargo.toml after update");

        // Verify non-dependency sections are preserved
        prop_assert!(
            updated_content.contains("description = \"Test project\""),
            "Package description should be preserved"
        );
        prop_assert!(
            updated_content.contains("authors = [\"Test Author\"]"),
            "Package authors should be preserved"
        );
        prop_assert!(
            updated_content.contains("[dev-dependencies]"),
            "Dev-dependencies section should be preserved"
        );
        prop_assert!(
            updated_content.contains("proptest = \"1.0\""),
            "Dev-dependencies content should be preserved"
        );
        prop_assert!(
            updated_content.contains("[profile.release]"),
            "Profile section should be preserved"
        );
        prop_assert!(
            updated_content.contains("opt-level = 3"),
            "Profile settings should be preserved"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_cargo_toml() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let project_dir = temp_dir.path();

        let deps = vec![
            ("serde".to_string(), "1.0.0".to_string()),
            ("tokio".to_string(), "1.0.0".to_string()),
        ];

        create_cargo_toml(project_dir, &deps).expect("Failed to create Cargo.toml");

        let content =
            fs::read_to_string(project_dir.join("Cargo.toml")).expect("Failed to read Cargo.toml");

        assert!(content.contains("serde = \"1.0.0\""));
        assert!(content.contains("tokio = \"1.0.0\""));
    }

    #[test]
    fn test_dependency_name_strategy() {
        let mut runner = proptest::test_runner::TestRunner::default();
        runner
            .run(&dependency_name_strategy(), |name| {
                prop_assert!(!name.is_empty());
                prop_assert!(name.chars().next().unwrap().is_lowercase());
                Ok(())
            })
            .expect("Strategy test failed");
    }

    #[test]
    fn test_semver_strategy() {
        let mut runner = proptest::test_runner::TestRunner::default();
        runner
            .run(&semver_strategy(), |version| {
                let parts: Vec<&str> = version.split('.').collect();
                prop_assert_eq!(parts.len(), 3);
                for part in parts {
                    part.parse::<u32>()
                        .expect("Version part should be a number");
                }
                Ok(())
            })
            .expect("Strategy test failed");
    }
}
