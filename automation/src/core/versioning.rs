//! Workspace versioning system
//!
//! Provides semantic versioning, compatibility matrix, and version management
//! for the entire workspace including templates, boilerplates, and projects.

use crate::core::error::{CoreError, CoreResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Semantic version following MAJOR.MINOR.PATCH format
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct SemanticVersion {
    /// Major version (breaking changes)
    pub major: u32,
    /// Minor version (backward-compatible additions)
    pub minor: u32,
    /// Patch version (backward-compatible bug fixes)
    pub patch: u32,
}

impl SemanticVersion {
    /// Create a new semantic version
    pub fn new(major: u32, minor: u32, patch: u32) -> Self {
        SemanticVersion {
            major,
            minor,
            patch,
        }
    }

    /// Parse semantic version from string (e.g., "1.2.3")
    pub fn parse(version_str: &str) -> CoreResult<Self> {
        let parts: Vec<&str> = version_str.split('.').collect();
        if parts.len() != 3 {
            return Err(CoreError::internal(format!(
                "Invalid semantic version format: {}. Expected MAJOR.MINOR.PATCH",
                version_str
            )));
        }

        let major = parts[0]
            .parse::<u32>()
            .map_err(|_| CoreError::internal(format!("Invalid major version: {}", parts[0])))?;
        let minor = parts[1]
            .parse::<u32>()
            .map_err(|_| CoreError::internal(format!("Invalid minor version: {}", parts[1])))?;
        let patch = parts[2]
            .parse::<u32>()
            .map_err(|_| CoreError::internal(format!("Invalid patch version: {}", parts[2])))?;

        Ok(SemanticVersion {
            major,
            minor,
            patch,
        })
    }

    /// Check if this version is compatible with another (same major version)
    pub fn is_compatible_with(&self, other: &SemanticVersion) -> bool {
        self.major == other.major
    }

    /// Check if this version is backward compatible with another
    pub fn is_backward_compatible_with(&self, other: &SemanticVersion) -> bool {
        if self.major != other.major {
            return false;
        }
        self.minor >= other.minor
    }

    /// Get the default version (1.0.0)
    pub fn default() -> Self {
        SemanticVersion {
            major: 1,
            minor: 0,
            patch: 0,
        }
    }
}

impl std::fmt::Display for SemanticVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

impl std::str::FromStr for SemanticVersion {
    type Err = CoreError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        SemanticVersion::parse(s)
    }
}

/// Compatibility status between two versions
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompatibilityStatus {
    /// Versions are compatible
    Compatible,
    /// Versions are deprecated but still work
    Deprecated,
    /// Versions are incompatible
    Incompatible,
}

/// Compatibility matrix entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompatibilityEntry {
    /// Source component (e.g., "template:nestjs-service")
    pub source: String,
    /// Source version
    pub source_version: SemanticVersion,
    /// Target component (e.g., "boilerplate:nestjs")
    pub target: String,
    /// Target version
    pub target_version: SemanticVersion,
    /// Compatibility status
    pub status: CompatibilityStatus,
    /// Notes about compatibility
    pub notes: Option<String>,
}

/// Compatibility matrix for tracking version relationships
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompatibilityMatrix {
    /// Entries: key is "source:source_version:target:target_version"
    entries: HashMap<String, CompatibilityEntry>,
}

impl CompatibilityMatrix {
    /// Create a new compatibility matrix
    pub fn new() -> Self {
        CompatibilityMatrix {
            entries: HashMap::new(),
        }
    }

    /// Add a compatibility entry
    pub fn add_entry(&mut self, entry: CompatibilityEntry) {
        let key = format!(
            "{}:{}:{}:{}",
            entry.source, entry.source_version, entry.target, entry.target_version
        );
        self.entries.insert(key, entry);
    }

    /// Check compatibility between two versions
    pub fn check_compatibility(
        &self,
        source: &str,
        source_version: &SemanticVersion,
        target: &str,
        target_version: &SemanticVersion,
    ) -> Option<CompatibilityStatus> {
        let key = format!(
            "{}:{}:{}:{}",
            source, source_version, target, target_version
        );
        self.entries.get(&key).map(|e| e.status)
    }

    /// Get all entries for a source component
    pub fn get_entries_for_source(&self, source: &str) -> Vec<&CompatibilityEntry> {
        self.entries
            .values()
            .filter(|e| e.source == source)
            .collect()
    }

    /// Get all entries for a target component
    pub fn get_entries_for_target(&self, target: &str) -> Vec<&CompatibilityEntry> {
        self.entries
            .values()
            .filter(|e| e.target == target)
            .collect()
    }

    /// Remove an entry
    pub fn remove_entry(
        &mut self,
        source: &str,
        source_version: &SemanticVersion,
        target: &str,
        target_version: &SemanticVersion,
    ) -> Option<CompatibilityEntry> {
        let key = format!(
            "{}:{}:{}:{}",
            source, source_version, target, target_version
        );
        self.entries.remove(&key)
    }

    /// Get all entries
    pub fn all_entries(&self) -> Vec<&CompatibilityEntry> {
        self.entries.values().collect()
    }

    /// Clear all entries
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// Get matrix size
    pub fn size(&self) -> usize {
        self.entries.len()
    }
}

impl Default for CompatibilityMatrix {
    fn default() -> Self {
        Self::new()
    }
}

/// Version constraint for dependency resolution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum VersionConstraint {
    /// Exact version match
    Exact(SemanticVersion),
    /// Minimum version (>=)
    Minimum(SemanticVersion),
    /// Maximum version (<=)
    Maximum(SemanticVersion),
    /// Range (>=min, <=max)
    Range(SemanticVersion, SemanticVersion),
    /// Compatible versions (same major)
    Compatible(SemanticVersion),
}

impl VersionConstraint {
    /// Check if a version satisfies this constraint
    pub fn satisfies(&self, version: &SemanticVersion) -> bool {
        match self {
            VersionConstraint::Exact(v) => version == v,
            VersionConstraint::Minimum(v) => version >= v,
            VersionConstraint::Maximum(v) => version <= v,
            VersionConstraint::Range(min, max) => version >= min && version <= max,
            VersionConstraint::Compatible(v) => version.is_compatible_with(v),
        }
    }

    /// Parse constraint from string (e.g., ">=1.0.0", "1.2.3", "^1.0.0")
    pub fn parse(constraint_str: &str) -> CoreResult<Self> {
        if constraint_str.starts_with('^') {
            // Caret: compatible version
            let version_str = &constraint_str[1..];
            let version = SemanticVersion::parse(version_str)?;
            Ok(VersionConstraint::Compatible(version))
        } else if constraint_str.starts_with(">=") {
            let version_str = &constraint_str[2..];
            let version = SemanticVersion::parse(version_str)?;
            Ok(VersionConstraint::Minimum(version))
        } else if constraint_str.starts_with("<=") {
            let version_str = &constraint_str[2..];
            let version = SemanticVersion::parse(version_str)?;
            Ok(VersionConstraint::Maximum(version))
        } else {
            // Assume exact version
            let version = SemanticVersion::parse(constraint_str)?;
            Ok(VersionConstraint::Exact(version))
        }
    }
}

impl std::fmt::Display for VersionConstraint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VersionConstraint::Exact(v) => write!(f, "{}", v),
            VersionConstraint::Minimum(v) => write!(f, ">={}", v),
            VersionConstraint::Maximum(v) => write!(f, "<={}", v),
            VersionConstraint::Range(min, max) => write!(f, ">={},<={}", min, max),
            VersionConstraint::Compatible(v) => write!(f, "^{}", v),
        }
    }
}

/// Workspace version information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceVersion {
    /// Workspace version
    pub version: SemanticVersion,
    /// Schema version for metadata compatibility
    pub schema_version: SemanticVersion,
    /// Minimum supported project version
    pub min_project_version: SemanticVersion,
    /// Minimum supported template version
    pub min_template_version: SemanticVersion,
    /// Minimum supported boilerplate version
    pub min_boilerplate_version: SemanticVersion,
}

impl WorkspaceVersion {
    /// Create a new workspace version
    pub fn new(version: SemanticVersion) -> Self {
        WorkspaceVersion {
            version,
            schema_version: SemanticVersion::new(1, 0, 0),
            min_project_version: SemanticVersion::new(1, 0, 0),
            min_template_version: SemanticVersion::new(1, 0, 0),
            min_boilerplate_version: SemanticVersion::new(1, 0, 0),
        }
    }

    /// Get the default workspace version
    pub fn default() -> Self {
        WorkspaceVersion::new(SemanticVersion::default())
    }

    /// Check if a project version is compatible
    pub fn is_project_compatible(&self, project_version: &SemanticVersion) -> bool {
        project_version >= &self.min_project_version
    }

    /// Check if a template version is compatible
    pub fn is_template_compatible(&self, template_version: &SemanticVersion) -> bool {
        template_version >= &self.min_template_version
    }

    /// Check if a boilerplate version is compatible
    pub fn is_boilerplate_compatible(&self, boilerplate_version: &SemanticVersion) -> bool {
        boilerplate_version >= &self.min_boilerplate_version
    }
}

impl Default for WorkspaceVersion {
    fn default() -> Self {
        Self::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_semantic_version_parse() {
        let version = SemanticVersion::parse("1.2.3").unwrap();
        assert_eq!(version.major, 1);
        assert_eq!(version.minor, 2);
        assert_eq!(version.patch, 3);
    }

    #[test]
    fn test_semantic_version_display() {
        let version = SemanticVersion::new(1, 2, 3);
        assert_eq!(version.to_string(), "1.2.3");
    }

    #[test]
    fn test_semantic_version_compatibility() {
        let v1 = SemanticVersion::new(1, 2, 3);
        let v2 = SemanticVersion::new(1, 5, 0);
        let v3 = SemanticVersion::new(2, 0, 0);

        assert!(v1.is_compatible_with(&v2));
        assert!(!v1.is_compatible_with(&v3));
    }

    #[test]
    fn test_version_constraint_exact() {
        let constraint = VersionConstraint::Exact(SemanticVersion::new(1, 2, 3));
        assert!(constraint.satisfies(&SemanticVersion::new(1, 2, 3)));
        assert!(!constraint.satisfies(&SemanticVersion::new(1, 2, 4)));
    }

    #[test]
    fn test_version_constraint_minimum() {
        let constraint = VersionConstraint::Minimum(SemanticVersion::new(1, 2, 0));
        assert!(constraint.satisfies(&SemanticVersion::new(1, 2, 0)));
        assert!(constraint.satisfies(&SemanticVersion::new(1, 2, 3)));
        assert!(!constraint.satisfies(&SemanticVersion::new(1, 1, 9)));
    }

    #[test]
    fn test_version_constraint_compatible() {
        let constraint = VersionConstraint::Compatible(SemanticVersion::new(1, 2, 0));
        assert!(constraint.satisfies(&SemanticVersion::new(1, 2, 0)));
        assert!(constraint.satisfies(&SemanticVersion::new(1, 5, 0)));
        assert!(!constraint.satisfies(&SemanticVersion::new(2, 0, 0)));
    }

    #[test]
    fn test_compatibility_matrix() {
        let mut matrix = CompatibilityMatrix::new();
        let entry = CompatibilityEntry {
            source: "template:nestjs".to_string(),
            source_version: SemanticVersion::new(1, 0, 0),
            target: "boilerplate:nestjs".to_string(),
            target_version: SemanticVersion::new(1, 0, 0),
            status: CompatibilityStatus::Compatible,
            notes: None,
        };

        matrix.add_entry(entry);
        assert_eq!(matrix.size(), 1);

        let status = matrix.check_compatibility(
            "template:nestjs",
            &SemanticVersion::new(1, 0, 0),
            "boilerplate:nestjs",
            &SemanticVersion::new(1, 0, 0),
        );
        assert_eq!(status, Some(CompatibilityStatus::Compatible));
    }
}
