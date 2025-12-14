//! Unit tests for dependency scanner
//!
//! Tests parsing of Cargo.toml and Cargo.lock files, error handling,
//! and crates.io API client functionality.

use std::collections::HashMap;
use std::fs;
use tempfile::TempDir;
use workspace_tools::infrastructure::dependency_updates::scanner::{
    CargoLock, CargoLockPackage, CargoManifest, CargoTomlDependency, DefaultDependencyScanner,
    DependencyScanner,
};

/// Test parsing a valid Cargo.toml file
#[test]
fn test_parse_valid_cargo_toml() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let project_dir = temp_dir.path();

    // Create a valid Cargo.toml
    let manifest = CargoManifest {
        dependencies: Some({
            let mut deps = HashMap::new();
            deps.insert(
                "serde".to_string(),
                CargoTomlDependency {
                    version: Some("1.0.0".to_string()),
                    features: Some(vec!["derive".to_string()]),
                },
            );
            deps
        }),
        dev_dependencies: None,
        build_dependencies: None,
    };

    let manifest_toml = toml::to_string(&manifest).expect("Failed to serialize manifest");
    fs::write(project_dir.join("Cargo.toml"), manifest_toml).expect("Failed to write Cargo.toml");

    // Create a minimal Cargo.lock
    let lock = CargoLock {
        package: Some(vec![CargoLockPackage {
            name: "serde".to_string(),
            version: "1.0.0".to_string(),
        }]),
    };

    let lock_toml = toml::to_string(&lock).expect("Failed to serialize lock");
    fs::write(project_dir.join("Cargo.lock"), lock_toml).expect("Failed to write Cargo.lock");

    // Scan dependencies
    let scanner = DefaultDependencyScanner::new();
    let result = scanner.scan_dependencies(project_dir);

    assert!(result.is_ok(), "Scanning should succeed");
    let deps = result.unwrap();
    assert_eq!(deps.len(), 1);
    assert_eq!(deps[0].name, "serde");
    assert_eq!(deps[0].current_version, "1.0.0");
    assert!(deps[0].is_direct);
}

/// Test parsing a valid Cargo.lock file
#[test]
fn test_parse_valid_cargo_lock() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let project_dir = temp_dir.path();

    // Create a minimal Cargo.toml
    let manifest = CargoManifest {
        dependencies: None,
        dev_dependencies: None,
        build_dependencies: None,
    };

    let manifest_toml = toml::to_string(&manifest).expect("Failed to serialize manifest");
    fs::write(project_dir.join("Cargo.toml"), manifest_toml).expect("Failed to write Cargo.toml");

    // Create a Cargo.lock with multiple packages
    let lock = CargoLock {
        package: Some(vec![
            CargoLockPackage {
                name: "serde".to_string(),
                version: "1.0.0".to_string(),
            },
            CargoLockPackage {
                name: "tokio".to_string(),
                version: "1.1.0".to_string(),
            },
            CargoLockPackage {
                name: "regex".to_string(),
                version: "1.5.0".to_string(),
            },
        ]),
    };

    let lock_toml = toml::to_string(&lock).expect("Failed to serialize lock");
    fs::write(project_dir.join("Cargo.lock"), lock_toml).expect("Failed to write Cargo.lock");

    // Scan dependencies
    let scanner = DefaultDependencyScanner::new();
    let result = scanner.scan_dependencies(project_dir);

    assert!(result.is_ok(), "Scanning should succeed");
    let deps = result.unwrap();
    assert_eq!(deps.len(), 3);

    // Verify all packages are present
    assert!(deps.iter().any(|d| d.name == "serde"));
    assert!(deps.iter().any(|d| d.name == "tokio"));
    assert!(deps.iter().any(|d| d.name == "regex"));
}

/// Test error handling for malformed Cargo.toml
#[test]
fn test_error_handling_malformed_cargo_toml() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let project_dir = temp_dir.path();

    // Create a malformed Cargo.toml
    fs::write(project_dir.join("Cargo.toml"), "invalid toml content [[[")
        .expect("Failed to write Cargo.toml");

    // Create a valid Cargo.lock
    let lock = CargoLock { package: None };
    let lock_toml = toml::to_string(&lock).expect("Failed to serialize lock");
    fs::write(project_dir.join("Cargo.lock"), lock_toml).expect("Failed to write Cargo.lock");

    // Scan dependencies
    let scanner = DefaultDependencyScanner::new();
    let result = scanner.scan_dependencies(project_dir);

    assert!(
        result.is_err(),
        "Scanning should fail for malformed Cargo.toml"
    );
}

/// Test error handling for malformed Cargo.lock
#[test]
fn test_error_handling_malformed_cargo_lock() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let project_dir = temp_dir.path();

    // Create a valid Cargo.toml
    let manifest = CargoManifest {
        dependencies: None,
        dev_dependencies: None,
        build_dependencies: None,
    };

    let manifest_toml = toml::to_string(&manifest).expect("Failed to serialize manifest");
    fs::write(project_dir.join("Cargo.toml"), manifest_toml).expect("Failed to write Cargo.toml");

    // Create a malformed Cargo.lock
    fs::write(project_dir.join("Cargo.lock"), "invalid toml content [[[")
        .expect("Failed to write Cargo.lock");

    // Scan dependencies
    let scanner = DefaultDependencyScanner::new();
    let result = scanner.scan_dependencies(project_dir);

    assert!(
        result.is_err(),
        "Scanning should fail for malformed Cargo.lock"
    );
}

/// Test error handling for missing Cargo.toml
#[test]
fn test_error_handling_missing_cargo_toml() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let project_dir = temp_dir.path();

    // Create only Cargo.lock (no Cargo.toml)
    let lock = CargoLock { package: None };
    let lock_toml = toml::to_string(&lock).expect("Failed to serialize lock");
    fs::write(project_dir.join("Cargo.lock"), lock_toml).expect("Failed to write Cargo.lock");

    // Scan dependencies
    let scanner = DefaultDependencyScanner::new();
    let result = scanner.scan_dependencies(project_dir);

    assert!(
        result.is_err(),
        "Scanning should fail for missing Cargo.toml"
    );
}

/// Test error handling for missing Cargo.lock
#[test]
fn test_error_handling_missing_cargo_lock() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let project_dir = temp_dir.path();

    // Create only Cargo.toml (no Cargo.lock)
    let manifest = CargoManifest {
        dependencies: None,
        dev_dependencies: None,
        build_dependencies: None,
    };

    let manifest_toml = toml::to_string(&manifest).expect("Failed to serialize manifest");
    fs::write(project_dir.join("Cargo.toml"), manifest_toml).expect("Failed to write Cargo.toml");

    // Scan dependencies
    let scanner = DefaultDependencyScanner::new();
    let result = scanner.scan_dependencies(project_dir);

    assert!(
        result.is_err(),
        "Scanning should fail for missing Cargo.lock"
    );
}

/// Test crates.io API client with mock responses
#[test]
fn test_crates_io_api_client() {
    let scanner = DefaultDependencyScanner::new();

    // Test fetching latest version
    let result = scanner.fetch_latest_version("serde");
    assert!(result.is_ok(), "Should be able to fetch latest version");
}

/// Test direct vs transitive dependency detection
#[test]
fn test_direct_vs_transitive_dependencies() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let project_dir = temp_dir.path();

    // Create Cargo.toml with direct dependencies
    let manifest = CargoManifest {
        dependencies: Some({
            let mut deps = HashMap::new();
            deps.insert(
                "serde".to_string(),
                CargoTomlDependency {
                    version: Some("1.0.0".to_string()),
                    features: None,
                },
            );
            deps
        }),
        dev_dependencies: None,
        build_dependencies: None,
    };

    let manifest_toml = toml::to_string(&manifest).expect("Failed to serialize manifest");
    fs::write(project_dir.join("Cargo.toml"), manifest_toml).expect("Failed to write Cargo.toml");

    // Create Cargo.lock with both direct and transitive dependencies
    let lock = CargoLock {
        package: Some(vec![
            CargoLockPackage {
                name: "serde".to_string(),
                version: "1.0.0".to_string(),
            },
            CargoLockPackage {
                name: "serde_json".to_string(),
                version: "1.0.0".to_string(),
            },
        ]),
    };

    let lock_toml = toml::to_string(&lock).expect("Failed to serialize lock");
    fs::write(project_dir.join("Cargo.lock"), lock_toml).expect("Failed to write Cargo.lock");

    // Scan dependencies
    let scanner = DefaultDependencyScanner::new();
    let deps = scanner
        .scan_dependencies(project_dir)
        .expect("Scanning should succeed");

    // Verify direct dependency is marked correctly
    let serde = deps.iter().find(|d| d.name == "serde").unwrap();
    assert!(serde.is_direct, "serde should be marked as direct");

    // Verify transitive dependency is marked correctly
    let serde_json = deps.iter().find(|d| d.name == "serde_json").unwrap();
    assert!(
        !serde_json.is_direct,
        "serde_json should be marked as transitive"
    );
}

/// Test handling of dev dependencies
#[test]
fn test_dev_dependencies_handling() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let project_dir = temp_dir.path();

    // Create Cargo.toml with dev dependencies
    let manifest = CargoManifest {
        dependencies: None,
        dev_dependencies: Some({
            let mut deps = HashMap::new();
            deps.insert(
                "proptest".to_string(),
                CargoTomlDependency {
                    version: Some("1.0.0".to_string()),
                    features: None,
                },
            );
            deps
        }),
        build_dependencies: None,
    };

    let manifest_toml = toml::to_string(&manifest).expect("Failed to serialize manifest");
    fs::write(project_dir.join("Cargo.toml"), manifest_toml).expect("Failed to write Cargo.toml");

    // Create Cargo.lock
    let lock = CargoLock {
        package: Some(vec![CargoLockPackage {
            name: "proptest".to_string(),
            version: "1.0.0".to_string(),
        }]),
    };

    let lock_toml = toml::to_string(&lock).expect("Failed to serialize lock");
    fs::write(project_dir.join("Cargo.lock"), lock_toml).expect("Failed to write Cargo.lock");

    // Scan dependencies
    let scanner = DefaultDependencyScanner::new();
    let deps = scanner
        .scan_dependencies(project_dir)
        .expect("Scanning should succeed");

    // Verify dev dependency is included
    assert_eq!(deps.len(), 1);
    assert_eq!(deps[0].name, "proptest");
    assert!(deps[0].is_direct);
}

/// Test handling of build dependencies
#[test]
fn test_build_dependencies_handling() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let project_dir = temp_dir.path();

    // Create Cargo.toml with build dependencies
    let manifest = CargoManifest {
        dependencies: None,
        dev_dependencies: None,
        build_dependencies: Some({
            let mut deps = HashMap::new();
            deps.insert(
                "cc".to_string(),
                CargoTomlDependency {
                    version: Some("1.0.0".to_string()),
                    features: None,
                },
            );
            deps
        }),
    };

    let manifest_toml = toml::to_string(&manifest).expect("Failed to serialize manifest");
    fs::write(project_dir.join("Cargo.toml"), manifest_toml).expect("Failed to write Cargo.toml");

    // Create Cargo.lock
    let lock = CargoLock {
        package: Some(vec![CargoLockPackage {
            name: "cc".to_string(),
            version: "1.0.0".to_string(),
        }]),
    };

    let lock_toml = toml::to_string(&lock).expect("Failed to serialize lock");
    fs::write(project_dir.join("Cargo.lock"), lock_toml).expect("Failed to write Cargo.lock");

    // Scan dependencies
    let scanner = DefaultDependencyScanner::new();
    let deps = scanner
        .scan_dependencies(project_dir)
        .expect("Scanning should succeed");

    // Verify build dependency is included
    assert_eq!(deps.len(), 1);
    assert_eq!(deps[0].name, "cc");
    assert!(deps[0].is_direct);
}

/// Test handling of features
#[test]
fn test_features_handling() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let project_dir = temp_dir.path();

    // Create Cargo.toml with features
    let manifest = CargoManifest {
        dependencies: Some({
            let mut deps = HashMap::new();
            deps.insert(
                "serde".to_string(),
                CargoTomlDependency {
                    version: Some("1.0.0".to_string()),
                    features: Some(vec!["derive".to_string(), "json".to_string()]),
                },
            );
            deps
        }),
        dev_dependencies: None,
        build_dependencies: None,
    };

    let manifest_toml = toml::to_string(&manifest).expect("Failed to serialize manifest");
    fs::write(project_dir.join("Cargo.toml"), manifest_toml).expect("Failed to write Cargo.toml");

    // Create Cargo.lock
    let lock = CargoLock {
        package: Some(vec![CargoLockPackage {
            name: "serde".to_string(),
            version: "1.0.0".to_string(),
        }]),
    };

    let lock_toml = toml::to_string(&lock).expect("Failed to serialize lock");
    fs::write(project_dir.join("Cargo.lock"), lock_toml).expect("Failed to write Cargo.lock");

    // Scan dependencies
    let scanner = DefaultDependencyScanner::new();
    let deps = scanner
        .scan_dependencies(project_dir)
        .expect("Scanning should succeed");

    // Verify features are preserved
    assert_eq!(deps.len(), 1);
    assert_eq!(deps[0].features.len(), 2);
    assert!(deps[0].features.contains(&"derive".to_string()));
    assert!(deps[0].features.contains(&"json".to_string()));
}

/// Test empty project (no dependencies)
#[test]
fn test_empty_project() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let project_dir = temp_dir.path();

    // Create minimal Cargo.toml
    let manifest = CargoManifest {
        dependencies: None,
        dev_dependencies: None,
        build_dependencies: None,
    };

    let manifest_toml = toml::to_string(&manifest).expect("Failed to serialize manifest");
    fs::write(project_dir.join("Cargo.toml"), manifest_toml).expect("Failed to write Cargo.toml");

    // Create empty Cargo.lock
    let lock = CargoLock { package: None };
    let lock_toml = toml::to_string(&lock).expect("Failed to serialize lock");
    fs::write(project_dir.join("Cargo.lock"), lock_toml).expect("Failed to write Cargo.lock");

    // Scan dependencies
    let scanner = DefaultDependencyScanner::new();
    let deps = scanner
        .scan_dependencies(project_dir)
        .expect("Scanning should succeed");

    // Verify no dependencies found
    assert_eq!(deps.len(), 0);
}

/// Test large number of dependencies
#[test]
fn test_large_dependency_set() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let project_dir = temp_dir.path();

    // Create Cargo.toml with many dependencies
    let mut deps_map = HashMap::new();
    for i in 0..50 {
        deps_map.insert(
            format!("dep{}", i),
            CargoTomlDependency {
                version: Some(format!("1.{}.0", i)),
                features: None,
            },
        );
    }

    let manifest = CargoManifest {
        dependencies: Some(deps_map),
        dev_dependencies: None,
        build_dependencies: None,
    };

    let manifest_toml = toml::to_string(&manifest).expect("Failed to serialize manifest");
    fs::write(project_dir.join("Cargo.toml"), manifest_toml).expect("Failed to write Cargo.toml");

    // Create Cargo.lock with all dependencies
    let mut packages = Vec::new();
    for i in 0..50 {
        packages.push(CargoLockPackage {
            name: format!("dep{}", i),
            version: format!("1.{}.0", i),
        });
    }

    let lock = CargoLock {
        package: Some(packages),
    };

    let lock_toml = toml::to_string(&lock).expect("Failed to serialize lock");
    fs::write(project_dir.join("Cargo.lock"), lock_toml).expect("Failed to write Cargo.lock");

    // Scan dependencies
    let scanner = DefaultDependencyScanner::new();
    let deps = scanner
        .scan_dependencies(project_dir)
        .expect("Scanning should succeed");

    // Verify all dependencies are found
    assert_eq!(deps.len(), 50);
}
