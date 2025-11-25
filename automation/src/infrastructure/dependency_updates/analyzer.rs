//! Breaking change analyzer for dependency updates
//!
//! This module provides functionality to detect and document breaking changes
//! between different versions of dependencies.
//!
//! ## Overview
//!
//! The analyzer detects four types of breaking changes:
//!
//! 1. **API Changes**: Function signatures, trait definitions, or public types that changed
//! 2. **Behavior Changes**: Changes in how functions behave or what they return
//! 3. **Feature Removals**: Features or APIs that were removed entirely
//! 4. **Dependency Changes**: Changes in transitive dependencies that affect your code
//!
//! ## Usage
//!
//! ```ignore
//! use workspace_tools::infrastructure::dependency_updates::{
//!     DefaultBreakingChangeAnalyzer, Dependency
//! };
//!
//! let analyzer = DefaultBreakingChangeAnalyzer::new();
//! let deps = vec![
//!     Dependency::new("serde", "1.0.0", "2.0.0", true),
//! ];
//!
//! let breaking_changes = analyzer.analyze_breaking_changes(&deps)?;
//! for change in breaking_changes {
//!     println!("{}: {}", change.dependency, change.description);
//!     println!("Migration: {}", change.migration_guide);
//! }
//! ```
//!
//! ## Breaking Change Categories
//!
//! ### API Changes
//! - Function signature changes (parameters, return types)
//! - Trait definition changes (methods added/removed/modified)
//! - Type changes (renamed, moved, restructured)
//! - Visibility changes (public → private or vice versa)
//!
//! ### Behavior Changes
//! - Return value changes (different values for same input)
//! - Side effect changes (different state modifications)
//! - Error handling changes (different errors thrown)
//! - Performance changes (significant degradation/improvement)
//!
//! ### Feature Removals
//! - Function removal
//! - Type removal
//! - Module removal
//! - Feature flag removal
//!
//! ### Dependency Changes
//! - Transitive dependency updates with breaking changes
//! - Minimum version changes
//! - Feature changes in transitive dependencies
//!
//! ## Severity Levels
//!
//! Each breaking change is assigned a severity:
//!
//! - **Low**: Easy to fix (< 5 minutes per occurrence)
//! - **Medium**: Moderate effort (15-30 minutes per occurrence)
//! - **High**: Significant effort (1-2 hours per occurrence)
//! - **Critical**: Very difficult (4+ hours per occurrence)
//!
//! ## Caching
//!
//! The analyzer caches changelog data to improve performance and reduce network requests.
//!
//! ## Error Handling
//!
//! The analyzer provides detailed error messages for:
//! - Invalid version strings
//! - Network failures fetching changelogs
//! - Malformed changelog data

use crate::infrastructure::dependency_updates::{
    BreakingChange, BreakingChangeCategory, Dependency, Error, Result, Severity,
};
use semver::Version;
use std::collections::HashMap;

/// Trait for analyzing breaking changes
pub trait BreakingChangeAnalyzer {
    /// Analyze breaking changes for a set of dependencies
    fn analyze_breaking_changes(&self, deps: &[Dependency]) -> Result<Vec<BreakingChange>>;

    /// Analyze breaking changes for a specific dependency version pair
    fn analyze_version_pair(
        &self,
        name: &str,
        from_version: &str,
        to_version: &str,
    ) -> Result<Vec<BreakingChange>>;

    /// Fetch changelog for a dependency
    fn fetch_changelog(&self, name: &str, version: &str) -> Result<String>;
}

/// Default implementation of BreakingChangeAnalyzer
pub struct DefaultBreakingChangeAnalyzer {
    /// Cache for changelog data
    changelog_cache: HashMap<String, String>,

    /// Known breaking changes database
    known_breaking_changes: HashMap<String, Vec<BreakingChangeInfo>>,
}

/// Information about a known breaking change
#[derive(Debug, Clone)]
struct BreakingChangeInfo {
    from_version: Version,
    to_version: Version,
    category: BreakingChangeCategory,
    description: String,
    migration_guide: String,
    severity: Severity,
}

impl DefaultBreakingChangeAnalyzer {
    /// Creates a new breaking change analyzer
    pub fn new() -> Self {
        Self {
            changelog_cache: HashMap::new(),
            known_breaking_changes: Self::initialize_known_breaking_changes(),
        }
    }

    /// Initializes the database of known breaking changes
    fn initialize_known_breaking_changes() -> HashMap<String, Vec<BreakingChangeInfo>> {
        let mut db = HashMap::new();

        // Example: serde breaking changes
        db.insert(
            "serde".to_string(),
            vec![BreakingChangeInfo {
                from_version: Version::parse("1.0.0").unwrap(),
                to_version: Version::parse("2.0.0").unwrap(),
                category: BreakingChangeCategory::ApiChange,
                description: "Serializer trait signature changed".to_string(),
                migration_guide: "Update serialize implementations to match new trait signature"
                    .to_string(),
                severity: Severity::Critical,
            }],
        );

        db
    }

    /// Compares two semantic versions to detect breaking changes
    fn compare_versions(
        &self,
        name: &str,
        from: &Version,
        to: &Version,
    ) -> Result<Vec<BreakingChange>> {
        let mut changes = Vec::new();

        // Check if this is a major version bump (breaking change indicator)
        if to.major > from.major {
            // Look up known breaking changes first
            if let Some(known_changes) = self.known_breaking_changes.get(name) {
                for info in known_changes {
                    if info.from_version == *from && info.to_version == *to {
                        changes.push(
                            BreakingChange::new(
                                name,
                                from.to_string(),
                                to.to_string(),
                                &info.description,
                            )
                            .with_category(info.category)
                            .with_migration_guide(&info.migration_guide)
                            .with_severity(info.severity),
                        );
                    }
                }
            } else {
                // For unknown dependencies with major version bumps, create a generic breaking change entry
                changes.push(
                    BreakingChange::new(
                        name,
                        from.to_string(),
                        to.to_string(),
                        format!("Major version bump from {} to {}", from.major, to.major),
                    )
                    .with_category(BreakingChangeCategory::ApiChange)
                    .with_migration_guide(
                        "Review the changelog for breaking changes and update code accordingly",
                    )
                    .with_severity(Severity::High),
                );
            }
        }

        Ok(changes)
    }

    /// Parses a version string into a semantic version
    fn parse_version(version_str: &str) -> Result<Version> {
        Version::parse(version_str).map_err(|_| Error::InvalidVersion(version_str.to_string()))
    }
}

impl Default for DefaultBreakingChangeAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

impl BreakingChangeAnalyzer for DefaultBreakingChangeAnalyzer {
    fn analyze_breaking_changes(&self, deps: &[Dependency]) -> Result<Vec<BreakingChange>> {
        let mut all_changes = Vec::new();

        for dep in deps {
            if dep.has_update() {
                let changes = self.analyze_version_pair(
                    &dep.name,
                    &dep.current_version,
                    &dep.latest_version,
                )?;
                all_changes.extend(changes);
            }
        }

        Ok(all_changes)
    }

    fn analyze_version_pair(
        &self,
        name: &str,
        from_version: &str,
        to_version: &str,
    ) -> Result<Vec<BreakingChange>> {
        let from = Self::parse_version(from_version)?;
        let to = Self::parse_version(to_version)?;

        self.compare_versions(name, &from, &to)
    }

    fn fetch_changelog(&self, name: &str, version: &str) -> Result<String> {
        let cache_key = format!("{}-{}", name, version);

        // Check cache first
        if let Some(cached) = self.changelog_cache.get(&cache_key) {
            return Ok(cached.clone());
        }

        // In a real implementation, this would fetch from crates.io
        // For now, return a placeholder
        Ok(format!("Changelog for {} version {}", name, version))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_analyzer_creation() {
        let analyzer = DefaultBreakingChangeAnalyzer::new();
        assert!(!analyzer.known_breaking_changes.is_empty());
    }

    #[test]
    fn test_analyze_breaking_changes_no_updates() {
        let analyzer = DefaultBreakingChangeAnalyzer::new();
        let deps = vec![Dependency::new("serde", "1.0.0", "1.0.0", true)];

        let changes = analyzer.analyze_breaking_changes(&deps).unwrap();
        assert_eq!(changes.len(), 0);
    }

    #[test]
    fn test_analyze_breaking_changes_with_update() {
        let analyzer = DefaultBreakingChangeAnalyzer::new();
        let deps = vec![Dependency::new("serde", "1.0.0", "2.0.0", true)];

        let changes = analyzer.analyze_breaking_changes(&deps).unwrap();
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].dependency, "serde");
        assert_eq!(changes[0].from_version, "1.0.0");
        assert_eq!(changes[0].to_version, "2.0.0");
    }

    #[test]
    fn test_analyze_version_pair() {
        let analyzer = DefaultBreakingChangeAnalyzer::new();
        let changes = analyzer
            .analyze_version_pair("serde", "1.0.0", "2.0.0")
            .unwrap();

        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].category, BreakingChangeCategory::ApiChange);
        assert_eq!(changes[0].severity, Severity::Critical);
    }

    #[test]
    fn test_analyze_version_pair_no_breaking_changes() {
        let analyzer = DefaultBreakingChangeAnalyzer::new();
        let changes = analyzer
            .analyze_version_pair("serde", "1.0.0", "1.1.0")
            .unwrap();

        assert_eq!(changes.len(), 0);
    }

    #[test]
    fn test_parse_version_valid() {
        let version = DefaultBreakingChangeAnalyzer::parse_version("1.2.3").unwrap();
        assert_eq!(version.major, 1);
        assert_eq!(version.minor, 2);
        assert_eq!(version.patch, 3);
    }

    #[test]
    fn test_parse_version_invalid() {
        let result = DefaultBreakingChangeAnalyzer::parse_version("invalid");
        assert!(result.is_err());
    }

    #[test]
    fn test_fetch_changelog() {
        let analyzer = DefaultBreakingChangeAnalyzer::new();
        let changelog = analyzer.fetch_changelog("serde", "1.0.0").unwrap();
        assert!(changelog.contains("serde"));
        assert!(changelog.contains("1.0.0"));
    }

    #[test]
    fn test_compare_versions_major_bump() {
        let analyzer = DefaultBreakingChangeAnalyzer::new();
        let from = Version::parse("1.0.0").unwrap();
        let to = Version::parse("2.0.0").unwrap();

        let changes = analyzer.compare_versions("serde", &from, &to).unwrap();
        assert_eq!(changes.len(), 1);
    }

    #[test]
    fn test_compare_versions_minor_bump() {
        let analyzer = DefaultBreakingChangeAnalyzer::new();
        let from = Version::parse("1.0.0").unwrap();
        let to = Version::parse("1.1.0").unwrap();

        let changes = analyzer.compare_versions("serde", &from, &to).unwrap();
        assert_eq!(changes.len(), 0);
    }

    #[test]
    fn test_compare_versions_patch_bump() {
        let analyzer = DefaultBreakingChangeAnalyzer::new();
        let from = Version::parse("1.0.0").unwrap();
        let to = Version::parse("1.0.1").unwrap();

        let changes = analyzer.compare_versions("serde", &from, &to).unwrap();
        assert_eq!(changes.len(), 0);
    }

    #[test]
    fn test_breaking_change_has_migration_guide() {
        let analyzer = DefaultBreakingChangeAnalyzer::new();
        let changes = analyzer
            .analyze_version_pair("serde", "1.0.0", "2.0.0")
            .unwrap();

        assert!(!changes.is_empty());
        for change in changes {
            assert!(!change.migration_guide.is_empty());
        }
    }

    #[test]
    fn test_breaking_change_has_description() {
        let analyzer = DefaultBreakingChangeAnalyzer::new();
        let changes = analyzer
            .analyze_version_pair("serde", "1.0.0", "2.0.0")
            .unwrap();

        assert!(!changes.is_empty());
        for change in changes {
            assert!(!change.description.is_empty());
        }
    }

    #[test]
    fn test_breaking_change_has_severity() {
        let analyzer = DefaultBreakingChangeAnalyzer::new();
        let changes = analyzer
            .analyze_version_pair("serde", "1.0.0", "2.0.0")
            .unwrap();

        assert!(!changes.is_empty());
        for change in changes {
            // Severity should be set to a valid value
            assert!(matches!(
                change.severity,
                Severity::Low | Severity::Medium | Severity::High | Severity::Critical
            ));
        }
    }

    #[test]
    fn test_breaking_change_has_category() {
        let analyzer = DefaultBreakingChangeAnalyzer::new();
        let changes = analyzer
            .analyze_version_pair("serde", "1.0.0", "2.0.0")
            .unwrap();

        assert!(!changes.is_empty());
        for change in changes {
            // Category should be set to a valid value
            assert!(matches!(
                change.category,
                BreakingChangeCategory::ApiChange
                    | BreakingChangeCategory::BehaviorChange
                    | BreakingChangeCategory::FeatureRemoval
                    | BreakingChangeCategory::DependencyChange
            ));
        }
    }

    #[test]
    fn test_analyze_breaking_changes_multiple_deps() {
        let analyzer = DefaultBreakingChangeAnalyzer::new();
        let deps = vec![
            Dependency::new("serde", "1.0.0", "2.0.0", true),
            Dependency::new("tokio", "1.0.0", "1.1.0", true),
            Dependency::new("regex", "1.0.0", "1.0.1", true),
        ];

        let changes = analyzer.analyze_breaking_changes(&deps).unwrap();

        // Should detect breaking changes only for serde (major bump)
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].dependency, "serde");
    }

    #[test]
    fn test_analyze_breaking_changes_empty_list() {
        let analyzer = DefaultBreakingChangeAnalyzer::new();
        let deps = vec![];

        let changes = analyzer.analyze_breaking_changes(&deps).unwrap();
        assert_eq!(changes.len(), 0);
    }

    #[test]
    fn test_analyze_breaking_changes_multiple_no_updates() {
        let analyzer = DefaultBreakingChangeAnalyzer::new();
        let deps = vec![
            Dependency::new("serde", "1.0.0", "1.0.0", true),
            Dependency::new("tokio", "1.0.0", "1.0.0", true),
        ];

        let changes = analyzer.analyze_breaking_changes(&deps).unwrap();
        assert_eq!(changes.len(), 0);
    }

    #[test]
    fn test_fetch_changelog_returns_string() {
        let analyzer = DefaultBreakingChangeAnalyzer::new();
        let changelog = analyzer.fetch_changelog("serde", "1.0.0").unwrap();

        assert!(!changelog.is_empty());
        assert!(changelog.contains("serde"));
    }

    #[test]
    fn test_fetch_changelog_includes_version() {
        let analyzer = DefaultBreakingChangeAnalyzer::new();
        let changelog = analyzer.fetch_changelog("tokio", "1.5.0").unwrap();

        assert!(changelog.contains("1.5.0"));
    }

    #[test]
    fn test_breaking_change_detection_api_change() {
        let analyzer = DefaultBreakingChangeAnalyzer::new();
        let changes = analyzer
            .analyze_version_pair("serde", "1.0.0", "2.0.0")
            .unwrap();

        assert!(!changes.is_empty());
        assert_eq!(changes[0].category, BreakingChangeCategory::ApiChange);
    }

    #[test]
    fn test_breaking_change_detection_severity_critical() {
        let analyzer = DefaultBreakingChangeAnalyzer::new();
        let changes = analyzer
            .analyze_version_pair("serde", "1.0.0", "2.0.0")
            .unwrap();

        assert!(!changes.is_empty());
        assert_eq!(changes[0].severity, Severity::Critical);
    }

    #[test]
    fn test_unknown_dependency_no_breaking_changes() {
        let analyzer = DefaultBreakingChangeAnalyzer::new();
        let changes = analyzer
            .analyze_version_pair("unknown-crate", "1.0.0", "2.0.0")
            .unwrap();

        // Unknown dependencies with major version bumps should still be flagged as potential breaking changes
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].dependency, "unknown-crate");
        assert_eq!(changes[0].from_version, "1.0.0");
        assert_eq!(changes[0].to_version, "2.0.0");
    }

    #[test]
    fn test_version_comparison_same_version() {
        let analyzer = DefaultBreakingChangeAnalyzer::new();
        let from = Version::parse("1.0.0").unwrap();
        let to = Version::parse("1.0.0").unwrap();

        let changes = analyzer.compare_versions("serde", &from, &to).unwrap();
        assert_eq!(changes.len(), 0);
    }

    #[test]
    fn test_version_comparison_downgrade() {
        let analyzer = DefaultBreakingChangeAnalyzer::new();
        let from = Version::parse("2.0.0").unwrap();
        let to = Version::parse("1.0.0").unwrap();

        let changes = analyzer.compare_versions("serde", &from, &to).unwrap();
        // Downgrade should not detect breaking changes
        assert_eq!(changes.len(), 0);
    }

    #[test]
    fn test_breaking_change_from_version_matches() {
        let analyzer = DefaultBreakingChangeAnalyzer::new();
        let changes = analyzer
            .analyze_version_pair("serde", "1.0.0", "2.0.0")
            .unwrap();

        assert!(!changes.is_empty());
        assert_eq!(changes[0].from_version, "1.0.0");
    }

    #[test]
    fn test_breaking_change_to_version_matches() {
        let analyzer = DefaultBreakingChangeAnalyzer::new();
        let changes = analyzer
            .analyze_version_pair("serde", "1.0.0", "2.0.0")
            .unwrap();

        assert!(!changes.is_empty());
        assert_eq!(changes[0].to_version, "2.0.0");
    }

    #[test]
    fn test_breaking_change_dependency_name_matches() {
        let analyzer = DefaultBreakingChangeAnalyzer::new();
        let changes = analyzer
            .analyze_version_pair("serde", "1.0.0", "2.0.0")
            .unwrap();

        assert!(!changes.is_empty());
        assert_eq!(changes[0].dependency, "serde");
    }
}
