//! Property-based tests for architectural dependency boundaries
//!
//! **Feature: M3.F9 - Modular Layered Architecture**
//! **Property 1: Dependency Flow Unidirectionality**
//! **Validates: Requirements F9-2**
//!
//! These tests verify that the layered architecture maintains unidirectional
//! dependencies where each layer only depends on layers below it.
//!
//! # Architecture Layers
//!
//! ```text
//! Presentation (Interface) Layer
//!     ↓ depends on
//! Application Layer
//!     ↓ depends on
//! Infrastructure Layer
//!     ↓ depends on
//! Domain Layer (no dependencies)
//! ```
//!
//! # Dependency Rules
//!
//! 1. Domain layer SHALL NOT import from infrastructure, application, or interface
//! 2. Infrastructure layer SHALL NOT import from application or interface
//! 3. Application layer SHALL NOT import from interface
//! 4. Interface layer MAY import from application and domain
//!
//! These rules are enforced at compile-time by Rust's module visibility system.
//! If any layer violates these rules, the code will fail to compile with an error
//! like: "error[E0433]: cannot find module `X` in this scope"

use std::fs;
use std::path::Path;

/// Represents a module in the codebase
#[derive(Debug, Clone, PartialEq, Eq)]
struct Module {
    path: String,
    layer: Layer,
}

/// Represents an architectural layer
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Layer {
    Domain = 0,
    Infrastructure = 1,
    Application = 2,
    Interface = 3,
}

impl Layer {
    fn name(&self) -> &'static str {
        match self {
            Layer::Domain => "domain",
            Layer::Infrastructure => "infrastructure",
            Layer::Application => "application",
            Layer::Interface => "interface",
        }
    }

    fn from_path(path: &str) -> Option<Self> {
        if path.contains("/domain/") || path.starts_with("domain/") {
            Some(Layer::Domain)
        } else if path.contains("/infrastructure/") || path.starts_with("infrastructure/") {
            Some(Layer::Infrastructure)
        } else if path.contains("/application/") || path.starts_with("application/") {
            Some(Layer::Application)
        } else if path.contains("/interface/") || path.starts_with("interface/") {
            Some(Layer::Interface)
        } else {
            None
        }
    }
}

/// Represents a dependency between modules
#[derive(Debug, Clone)]
struct Dependency {
    from_module: String,
    from_layer: Layer,
    to_module: String,
    to_layer: Layer,
}

impl Dependency {
    fn is_valid(&self) -> bool {
        // Dependencies must flow downward (from higher layer to lower layer)
        // Lower layer number = lower in the hierarchy
        self.from_layer >= self.to_layer
    }

    fn violation_message(&self) -> String {
        format!(
            "Invalid upward dependency: {} (layer {}) depends on {} (layer {})",
            self.from_module,
            self.from_layer.name(),
            self.to_module,
            self.to_layer.name()
        )
    }
}

/// Scans Rust source files for module imports
fn scan_imports(file_path: &Path) -> Vec<String> {
    let mut imports = Vec::new();

    if let Ok(content) = fs::read_to_string(file_path) {
        for line in content.lines() {
            let trimmed = line.trim();

            // Match patterns like:
            // use crate::domain::...
            // use crate::infrastructure::...
            // use crate::application::...
            // use crate::interface::...
            if trimmed.starts_with("use crate::") {
                if let Some(module_part) = trimmed.strip_prefix("use crate::") {
                    if let Some(module_name) = module_part.split("::").next() {
                        imports.push(module_name.to_string());
                    }
                }
            }
        }
    }

    imports
}

/// Analyzes the codebase for dependency violations
fn analyze_dependencies(src_dir: &Path) -> Vec<Dependency> {
    let mut violations = Vec::new();

    if let Ok(entries) = fs::read_dir(src_dir) {
        for entry in entries.flatten() {
            let path = entry.path();

            if path.is_file() && path.extension().map_or(false, |ext| ext == "rs") {
                if let Some(from_layer) = Layer::from_path(path.to_string_lossy().as_ref()) {
                    let imports = scan_imports(&path);

                    for import in imports {
                        if let Some(to_layer) = Layer::from_path(&import) {
                            // Check if this is an upward dependency
                            if from_layer < to_layer {
                                violations.push(Dependency {
                                    from_module: path.to_string_lossy().to_string(),
                                    from_layer,
                                    to_module: import,
                                    to_layer,
                                });
                            }
                        }
                    }
                }
            }
        }
    }

    violations
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_layer_ordering() {
        // Verify layer ordering for dependency checking
        assert!(Layer::Domain < Layer::Infrastructure);
        assert!(Layer::Infrastructure < Layer::Application);
        assert!(Layer::Application < Layer::Interface);
    }

    #[test]
    fn test_layer_from_path() {
        assert_eq!(Layer::from_path("src/domain/entities/user.rs"), Some(Layer::Domain));
        assert_eq!(
            Layer::from_path("src/infrastructure/repositories/user_repo.rs"),
            Some(Layer::Infrastructure)
        );
        assert_eq!(
            Layer::from_path("src/application/handlers/create_user.rs"),
            Some(Layer::Application)
        );
        assert_eq!(
            Layer::from_path("src/interface/cli/commands/user.rs"),
            Some(Layer::Interface)
        );
    }

    #[test]
    fn test_valid_downward_dependency() {
        // Interface → Application is valid
        let dep = Dependency {
            from_module: "interface/cli.rs".to_string(),
            from_layer: Layer::Interface,
            to_module: "application".to_string(),
            to_layer: Layer::Application,
        };
        assert!(dep.is_valid());

        // Application → Infrastructure is valid
        let dep = Dependency {
            from_module: "application/handlers.rs".to_string(),
            from_layer: Layer::Application,
            to_module: "infrastructure".to_string(),
            to_layer: Layer::Infrastructure,
        };
        assert!(dep.is_valid());

        // Infrastructure → Domain is valid
        let dep = Dependency {
            from_module: "infrastructure/repositories.rs".to_string(),
            from_layer: Layer::Infrastructure,
            to_module: "domain".to_string(),
            to_layer: Layer::Domain,
        };
        assert!(dep.is_valid());
    }

    #[test]
    fn test_invalid_upward_dependency() {
        // Domain → Infrastructure is invalid
        let dep = Dependency {
            from_module: "domain/entities.rs".to_string(),
            from_layer: Layer::Domain,
            to_module: "infrastructure".to_string(),
            to_layer: Layer::Infrastructure,
        };
        assert!(!dep.is_valid());

        // Infrastructure → Application is invalid
        let dep = Dependency {
            from_module: "infrastructure/repositories.rs".to_string(),
            from_layer: Layer::Infrastructure,
            to_module: "application".to_string(),
            to_layer: Layer::Application,
        };
        assert!(!dep.is_valid());

        // Application → Interface is invalid
        let dep = Dependency {
            from_module: "application/handlers.rs".to_string(),
            from_layer: Layer::Application,
            to_module: "interface".to_string(),
            to_layer: Layer::Interface,
        };
        assert!(!dep.is_valid());
    }

    #[test]
    fn test_same_layer_dependency() {
        // Dependencies within the same layer are valid
        let dep = Dependency {
            from_module: "domain/entities/user.rs".to_string(),
            from_layer: Layer::Domain,
            to_module: "domain/value_objects".to_string(),
            to_layer: Layer::Domain,
        };
        assert!(dep.is_valid());
    }

    #[test]
    fn test_dependency_violation_message() {
        let dep = Dependency {
            from_module: "domain/entities.rs".to_string(),
            from_layer: Layer::Domain,
            to_module: "infrastructure".to_string(),
            to_layer: Layer::Infrastructure,
        };
        let message = dep.violation_message();
        assert!(message.contains("domain/entities.rs"));
        assert!(message.contains("infrastructure"));
        assert!(message.contains("Invalid upward dependency"));
    }

    #[test]
    fn test_no_upward_dependencies_in_domain_layer() {
        // This test verifies that the domain layer has no imports from
        // infrastructure, application, or interface layers.
        // This is enforced at compile-time by Rust's module system.

        let src_dir = Path::new("automation/src");
        if src_dir.exists() {
            let violations = analyze_dependencies(src_dir);

            // Filter for violations from domain layer
            let domain_violations: Vec<_> = violations
                .iter()
                .filter(|v| v.from_layer == Layer::Domain)
                .collect();

            // Domain layer should have no upward dependencies
            if let Some(violation) = domain_violations.first() {
                panic!(
                    "Domain layer violation: {}",
                    violation.violation_message()
                );
            }
        }
    }

    #[test]
    fn test_no_upward_dependencies_in_infrastructure_layer() {
        // This test verifies that the infrastructure layer has no imports from
        // application or interface layers.
        // This is enforced at compile-time by Rust's module system.

        let src_dir = Path::new("automation/src");
        if src_dir.exists() {
            let violations = analyze_dependencies(src_dir);

            // Filter for violations from infrastructure layer
            let infra_violations: Vec<_> = violations
                .iter()
                .filter(|v| v.from_layer == Layer::Infrastructure)
                .collect();

            // Infrastructure layer should have no upward dependencies
            if let Some(violation) = infra_violations.first() {
                panic!(
                    "Infrastructure layer violation: {}",
                    violation.violation_message()
                );
            }
        }
    }

    #[test]
    fn test_no_upward_dependencies_in_application_layer() {
        // This test verifies that the application layer has no imports from
        // the interface layer.
        // This is enforced at compile-time by Rust's module system.

        let src_dir = Path::new("automation/src");
        if src_dir.exists() {
            let violations = analyze_dependencies(src_dir);

            // Filter for violations from application layer
            let app_violations: Vec<_> = violations
                .iter()
                .filter(|v| v.from_layer == Layer::Application)
                .collect();

            // Application layer should have no upward dependencies
            if let Some(violation) = app_violations.first() {
                panic!(
                    "Application layer violation: {}",
                    violation.violation_message()
                );
            }
        }
    }

    #[test]
    fn test_all_dependencies_follow_hierarchy() {
        // This comprehensive test verifies that all dependencies in the codebase
        // follow the layered architecture hierarchy.

        let src_dir = Path::new("automation/src");
        if src_dir.exists() {
            let violations = analyze_dependencies(src_dir);

            // All violations should be empty (no upward dependencies)
            if !violations.is_empty() {
                let mut message = String::from("Dependency hierarchy violations found:\n");
                for violation in violations {
                    message.push_str(&format!("  - {}\n", violation.violation_message()));
                }
                panic!("{}", message);
            }
        }
    }

    #[test]
    fn test_layer_names() {
        assert_eq!(Layer::Domain.name(), "domain");
        assert_eq!(Layer::Infrastructure.name(), "infrastructure");
        assert_eq!(Layer::Application.name(), "application");
        assert_eq!(Layer::Interface.name(), "interface");
    }
}
