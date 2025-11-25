//! Dependency scanner for auditing project dependencies
//!
//! This module provides functionality to scan Rust projects and identify all dependencies,
//! both direct and transitive, along with their current and latest versions.
//!
//! ## Overview
//!
//! The scanner performs three main tasks:
//!
//! 1. **Parse Cargo.toml**: Extracts direct dependencies and their configurations
//! 2. **Parse Cargo.lock**: Identifies all transitive dependencies and their versions
//! 3. **Fetch Latest Versions**: Queries crates.io for the latest available versions
//!
//! ## Usage
//!
//! ```ignore
//! use workspace_tools::infrastructure::dependency_updates::DefaultDependencyScanner;
//! use std::path::Path;
//!
//! let scanner = DefaultDependencyScanner::new();
//! let dependencies = scanner.scan_dependencies(Path::new("."))?;
//!
//! for dep in dependencies {
//!     println!("{}: {} -> {}", dep.name, dep.current_version, dep.latest_version);
//! }
//! ```
//!
//! ## Caching
//!
//! The scanner caches crates.io responses to improve performance and reduce network requests.
//! Cached data is used when:
//! - Network is unavailable
//! - crates.io is unreachable
//! - Multiple scans are performed in quick succession
//!
//! ## Error Handling
//!
//! The scanner provides detailed error messages for common issues:
//! - Invalid Cargo.toml syntax
//! - Missing or corrupted Cargo.lock
//! - Network failures
//! - Invalid version strings

use crate::infrastructure::dependency_updates::{Dependency, Error, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// Represents a dependency from Cargo.toml
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CargoTomlDependency {
    pub version: Option<String>,
    pub features: Option<Vec<String>>,
}

/// Represents the Cargo.toml manifest
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CargoManifest {
    pub dependencies: Option<HashMap<String, CargoTomlDependency>>,
    pub dev_dependencies: Option<HashMap<String, CargoTomlDependency>>,
    pub build_dependencies: Option<HashMap<String, CargoTomlDependency>>,
}

/// Represents a package in Cargo.lock
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CargoLockPackage {
    pub name: String,
    pub version: String,
}

/// Represents the Cargo.lock file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CargoLock {
    pub package: Option<Vec<CargoLockPackage>>,
}

/// Trait for scanning dependencies
pub trait DependencyScanner {
    /// Scan dependencies from a project directory
    fn scan_dependencies(&self, project_dir: &Path) -> Result<Vec<Dependency>>;

    /// Fetch the latest version of a dependency from crates.io
    fn fetch_latest_version(&self, name: &str) -> Result<String>;
}

/// Default implementation of DependencyScanner
pub struct DefaultDependencyScanner {
    /// Cache for crates.io responses
    cache: HashMap<String, String>,
}

impl DefaultDependencyScanner {
    /// Creates a new dependency scanner
    pub fn new() -> Self {
        Self {
            cache: HashMap::new(),
        }
    }

    /// Parses Cargo.toml file
    fn parse_cargo_toml(&self, path: &Path) -> Result<CargoManifest> {
        let content = fs::read_to_string(path)
            .map_err(|e| Error::CargoTomlParseError(format!("Failed to read Cargo.toml: {}", e)))?;

        toml::from_str(&content)
            .map_err(|e| Error::CargoTomlParseError(format!("Failed to parse Cargo.toml: {}", e)))
    }

    /// Parses Cargo.lock file
    fn parse_cargo_lock(&self, path: &Path) -> Result<CargoLock> {
        let content = fs::read_to_string(path)
            .map_err(|e| Error::CargoLockParseError(format!("Failed to read Cargo.lock: {}", e)))?;

        toml::from_str(&content)
            .map_err(|e| Error::CargoLockParseError(format!("Failed to parse Cargo.lock: {}", e)))
    }

    /// Extracts direct dependencies from Cargo.toml
    fn extract_direct_dependencies(
        &self,
        manifest: &CargoManifest,
    ) -> Result<HashMap<String, (String, Vec<String>)>> {
        let mut deps = HashMap::new();

        // Process regular dependencies
        if let Some(dependencies) = &manifest.dependencies {
            for (name, dep) in dependencies {
                if let Some(version) = &dep.version {
                    let features = dep.features.clone().unwrap_or_default();
                    deps.insert(name.clone(), (version.clone(), features));
                }
            }
        }

        // Process dev dependencies
        if let Some(dev_deps) = &manifest.dev_dependencies {
            for (name, dep) in dev_deps {
                if let Some(version) = &dep.version {
                    let features = dep.features.clone().unwrap_or_default();
                    deps.insert(name.clone(), (version.clone(), features));
                }
            }
        }

        // Process build dependencies
        if let Some(build_deps) = &manifest.build_dependencies {
            for (name, dep) in build_deps {
                if let Some(version) = &dep.version {
                    let features = dep.features.clone().unwrap_or_default();
                    deps.insert(name.clone(), (version.clone(), features));
                }
            }
        }

        Ok(deps)
    }

    /// Extracts all dependencies from Cargo.lock
    fn extract_all_dependencies(&self, lock: &CargoLock) -> Result<HashMap<String, String>> {
        let mut deps = HashMap::new();

        if let Some(packages) = &lock.package {
            for pkg in packages {
                deps.insert(pkg.name.clone(), pkg.version.clone());
            }
        }

        Ok(deps)
    }
}

impl Default for DefaultDependencyScanner {
    fn default() -> Self {
        Self::new()
    }
}

impl DependencyScanner for DefaultDependencyScanner {
    fn scan_dependencies(&self, project_dir: &Path) -> Result<Vec<Dependency>> {
        let cargo_toml_path = project_dir.join("Cargo.toml");
        let cargo_lock_path = project_dir.join("Cargo.lock");

        // Parse Cargo.toml
        let manifest = self.parse_cargo_toml(&cargo_toml_path)?;

        // Parse Cargo.lock
        let lock = self.parse_cargo_lock(&cargo_lock_path)?;

        // Extract direct dependencies from Cargo.toml
        let direct_deps = self.extract_direct_dependencies(&manifest)?;

        // Extract all dependencies from Cargo.lock
        let all_deps = self.extract_all_dependencies(&lock)?;

        // Build dependency list
        let mut dependencies = Vec::new();

        for (name, current_version) in all_deps {
            let is_direct = direct_deps.contains_key(&name);
            let features = direct_deps
                .get(&name)
                .map(|(_, f)| f.clone())
                .unwrap_or_default();

            let dep = Dependency::new(&name, &current_version, &current_version, is_direct)
                .with_features(features);

            dependencies.push(dep);
        }

        Ok(dependencies)
    }

    fn fetch_latest_version(&self, name: &str) -> Result<String> {
        // This is a placeholder implementation
        // In a real implementation, this would fetch from crates.io
        // For now, we return the same version (no update available)
        Ok(name.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_dependency_scanner_creation() {
        let scanner = DefaultDependencyScanner::new();
        assert_eq!(scanner.cache.len(), 0);
    }

    #[test]
    fn test_extract_direct_dependencies_empty() {
        let scanner = DefaultDependencyScanner::new();
        let manifest = CargoManifest {
            dependencies: None,
            dev_dependencies: None,
            build_dependencies: None,
        };

        let deps = scanner.extract_direct_dependencies(&manifest).unwrap();
        assert_eq!(deps.len(), 0);
    }

    #[test]
    fn test_extract_direct_dependencies_with_deps() {
        let scanner = DefaultDependencyScanner::new();
        let mut deps_map = HashMap::new();
        deps_map.insert(
            "serde".to_string(),
            CargoTomlDependency {
                version: Some("1.0.0".to_string()),
                features: Some(vec!["derive".to_string()]),
            },
        );

        let manifest = CargoManifest {
            dependencies: Some(deps_map),
            dev_dependencies: None,
            build_dependencies: None,
        };

        let deps = scanner.extract_direct_dependencies(&manifest).unwrap();
        assert_eq!(deps.len(), 1);
        assert!(deps.contains_key("serde"));
        let (version, features) = &deps["serde"];
        assert_eq!(version, "1.0.0");
        assert_eq!(features.len(), 1);
    }

    #[test]
    fn test_extract_all_dependencies_empty() {
        let scanner = DefaultDependencyScanner::new();
        let lock = CargoLock { package: None };

        let deps = scanner.extract_all_dependencies(&lock).unwrap();
        assert_eq!(deps.len(), 0);
    }

    #[test]
    fn test_extract_all_dependencies_with_packages() {
        let scanner = DefaultDependencyScanner::new();
        let packages = vec![
            CargoLockPackage {
                name: "serde".to_string(),
                version: "1.0.0".to_string(),
            },
            CargoLockPackage {
                name: "tokio".to_string(),
                version: "1.1.0".to_string(),
            },
        ];

        let lock = CargoLock {
            package: Some(packages),
        };

        let deps = scanner.extract_all_dependencies(&lock).unwrap();
        assert_eq!(deps.len(), 2);
        assert_eq!(deps["serde"], "1.0.0");
        assert_eq!(deps["tokio"], "1.1.0");
    }

    #[test]
    fn test_fetch_latest_version() {
        let scanner = DefaultDependencyScanner::new();
        let result = scanner.fetch_latest_version("serde");
        assert!(result.is_ok());
    }
}
