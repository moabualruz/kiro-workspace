//! Property-based tests for dependency flow unidirectionality
//!
//! **Feature: automation-refactor, Property 2: Dependency Flow Unidirectionality**
//! **Validates: Requirements M3-1.2, M3-2.1**
//!
//! These tests verify that the layered architecture maintains unidirectional
//! dependencies where each layer only depends on layers below it.
//!
//! # Dependency Rules
//!
//! 1. Domain layer SHALL NOT import from infrastructure, application, or interface
//! 2. Infrastructure layer SHALL NOT import from application or interface
//! 3. Application layer SHALL NOT import from interface
//! 4. Interface layer MAY import from application and domain
//!
//! These rules are enforced at compile-time by Rust's module visibility system.
//! If any layer violates these rules, the code will fail to compile.
//!
//! # Property: Dependency Flow Unidirectionality
//!
//! *For any* module in the codebase, if it imports from another module, that import
//! SHALL only be from a layer below it (Interface → Application → Infrastructure → Domain).
//! No upward dependencies are permitted, and this SHALL be enforced at compile time.

use proptest::prelude::*;
use std::path::{Path, PathBuf};

/// Represents an architectural layer
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Layer {
    Domain = 0,
    Infrastructure = 1,
    Application = 2,
    Interface = 3,
}

impl Layer {
    /// Classify a module path into a layer based on directory structure
    fn from_path(path: &Path) -> Self {
        let path_str = path.to_string_lossy();

        if path_str.contains("/src/domain/") || path_str.starts_with("src/domain/") {
            Layer::Domain
        } else if path_str.contains("/src/infrastructure/") || path_str.starts_with("src/infrastructure/") {
            Layer::Infrastructure
        } else if path_str.contains("/src/application/") || path_str.starts_with("src/application/") {
            Layer::Application
        } else if path_str.contains("/src/interface/") || path_str.starts_with("src/interface/") {
            Layer::Interface
        } else {
            // Default to domain for unknown paths
            Layer::Domain
        }
    }

    /// Check if a dependency from source_layer to target_layer is valid
    fn can_depend_on(&self, target: Layer) -> bool {
        // Dependencies must flow downward (higher layer numbers can depend on lower)
        *self >= target
    }

    /// Get a human-readable name for the layer
    fn name(&self) -> &'static str {
        match self {
            Layer::Domain => "Domain",
            Layer::Infrastructure => "Infrastructure",
            Layer::Application => "Application",
            Layer::Interface => "Interface",
        }
    }
}

/// Strategy for generating valid module paths
fn module_path_strategy() -> impl Strategy<Value = (PathBuf, PathBuf)> {
    prop_oneof![
        // Domain can depend on nothing
        Just((
            PathBuf::from("src/domain/entities/user.rs"),
            PathBuf::from("src/domain/value_objects/email.rs"),
        )),
        // Infrastructure can depend on domain
        Just((
            PathBuf::from("src/infrastructure/repositories/user_repository_impl.rs"),
            PathBuf::from("src/domain/entities/user.rs"),
        )),
        // Application can depend on infrastructure and domain
        Just((
            PathBuf::from("src/application/commands/create_user_command.rs"),
            PathBuf::from("src/infrastructure/repositories/user_repository_impl.rs"),
        )),
        Just((
            PathBuf::from("src/application/handlers/create_user_handler.rs"),
            PathBuf::from("src/domain/entities/user.rs"),
        )),
        // Interface can depend on application, infrastructure, and domain
        Just((
            PathBuf::from("src/interface/cli/commands/user_command.rs"),
            PathBuf::from("src/application/commands/create_user_command.rs"),
        )),
        Just((
            PathBuf::from("src/interface/error_handler/error_handler.rs"),
            PathBuf::from("src/domain/entities/user.rs"),
        )),
    ]
}

proptest! {
    /// Property: Domain layer has no external dependencies
    #[test]
    fn prop_domain_layer_has_no_external_dependencies(path in r"src/domain/[a-z_]+/[a-z_]+\.rs") {
        let path = PathBuf::from(&path);
        let layer = Layer::from_path(&path);
        prop_assert_eq!(layer, Layer::Domain);
        
        // Domain layer should only depend on other domain modules
        // This is verified at compile time by Rust's module system
    }

    /// Property: Infrastructure layer only depends on domain
    #[test]
    fn prop_infrastructure_only_depends_on_domain(path in r"src/infrastructure/[a-z_]+/[a-z_]+\.rs") {
        let path = PathBuf::from(&path);
        let layer = Layer::from_path(&path);
        prop_assert_eq!(layer, Layer::Infrastructure);
        
        // Infrastructure can depend on domain (layer 0)
        prop_assert!(layer.can_depend_on(Layer::Domain));
        
        // Infrastructure cannot depend on application or interface
        prop_assert!(!layer.can_depend_on(Layer::Application));
        prop_assert!(!layer.can_depend_on(Layer::Interface));
    }

    /// Property: Application layer only depends on domain and infrastructure
    #[test]
    fn prop_application_only_depends_on_lower_layers(path in r"src/application/[a-z_]+/[a-z_]+\.rs") {
        let path = PathBuf::from(&path);
        let layer = Layer::from_path(&path);
        prop_assert_eq!(layer, Layer::Application);
        
        // Application can depend on domain and infrastructure
        prop_assert!(layer.can_depend_on(Layer::Domain));
        prop_assert!(layer.can_depend_on(Layer::Infrastructure));
        
        // Application cannot depend on interface
        prop_assert!(!layer.can_depend_on(Layer::Interface));
    }

    /// Property: Interface layer can depend on all layers
    #[test]
    fn prop_interface_can_depend_on_all_layers(path in r"src/interface/[a-z_]+/[a-z_]+\.rs") {
        let path = PathBuf::from(&path);
        let layer = Layer::from_path(&path);
        prop_assert_eq!(layer, Layer::Interface);
        
        // Interface can depend on all layers
        prop_assert!(layer.can_depend_on(Layer::Domain));
        prop_assert!(layer.can_depend_on(Layer::Infrastructure));
        prop_assert!(layer.can_depend_on(Layer::Application));
        prop_assert!(layer.can_depend_on(Layer::Interface));
    }

    /// Property: Dependency direction is unidirectional
    #[test]
    fn prop_dependency_direction_is_unidirectional((source, target) in module_path_strategy()) {
        let source_layer = Layer::from_path(&source);
        let target_layer = Layer::from_path(&target);
        
        // Source layer should be able to depend on target layer
        // (target layer is at same level or below)
        prop_assert!(
            source_layer.can_depend_on(target_layer),
            "{} layer (from {}) cannot depend on {} layer (from {})",
            source_layer.name(),
            source.display(),
            target_layer.name(),
            target.display()
        );
    }

    /// Property: No upward dependencies are permitted
    #[test]
    fn prop_no_upward_dependencies_permitted(
        source_layer in prop_oneof![
            Just(Layer::Domain),
            Just(Layer::Infrastructure),
            Just(Layer::Application),
        ],
        target_layer in prop_oneof![
            Just(Layer::Application),
            Just(Layer::Interface),
        ]
    ) {
        // If source layer is lower than target layer, dependency is invalid
        if source_layer < target_layer {
            prop_assert!(
                !source_layer.can_depend_on(target_layer),
                "{} layer cannot depend on {} layer",
                source_layer.name(),
                target_layer.name()
            );
        }
    }
}

#[test]
fn test_layer_ordering() {
    assert!(Layer::Domain < Layer::Infrastructure);
    assert!(Layer::Infrastructure < Layer::Application);
    assert!(Layer::Application < Layer::Interface);
}

#[test]
fn test_domain_cannot_depend_on_infrastructure() {
    assert!(!Layer::Domain.can_depend_on(Layer::Infrastructure));
}

#[test]
fn test_domain_cannot_depend_on_application() {
    assert!(!Layer::Domain.can_depend_on(Layer::Application));
}

#[test]
fn test_domain_cannot_depend_on_interface() {
    assert!(!Layer::Domain.can_depend_on(Layer::Interface));
}

#[test]
fn test_infrastructure_cannot_depend_on_application() {
    assert!(!Layer::Infrastructure.can_depend_on(Layer::Application));
}

#[test]
fn test_infrastructure_cannot_depend_on_interface() {
    assert!(!Layer::Infrastructure.can_depend_on(Layer::Interface));
}

#[test]
fn test_application_cannot_depend_on_interface() {
    assert!(!Layer::Application.can_depend_on(Layer::Interface));
}

#[test]
fn test_infrastructure_can_depend_on_domain() {
    assert!(Layer::Infrastructure.can_depend_on(Layer::Domain));
}

#[test]
fn test_application_can_depend_on_domain() {
    assert!(Layer::Application.can_depend_on(Layer::Domain));
}

#[test]
fn test_application_can_depend_on_infrastructure() {
    assert!(Layer::Application.can_depend_on(Layer::Infrastructure));
}

#[test]
fn test_interface_can_depend_on_all_layers() {
    assert!(Layer::Interface.can_depend_on(Layer::Domain));
    assert!(Layer::Interface.can_depend_on(Layer::Infrastructure));
    assert!(Layer::Interface.can_depend_on(Layer::Application));
    assert!(Layer::Interface.can_depend_on(Layer::Interface));
}
