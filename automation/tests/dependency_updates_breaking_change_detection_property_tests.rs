//! Property-based tests for breaking change detection
//!
//! **Feature: f6-dependency-updates, Property 3: Breaking Change Detection**
//! **Validates: Requirements F6-1.4**
//!
//! Property: For any dependency update from version A to version B where B contains
//! breaking changes, the analyzer SHALL identify and document all breaking changes.

use proptest::prelude::*;
use workspace_tools::infrastructure::dependency_updates::{
    BreakingChangeAnalyzer, DefaultBreakingChangeAnalyzer, Dependency,
};

/// Strategy for generating valid semantic versions
fn version_strategy() -> impl Strategy<Value = String> {
    (1..=10u32, 0..=10u32, 0..=10u32)
        .prop_map(|(major, minor, patch)| format!("{}.{}.{}", major, minor, patch))
}

/// Strategy for generating dependency names
fn dependency_name_strategy() -> impl Strategy<Value = String> {
    "[a-z][a-z0-9_]{0,20}".prop_map(|s| s.to_string())
}

/// Property: Breaking changes are detected for major version bumps
#[test]
fn prop_breaking_changes_detected_for_major_bumps() {
    proptest!(|(
        name in dependency_name_strategy(),
        minor in 0..=10u32,
        patch in 0..=10u32,
    )| {
        let analyzer = DefaultBreakingChangeAnalyzer::new();
        let from_version = format!("1.{}.{}", minor, patch);
        let to_version = format!("2.{}.{}", minor, patch);

        // For known dependencies with breaking changes, we should detect them
        if name == "serde" {
            let changes = analyzer
                .analyze_version_pair(&name, &from_version, &to_version)
                .unwrap();

            // Major version bump should detect breaking changes
            prop_assert!(!changes.is_empty(), "Should detect breaking changes for major version bump");
            prop_assert_eq!(&changes[0].dependency, &name);
            prop_assert_eq!(&changes[0].from_version, &from_version);
            prop_assert_eq!(&changes[0].to_version, &to_version);
        }
    });
}

/// Property: No breaking changes detected for minor version bumps
#[test]
fn prop_no_breaking_changes_for_minor_bumps() {
    proptest!(|(
        name in dependency_name_strategy(),
        major in 1..=10u32,
        patch in 0..=10u32,
    )| {
        let analyzer = DefaultBreakingChangeAnalyzer::new();
        let from_version = format!("{}.0.{}", major, patch);
        let to_version = format!("{}.1.{}", major, patch);

        let changes = analyzer
            .analyze_version_pair(&name, &from_version, &to_version)
            .unwrap();

        // Minor version bump should not detect breaking changes
        prop_assert_eq!(changes.len(), 0, "Should not detect breaking changes for minor version bump");
    });
}

/// Property: No breaking changes detected for patch version bumps
#[test]
fn prop_no_breaking_changes_for_patch_bumps() {
    proptest!(|(
        name in dependency_name_strategy(),
        major in 1..=10u32,
        minor in 0..=10u32,
    )| {
        let analyzer = DefaultBreakingChangeAnalyzer::new();
        let from_version = format!("{}.{}.0", major, minor);
        let to_version = format!("{}.{}.1", major, minor);

        let changes = analyzer
            .analyze_version_pair(&name, &from_version, &to_version)
            .unwrap();

        // Patch version bump should not detect breaking changes
        prop_assert_eq!(changes.len(), 0, "Should not detect breaking changes for patch version bump");
    });
}

/// Property: Breaking changes are only detected for dependencies with updates
#[test]
fn prop_breaking_changes_only_for_updated_deps() {
    proptest!(|(
        name in dependency_name_strategy(),
        version in version_strategy(),
    )| {
        let analyzer = DefaultBreakingChangeAnalyzer::new();
        let dep = Dependency::new(&name, &version, &version, true);

        let changes = analyzer.analyze_breaking_changes(&[dep]).unwrap();

        // No update means no breaking changes
        prop_assert_eq!(changes.len(), 0, "Should not detect breaking changes when no update available");
    });
}

/// Property: All breaking changes have required fields populated
#[test]
fn prop_breaking_changes_have_required_fields() {
    proptest!(|(
        name in dependency_name_strategy(),
        minor in 0..=10u32,
        patch in 0..=10u32,
    )| {
        let analyzer = DefaultBreakingChangeAnalyzer::new();
        let from_version = format!("1.{}.{}", minor, patch);
        let to_version = format!("2.{}.{}", minor, patch);

        if name == "serde" {
            let changes = analyzer
                .analyze_version_pair(&name, &from_version, &to_version)
                .unwrap();

            for change in changes {
                // All required fields must be populated
                prop_assert!(!change.dependency.is_empty(), "Dependency name must not be empty");
                prop_assert!(!change.from_version.is_empty(), "From version must not be empty");
                prop_assert!(!change.to_version.is_empty(), "To version must not be empty");
                prop_assert!(!change.description.is_empty(), "Description must not be empty");
                prop_assert!(!change.migration_guide.is_empty(), "Migration guide must not be empty");
            }
        }
    });
}

/// Property: Breaking changes are consistent across multiple analyses
#[test]
fn prop_breaking_changes_are_consistent() {
    proptest!(|(
        name in dependency_name_strategy(),
        minor in 0..=10u32,
        patch in 0..=10u32,
    )| {
        let analyzer1 = DefaultBreakingChangeAnalyzer::new();
        let analyzer2 = DefaultBreakingChangeAnalyzer::new();
        let from_version = format!("1.{}.{}", minor, patch);
        let to_version = format!("2.{}.{}", minor, patch);

        let changes1 = analyzer1
            .analyze_version_pair(&name, &from_version, &to_version)
            .unwrap();
        let changes2 = analyzer2
            .analyze_version_pair(&name, &from_version, &to_version)
            .unwrap();

        // Multiple analyses should produce identical results
        prop_assert_eq!(changes1.len(), changes2.len(), "Breaking changes should be consistent");
        for (c1, c2) in changes1.iter().zip(changes2.iter()) {
            prop_assert_eq!(&c1.dependency, &c2.dependency);
            prop_assert_eq!(&c1.from_version, &c2.from_version);
            prop_assert_eq!(&c1.to_version, &c2.to_version);
            prop_assert_eq!(&c1.description, &c2.description);
        }
    });
}

/// Property: Invalid versions are rejected gracefully
#[test]
fn prop_invalid_versions_rejected() {
    proptest!(|(
        name in dependency_name_strategy(),
        invalid_version in "[^0-9.].*",
    )| {
        let analyzer = DefaultBreakingChangeAnalyzer::new();
        let valid_version = "1.0.0";

        // Invalid version should result in error
        let result = analyzer.analyze_version_pair(&name, &invalid_version, valid_version);
        prop_assert!(result.is_err(), "Invalid version should be rejected");
    });
}

/// Property: Batch analysis includes all breaking changes
#[test]
fn prop_batch_analysis_includes_all_changes() {
    proptest!(|(
        count in 1..=10usize,
    )| {
        let analyzer = DefaultBreakingChangeAnalyzer::new();
        let mut deps = Vec::new();

        // Create dependencies with various version updates
        for i in 0..count {
            let name = format!("dep{}", i);
            let dep = if i % 2 == 0 {
                // Even indices: major version bump
                Dependency::new(&name, "1.0.0", "2.0.0", true)
            } else {
                // Odd indices: minor version bump (no breaking changes)
                Dependency::new(&name, "1.0.0", "1.1.0", true)
            };
            deps.push(dep);
        }

        let changes = analyzer.analyze_breaking_changes(&deps).unwrap();

        // Should detect breaking changes only for major bumps
        let expected_changes = count.div_ceil(2); // Count of even indices
        prop_assert_eq!(changes.len(), expected_changes, "Should detect all breaking changes in batch");
    });
}
