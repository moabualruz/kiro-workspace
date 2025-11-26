//! Property-based tests for dependency audit completeness
//!
//! **Feature: f6-dependency-updates, Property 1: Audit Completeness**
//! **Validates: Requirements F6-1.1**
//!
//! Property: For any Rust project with dependencies, scanning SHALL identify
//! all direct and transitive dependencies listed in `Cargo.lock`.

use proptest::prelude::*;
use std::collections::HashMap;
use std::fs;
use tempfile::TempDir;
use workspace_tools::infrastructure::dependency_updates::scanner::{
    CargoLock, CargoLockPackage, CargoManifest, CargoTomlDependency, DefaultDependencyScanner,
    DependencyScanner,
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

/// Property test: All dependencies in Cargo.lock are identified
#[test]
fn prop_all_dependencies_identified() {
    proptest!(|(
        count in 1..=20usize,
        versions in prop::collection::vec(version_strategy(), 1..=20),
    )| {
        let names = unique_names(count);
        let versions = &versions[..count.min(versions.len())];

        // Create a temporary directory for the test project
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let project_dir = temp_dir.path();

        // Create Cargo.toml with some direct dependencies
        let mut direct_deps = HashMap::new();
        if !names.is_empty() {
            direct_deps.insert(
                names[0].clone(),
                CargoTomlDependency {
                    version: Some(versions[0].clone()),
                    features: None,
                },
            );
        }

        let manifest = CargoManifest {
            dependencies: if direct_deps.is_empty() {
                None
            } else {
                Some(direct_deps)
            },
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
            package: if packages.is_empty() {
                None
            } else {
                Some(packages.clone())
            },
        };

        let lock_toml = toml::to_string(&lock).expect("Failed to serialize lock");
        fs::write(project_dir.join("Cargo.lock"), lock_toml)
            .expect("Failed to write Cargo.lock");

        // Scan dependencies
        let scanner = DefaultDependencyScanner::new();
        let scanned_deps = scanner
            .scan_dependencies(project_dir)
            .expect("Failed to scan dependencies");

        // Verify all dependencies were identified
        prop_assert_eq!(
            scanned_deps.len(),
            packages.len(),
            "Expected {} dependencies, found {}",
            packages.len(),
            scanned_deps.len()
        );

        // Verify each dependency is present
        for package in &packages {
            let found = scanned_deps
                .iter()
                .any(|dep| dep.name == package.name && dep.current_version == package.version);
            prop_assert!(
                found,
                "Dependency {} {} not found in scanned results",
                package.name,
                package.version
            );
        }

        // Verify direct dependencies are marked correctly
        if !names.is_empty() {
            let first_dep = scanned_deps
                .iter()
                .find(|dep| dep.name == names[0])
                .expect("First dependency not found");
            prop_assert!(
                first_dep.is_direct,
                "First dependency should be marked as direct"
            );
        }
    });
}

/// Property test: No dependencies are missed
#[test]
fn prop_no_dependencies_missed() {
    proptest!(|(
        count in 5..=20usize,
        versions in prop::collection::vec(version_strategy(), 5..=20),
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

        // Verify count matches
        prop_assert_eq!(scanned_deps.len(), packages.len());

        // Verify all names are present
        let scanned_names: Vec<_> = scanned_deps.iter().map(|d| &d.name).collect();
        for package in &packages {
            prop_assert!(
                scanned_names.contains(&&package.name),
                "Dependency {} was missed",
                package.name
            );
        }
    });
}

/// Property test: Dependency versions are correctly identified
#[test]
fn prop_dependency_versions_correct() {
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

        // Verify each dependency has correct version
        for package in &packages {
            let scanned = scanned_deps
                .iter()
                .find(|dep| dep.name == package.name)
                .unwrap_or_else(|| panic!("Dependency {} not found", package.name));

            prop_assert_eq!(
                &scanned.current_version, &package.version,
                "Version mismatch for {}",
                package.name
            );
        }
    });
}

/// Property test: Scanning is idempotent
#[test]
fn prop_scanning_is_idempotent() {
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

        // Verify results are identical (sort by name for comparison)
        prop_assert_eq!(first_scan.len(), second_scan.len());

        let mut first_sorted = first_scan.clone();
        let mut second_sorted = second_scan.clone();
        first_sorted.sort_by(|a, b| a.name.cmp(&b.name));
        second_sorted.sort_by(|a, b| a.name.cmp(&b.name));

        for (first, second) in first_sorted.iter().zip(second_sorted.iter()) {
            prop_assert_eq!(&first.name, &second.name);
            prop_assert_eq!(&first.current_version, &second.current_version);
            prop_assert_eq!(first.is_direct, second.is_direct);
        }
    });
}
