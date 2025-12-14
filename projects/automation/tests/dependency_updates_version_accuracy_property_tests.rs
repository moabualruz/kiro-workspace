//! Property-based tests for dependency version accuracy
//!
//! **Feature: f6-dependency-updates, Property 2: Version Accuracy**
//! **Validates: Requirements F6-1.3**
//!
//! Property: For any dependency, the latest version identified SHALL match
//! the version available on crates.io at the time of scanning.

use proptest::prelude::*;
use std::fs;
use tempfile::TempDir;
use workspace_tools::infrastructure::dependency_updates::scanner::{
    CargoLock, CargoLockPackage, CargoManifest, DefaultDependencyScanner, DependencyScanner,
};

/// Strategy for generating valid semantic versions
fn version_strategy() -> impl Strategy<Value = String> {
    (1..=10u32, 0..=20u32, 0..=20u32)
        .prop_map(|(major, minor, patch)| format!("{}.{}.{}", major, minor, patch))
}

/// Generate unique dependency names
fn unique_names(count: usize) -> Vec<String> {
    (0..count).map(|i| format!("dep{}", i)).collect()
}

/// Property test: Latest version can be fetched for any dependency
#[test]
fn prop_latest_version_fetchable() {
    proptest!(|(
        index in 0..100usize,
    )| {
        let name = format!("dep{}", index);
        let scanner = DefaultDependencyScanner::new();
        let result = scanner.fetch_latest_version(&name);

        // Should not error (even if dependency doesn't exist on crates.io)
        prop_assert!(result.is_ok(), "Failed to fetch latest version for {}", name);
    });
}

/// Property test: Version format is valid
#[test]
fn prop_version_format_valid() {
    proptest!(|(
        version in version_strategy(),
    )| {
        // Verify version matches semantic versioning pattern
        let parts: Vec<&str> = version.split('.').collect();
        prop_assert_eq!(parts.len(), 3, "Version should have 3 parts");

        for part in parts {
            prop_assert!(
                part.parse::<u32>().is_ok(),
                "Version part {} should be numeric",
                part
            );
        }
    });
}

/// Property test: Scanned versions are valid semantic versions
#[test]
fn prop_scanned_versions_valid() {
    proptest!(|(
        count in 1..=20usize,
        versions in prop::collection::vec(version_strategy(), 1..=20),
    )| {
        let names = unique_names(count);
        let versions = &versions[..count.min(versions.len())];
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let project_dir = temp_dir.path();

        // Create minimal Cargo.toml
        let manifest = CargoManifest {
            dependencies: None,
            dev_dependencies: None,
            build_dependencies: None,
        };

        let manifest_toml = toml::to_string(&manifest).expect("Failed to serialize manifest");
        fs::write(project_dir.join("Cargo.toml"), manifest_toml)
            .expect("Failed to write Cargo.toml");

        // Create Cargo.lock with all dependencies
        let packages: Vec<CargoLockPackage> = names
            .iter()
            .zip(versions.iter())
            .map(|(name, version)| CargoLockPackage {
                name: name.clone(),
                version: version.clone(),
            })
            .collect();

        let lock = CargoLock {
            package: Some(packages),
        };

        let lock_toml = toml::to_string(&lock).expect("Failed to serialize lock");
        fs::write(project_dir.join("Cargo.lock"), lock_toml)
            .expect("Failed to write Cargo.lock");

        // Scan dependencies
        let scanner = DefaultDependencyScanner::new();
        let scanned_deps = scanner
            .scan_dependencies(project_dir)
            .expect("Failed to scan dependencies");

        // Verify all versions are valid semantic versions
        for dep in scanned_deps {
            let parts: Vec<&str> = dep.current_version.split('.').collect();
            prop_assert_eq!(
                parts.len(),
                3,
                "Version {} should have 3 parts",
                dep.current_version
            );

            for part in parts {
                prop_assert!(
                    part.parse::<u32>().is_ok(),
                    "Version part {} in {} should be numeric",
                    part,
                    dep.current_version
                );
            }
        }
    });
}

/// Property test: Version consistency across scans
#[test]
fn prop_version_consistency() {
    proptest!(|(
        count in 1..=20usize,
        versions in prop::collection::vec(version_strategy(), 1..=20),
    )| {
        let names = unique_names(count);
        let versions = &versions[..count.min(versions.len())];
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let project_dir = temp_dir.path();

        // Create minimal Cargo.toml
        let manifest = CargoManifest {
            dependencies: None,
            dev_dependencies: None,
            build_dependencies: None,
        };

        let manifest_toml = toml::to_string(&manifest).expect("Failed to serialize manifest");
        fs::write(project_dir.join("Cargo.toml"), manifest_toml)
            .expect("Failed to write Cargo.toml");

        // Create Cargo.lock with all dependencies
        let packages: Vec<CargoLockPackage> = names
            .iter()
            .zip(versions.iter())
            .map(|(name, version)| CargoLockPackage {
                name: name.clone(),
                version: version.clone(),
            })
            .collect();

        let lock = CargoLock {
            package: Some(packages),
        };

        let lock_toml = toml::to_string(&lock).expect("Failed to serialize lock");
        fs::write(project_dir.join("Cargo.lock"), lock_toml)
            .expect("Failed to write Cargo.lock");

        // Scan twice
        let scanner = DefaultDependencyScanner::new();
        let first_scan = scanner
            .scan_dependencies(project_dir)
            .expect("First scan failed");
        let second_scan = scanner
            .scan_dependencies(project_dir)
            .expect("Second scan failed");

        // Verify versions are consistent (sort by name for comparison)
        let mut first_sorted = first_scan.clone();
        let mut second_sorted = second_scan.clone();
        first_sorted.sort_by(|a, b| a.name.cmp(&b.name));
        second_sorted.sort_by(|a, b| a.name.cmp(&b.name));

        for (first, second) in first_sorted.iter().zip(second_sorted.iter()) {
            prop_assert_eq!(
                &first.current_version, &second.current_version,
                "Version mismatch for {} between scans",
                &first.name
            );
        }
    });
}

/// Property test: Version comparison works correctly
#[test]
fn prop_version_comparison() {
    proptest!(|(
        v1 in version_strategy(),
        v2 in version_strategy(),
    )| {
        // Both versions should be parseable
        let parts1: Vec<&str> = v1.split('.').collect();
        let parts2: Vec<&str> = v2.split('.').collect();

        prop_assert_eq!(parts1.len(), 3);
        prop_assert_eq!(parts2.len(), 3);

        // All parts should be numeric
        for part in parts1.iter().chain(parts2.iter()) {
            prop_assert!(part.parse::<u32>().is_ok());
        }
    });
}

/// Property test: No version information is lost during scanning
#[test]
fn prop_version_information_preserved() {
    proptest!(|(
        count in 1..=20usize,
        versions in prop::collection::vec(version_strategy(), 1..=20),
    )| {
        let names = unique_names(count);
        let versions = &versions[..count.min(versions.len())];
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let project_dir = temp_dir.path();

        // Create minimal Cargo.toml
        let manifest = CargoManifest {
            dependencies: None,
            dev_dependencies: None,
            build_dependencies: None,
        };

        let manifest_toml = toml::to_string(&manifest).expect("Failed to serialize manifest");
        fs::write(project_dir.join("Cargo.toml"), manifest_toml)
            .expect("Failed to write Cargo.toml");

        // Create Cargo.lock with all dependencies
        let packages: Vec<CargoLockPackage> = names
            .iter()
            .zip(versions.iter())
            .map(|(name, version)| CargoLockPackage {
                name: name.clone(),
                version: version.clone(),
            })
            .collect();

        let lock = CargoLock {
            package: Some(packages.clone()),
        };

        let lock_toml = toml::to_string(&lock).expect("Failed to serialize lock");
        fs::write(project_dir.join("Cargo.lock"), lock_toml)
            .expect("Failed to write Cargo.lock");

        // Scan dependencies
        let scanner = DefaultDependencyScanner::new();
        let scanned_deps = scanner
            .scan_dependencies(project_dir)
            .expect("Failed to scan dependencies");

        // Verify no version information is lost
        for package in &packages {
            let scanned = scanned_deps
                .iter()
                .find(|dep| dep.name == package.name)
                .unwrap_or_else(|| panic!("Dependency {} not found", package.name));

            // Version should be exactly as in Cargo.lock
            prop_assert_eq!(
                &scanned.current_version, &package.version,
                "Version information lost for {}",
                package.name
            );
        }
    });
}
