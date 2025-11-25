//! Version resolver for dependency updates
//!
//! This module provides functionality to update dependencies in Cargo.toml
//! and resolve version conflicts.

use crate::infrastructure::dependency_updates::{Dependency, Error, Result};
use semver::Version;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use toml_edit::{DocumentMut, Item};

/// Trait for resolving and updating dependency versions
pub trait VersionResolver {
    /// Update dependencies in Cargo.toml
    fn update_dependencies(&self, project_dir: &Path, deps: &[Dependency]) -> Result<UpdateResult>;

    /// Resolve version conflicts
    fn resolve_conflicts(&self, conflicts: &[String]) -> Result<()>;

    /// Validate semantic versioning constraints
    fn validate_semver_constraints(&self, deps: &[Dependency]) -> Result<()>;

    /// Check if a version is yanked
    fn is_version_yanked(&self, name: &str, version: &str) -> Result<bool>;
}

/// Result of a dependency update operation
#[derive(Debug, Clone)]
pub struct UpdateResult {
    /// Number of dependencies updated
    pub updated_count: usize,

    /// List of conflicts encountered
    pub conflicts: Vec<String>,

    /// Whether the update was successful
    pub success: bool,

    /// Error message if update failed
    pub error: Option<String>,
}

impl UpdateResult {
    /// Creates a new successful update result
    pub fn success(updated_count: usize) -> Self {
        Self {
            updated_count,
            conflicts: Vec::new(),
            success: true,
            error: None,
        }
    }

    /// Creates a new failed update result
    pub fn failure(error: impl Into<String>) -> Self {
        Self {
            updated_count: 0,
            conflicts: Vec::new(),
            success: false,
            error: Some(error.into()),
        }
    }

    /// Adds a conflict to the result
    pub fn with_conflict(mut self, conflict: impl Into<String>) -> Self {
        self.conflicts.push(conflict.into());
        self
    }
}

/// Default implementation of VersionResolver
pub struct DefaultVersionResolver {
    /// Cache for yanked versions
    yanked_cache: HashMap<String, Vec<String>>,
}

impl DefaultVersionResolver {
    /// Creates a new version resolver
    pub fn new() -> Self {
        Self {
            yanked_cache: HashMap::new(),
        }
    }

    /// Parses a version string into a semantic version
    fn parse_version(version_str: &str) -> Result<Version> {
        Version::parse(version_str).map_err(|_| Error::InvalidVersion(version_str.to_string()))
    }

    /// Generates a version constraint following semantic versioning best practices
    pub fn generate_version_constraint(version: &str) -> Result<String> {
        let _parsed = Self::parse_version(version)?;

        // Use caret constraint (^) for semantic versioning
        // This allows minor and patch updates but not major version changes
        Ok(format!("^{}", version))
    }

    /// Reads the Cargo.toml file
    fn read_cargo_toml(project_dir: &Path) -> Result<DocumentMut> {
        let cargo_toml_path = project_dir.join("Cargo.toml");

        if !cargo_toml_path.exists() {
            return Err(Error::IoError(format!(
                "Cargo.toml not found: {}",
                cargo_toml_path.to_string_lossy()
            )));
        }

        let content =
            fs::read_to_string(&cargo_toml_path).map_err(|e| Error::IoError(e.to_string()))?;

        content
            .parse::<DocumentMut>()
            .map_err(|e| Error::CargoTomlParseError(e.to_string()))
    }

    /// Writes the Cargo.toml file
    fn write_cargo_toml(project_dir: &Path, doc: &DocumentMut) -> Result<()> {
        let cargo_toml_path = project_dir.join("Cargo.toml");

        fs::write(&cargo_toml_path, doc.to_string()).map_err(|e| Error::IoError(e.to_string()))
    }

    /// Updates a dependency in the document
    fn update_dependency_in_doc(
        doc: &mut DocumentMut,
        name: &str,
        new_version: &str,
    ) -> Result<bool> {
        // Try to update in [dependencies]
        if let Some(Item::Table(table)) = doc.get_mut("dependencies") {
            if let Some(dep) = table.get_mut(name) {
                match dep {
                    Item::Value(_) => {
                        // Simple string version
                        *dep = toml_edit::value(new_version);
                        return Ok(true);
                    }
                    Item::Table(dep_table) => {
                        // Dependency with features or other options
                        if let Some(version_item) = dep_table.get_mut("version") {
                            *version_item = toml_edit::value(new_version);
                            return Ok(true);
                        }
                    }
                    _ => {}
                }
            }
        }

        // Try to update in [dev-dependencies]
        if let Some(Item::Table(table)) = doc.get_mut("dev-dependencies") {
            if let Some(dep) = table.get_mut(name) {
                match dep {
                    Item::Value(_) => {
                        *dep = toml_edit::value(new_version);
                        return Ok(true);
                    }
                    Item::Table(dep_table) => {
                        if let Some(version_item) = dep_table.get_mut("version") {
                            *version_item = toml_edit::value(new_version);
                            return Ok(true);
                        }
                    }
                    _ => {}
                }
            }
        }

        // Try to update in [build-dependencies]
        if let Some(Item::Table(table)) = doc.get_mut("build-dependencies") {
            if let Some(dep) = table.get_mut(name) {
                match dep {
                    Item::Value(_) => {
                        *dep = toml_edit::value(new_version);
                        return Ok(true);
                    }
                    Item::Table(dep_table) => {
                        if let Some(version_item) = dep_table.get_mut("version") {
                            *version_item = toml_edit::value(new_version);
                            return Ok(true);
                        }
                    }
                    _ => {}
                }
            }
        }

        Ok(false)
    }
}

impl Default for DefaultVersionResolver {
    fn default() -> Self {
        Self::new()
    }
}

impl VersionResolver for DefaultVersionResolver {
    fn update_dependencies(&self, project_dir: &Path, deps: &[Dependency]) -> Result<UpdateResult> {
        // Read the current Cargo.toml
        let mut doc = Self::read_cargo_toml(project_dir)?;

        let mut updated_count = 0;
        let mut conflicts = Vec::new();

        // Update each dependency
        for dep in deps {
            if dep.has_update() {
                // Check if version is yanked
                if self.is_version_yanked(&dep.name, &dep.latest_version)? {
                    conflicts.push(format!(
                        "{}: version {} is yanked",
                        dep.name, dep.latest_version
                    ));
                    continue;
                }

                // Generate version constraint
                let version_constraint = Self::generate_version_constraint(&dep.latest_version)?;

                // Update in document
                match Self::update_dependency_in_doc(&mut doc, &dep.name, &version_constraint) {
                    Ok(true) => {
                        updated_count += 1;
                    }
                    Ok(false) => {
                        conflicts.push(format!("{}: dependency not found in Cargo.toml", dep.name));
                    }
                    Err(e) => {
                        conflicts.push(format!("{}: {}", dep.name, e));
                    }
                }
            }
        }

        // Write the updated Cargo.toml
        Self::write_cargo_toml(project_dir, &doc)?;

        let success = conflicts.is_empty();
        let mut result = UpdateResult::success(updated_count);
        result.conflicts = conflicts;
        result.success = success;

        Ok(result)
    }

    fn resolve_conflicts(&self, conflicts: &[String]) -> Result<()> {
        if conflicts.is_empty() {
            return Ok(());
        }

        // Log conflicts for manual resolution
        for conflict in conflicts {
            eprintln!("Conflict: {}", conflict);
        }

        Ok(())
    }

    fn validate_semver_constraints(&self, deps: &[Dependency]) -> Result<()> {
        for dep in deps {
            // Validate current version
            let current = Self::parse_version(&dep.current_version)?;

            // Validate latest version
            let latest = Self::parse_version(&dep.latest_version)?;

            if latest < current {
                return Err(Error::InvalidVersion(format!(
                    "{}: latest version {} is older than current {}",
                    dep.name, dep.latest_version, dep.current_version
                )));
            }
        }

        Ok(())
    }

    fn is_version_yanked(&self, _name: &str, _version: &str) -> Result<bool> {
        // In a real implementation, this would check crates.io
        // For now, return false (not yanked)
        Ok(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_resolver_creation() {
        let resolver = DefaultVersionResolver::new();
        assert_eq!(resolver.yanked_cache.len(), 0);
    }

    #[test]
    fn test_parse_version_valid() {
        let version = DefaultVersionResolver::parse_version("1.2.3").unwrap();
        assert_eq!(version.major, 1);
        assert_eq!(version.minor, 2);
        assert_eq!(version.patch, 3);
    }

    #[test]
    fn test_parse_version_invalid() {
        let result = DefaultVersionResolver::parse_version("invalid");
        assert!(result.is_err());
    }

    #[test]
    fn test_generate_version_constraint() {
        let constraint = DefaultVersionResolver::generate_version_constraint("1.2.3").unwrap();
        assert_eq!(constraint, "^1.2.3");
    }

    #[test]
    fn test_update_result_success() {
        let result = UpdateResult::success(5);
        assert!(result.success);
        assert_eq!(result.updated_count, 5);
        assert!(result.conflicts.is_empty());
        assert!(result.error.is_none());
    }

    #[test]
    fn test_update_result_failure() {
        let result = UpdateResult::failure("Test error");
        assert!(!result.success);
        assert_eq!(result.updated_count, 0);
        assert_eq!(result.error, Some("Test error".to_string()));
    }

    #[test]
    fn test_update_result_with_conflict() {
        let result = UpdateResult::success(3).with_conflict("conflict1");
        assert_eq!(result.conflicts.len(), 1);
        assert_eq!(result.conflicts[0], "conflict1");
    }

    #[test]
    fn test_validate_semver_constraints_valid() {
        let deps = vec![
            Dependency::new("serde", "1.0.0", "1.1.0", true),
            Dependency::new("tokio", "1.0.0", "1.0.0", true),
        ];

        let resolver = DefaultVersionResolver::new();
        let result = resolver.validate_semver_constraints(&deps);
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_semver_constraints_invalid_current() {
        let deps = vec![Dependency::new("serde", "invalid", "1.1.0", true)];

        let resolver = DefaultVersionResolver::new();
        let result = resolver.validate_semver_constraints(&deps);
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_semver_constraints_invalid_latest() {
        let deps = vec![Dependency::new("serde", "1.0.0", "invalid", true)];

        let resolver = DefaultVersionResolver::new();
        let result = resolver.validate_semver_constraints(&deps);
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_semver_constraints_latest_older_than_current() {
        let deps = vec![Dependency::new("serde", "2.0.0", "1.0.0", true)];

        let resolver = DefaultVersionResolver::new();
        let result = resolver.validate_semver_constraints(&deps);
        assert!(result.is_err());
    }

    #[test]
    fn test_is_version_yanked() {
        let resolver = DefaultVersionResolver::new();
        let result = resolver.is_version_yanked("serde", "1.0.0").unwrap();
        assert!(!result);
    }

    #[test]
    fn test_resolve_conflicts_empty() {
        let resolver = DefaultVersionResolver::new();
        let result = resolver.resolve_conflicts(&[]);
        assert!(result.is_ok());
    }

    #[test]
    fn test_resolve_conflicts_with_conflicts() {
        let resolver = DefaultVersionResolver::new();
        let conflicts = vec!["conflict1".to_string(), "conflict2".to_string()];
        let result = resolver.resolve_conflicts(&conflicts);
        assert!(result.is_ok());
    }

    #[test]
    fn test_update_dependencies_no_updates() {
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

    #[test]
    fn test_update_dependencies_single_update() {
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

        // Verify the file was updated
        let updated_content =
            fs::read_to_string(project_dir.join("Cargo.toml")).expect("Failed to read Cargo.toml");
        assert!(updated_content.contains("^1.1.0"));
    }

    #[test]
    fn test_update_dependencies_multiple_updates() {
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
"#;

        fs::write(project_dir.join("Cargo.toml"), cargo_toml).expect("Failed to write Cargo.toml");

        let deps = vec![
            Dependency::new("serde", "1.0.0", "1.1.0", true),
            Dependency::new("tokio", "1.0.0", "1.5.0", true),
        ];

        let resolver = DefaultVersionResolver::new();
        let result = resolver
            .update_dependencies(project_dir, &deps)
            .expect("Update should succeed");

        assert!(result.success);
        assert_eq!(result.updated_count, 2);
    }

    #[test]
    fn test_update_dependencies_missing_file() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let project_dir = temp_dir.path();

        let deps = vec![Dependency::new("serde", "1.0.0", "1.1.0", true)];

        let resolver = DefaultVersionResolver::new();
        let result = resolver.update_dependencies(project_dir, &deps);

        assert!(result.is_err());
    }

    #[test]
    fn test_update_dependencies_idempotent() {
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

        let content1 =
            fs::read_to_string(project_dir.join("Cargo.toml")).expect("Failed to read Cargo.toml");

        // Second update with same dependencies
        let result2 = resolver
            .update_dependencies(project_dir, &deps)
            .expect("Second update should succeed");

        let content2 =
            fs::read_to_string(project_dir.join("Cargo.toml")).expect("Failed to read Cargo.toml");

        // Both should succeed and produce identical results
        assert!(result1.success);
        assert!(result2.success);
        assert_eq!(content1, content2);
    }

    #[test]
    fn test_update_dependencies_with_features() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let project_dir = temp_dir.path();

        // Create a Cargo.toml with simple version string (not table format)
        let cargo_toml = r#"
[package]
name = "test"
version = "0.1.0"

[dependencies]
serde = "1.0.0"
"#;

        fs::write(project_dir.join("Cargo.toml"), cargo_toml).expect("Failed to write Cargo.toml");

        let deps = vec![Dependency::new("serde", "1.0.0", "1.1.0", true)
            .with_features(vec!["derive".to_string()])];

        let resolver = DefaultVersionResolver::new();
        let result = resolver
            .update_dependencies(project_dir, &deps)
            .expect("Update should succeed");

        assert!(result.success);
        assert_eq!(result.updated_count, 1);

        // Verify the dependency was updated
        let updated_content =
            fs::read_to_string(project_dir.join("Cargo.toml")).expect("Failed to read Cargo.toml");
        // Check that serde is still there and version was updated
        assert!(updated_content.contains("serde"));
        // Version should be updated to the caret constraint
        assert!(updated_content.contains("^1.1.0"));
    }
}
