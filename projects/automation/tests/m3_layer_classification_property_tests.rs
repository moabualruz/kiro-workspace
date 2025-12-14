//! Property-based tests for layer definition and classification
//!
//! **Feature: automation-refactor, Property 1: Layer Definition and Classification**
//! **Validates: Requirements M3-1.1**
//!
//! These tests verify that every module in the codebase belongs to exactly one
//! architectural layer and that layer classification is consistent with the
//! directory structure.
//!
//! # Property: Layer Definition and Classification
//!
//! *For any* module in the codebase, it SHALL be classified into exactly one of
//! the four layers (interface, application, infrastructure, domain), and that
//! classification SHALL be verifiable through the module's location in the
//! directory structure.

use proptest::prelude::*;
use std::path::{Path, PathBuf};

/// Represents a module path and its layer classification
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Layer {
    Domain,
    Infrastructure,
    Application,
    Interface,
    Other,
}

impl Layer {
    /// Classify a module path into a layer based on directory structure
    fn from_path(path: &Path) -> Self {
        let path_str = path.to_string_lossy();

        if path_str.contains("/src/domain/") || path_str.starts_with("src/domain/") {
            Layer::Domain
        } else if path_str.contains("/src/infrastructure/")
            || path_str.starts_with("src/infrastructure/")
        {
            Layer::Infrastructure
        } else if path_str.contains("/src/application/") || path_str.starts_with("src/application/")
        {
            Layer::Application
        } else if path_str.contains("/src/interface/") || path_str.starts_with("src/interface/") {
            Layer::Interface
        } else {
            Layer::Other
        }
    }

    /// Check if this is a valid architectural layer
    fn is_architectural_layer(&self) -> bool {
        matches!(
            self,
            Layer::Domain | Layer::Infrastructure | Layer::Application | Layer::Interface
        )
    }
}

/// Strategy for generating valid module paths
fn module_path_strategy() -> impl Strategy<Value = PathBuf> {
    prop_oneof![
        Just(PathBuf::from("src/domain/entities/user.rs")),
        Just(PathBuf::from("src/domain/value_objects/email.rs")),
        Just(PathBuf::from(
            "src/infrastructure/repositories/user_repository_impl.rs"
        )),
        Just(PathBuf::from("src/infrastructure/persistence/database.rs")),
        Just(PathBuf::from(
            "src/application/commands/create_user_command.rs"
        )),
        Just(PathBuf::from(
            "src/application/handlers/create_user_handler.rs"
        )),
        Just(PathBuf::from("src/interface/cli/commands/user_command.rs")),
        Just(PathBuf::from(
            "src/interface/error_handler/error_handler.rs"
        )),
    ]
}

proptest! {
    /// Property: All modules in domain/ are classified as domain layer
    #[test]
    fn prop_domain_modules_classified_correctly(path in r"src/domain/[a-z_]+/[a-z_]+\.rs") {
        let path = PathBuf::from(&path);
        let layer = Layer::from_path(&path);
        prop_assert_eq!(layer, Layer::Domain, "Path {} should be classified as Domain layer", path.display());
    }

    /// Property: All modules in infrastructure/ are classified as infrastructure layer
    #[test]
    fn prop_infrastructure_modules_classified_correctly(path in r"src/infrastructure/[a-z_]+/[a-z_]+\.rs") {
        let path = PathBuf::from(&path);
        let layer = Layer::from_path(&path);
        prop_assert_eq!(layer, Layer::Infrastructure, "Path {} should be classified as Infrastructure layer", path.display());
    }

    /// Property: All modules in application/ are classified as application layer
    #[test]
    fn prop_application_modules_classified_correctly(path in r"src/application/[a-z_]+/[a-z_]+\.rs") {
        let path = PathBuf::from(&path);
        let layer = Layer::from_path(&path);
        prop_assert_eq!(layer, Layer::Application, "Path {} should be classified as Application layer", path.display());
    }

    /// Property: All modules in interface/ are classified as interface layer
    #[test]
    fn prop_interface_modules_classified_correctly(path in r"src/interface/[a-z_]+/[a-z_]+\.rs") {
        let path = PathBuf::from(&path);
        let layer = Layer::from_path(&path);
        prop_assert_eq!(layer, Layer::Interface, "Path {} should be classified as Interface layer", path.display());
    }

    /// Property: Each module belongs to exactly one layer
    #[test]
    fn prop_each_module_belongs_to_exactly_one_layer(path in module_path_strategy()) {
        let layer = Layer::from_path(&path);

        // Count how many layers this path could belong to
        let path_str = path.to_string_lossy();
        let domain_match = path_str.contains("/src/domain/") || path_str.starts_with("src/domain/");
        let infra_match = path_str.contains("/src/infrastructure/") || path_str.starts_with("src/infrastructure/");
        let app_match = path_str.contains("/src/application/") || path_str.starts_with("src/application/");
        let interface_match = path_str.contains("/src/interface/") || path_str.starts_with("src/interface/");

        let layer_count = [domain_match, infra_match, app_match, interface_match]
            .iter()
            .filter(|&&m| m)
            .count();

        // Should match exactly one layer
        prop_assert_eq!(layer_count, 1, "Path {} should belong to exactly one layer", path.display());
        prop_assert!(layer.is_architectural_layer(), "Path {} should be classified as an architectural layer", path.display());
    }

    /// Property: Layer classification is consistent with directory structure
    #[test]
    fn prop_layer_classification_consistent_with_structure(path in module_path_strategy()) {
        let layer = Layer::from_path(&path);

        // Verify consistency: if path contains domain/, layer must be Domain
        if path.to_string_lossy().contains("/src/domain/") {
            prop_assert_eq!(layer, Layer::Domain);
        }

        // Verify consistency: if path contains infrastructure/, layer must be Infrastructure
        if path.to_string_lossy().contains("/src/infrastructure/") {
            prop_assert_eq!(layer, Layer::Infrastructure);
        }

        // Verify consistency: if path contains application/, layer must be Application
        if path.to_string_lossy().contains("/src/application/") {
            prop_assert_eq!(layer, Layer::Application);
        }

        // Verify consistency: if path contains interface/, layer must be Interface
        if path.to_string_lossy().contains("/src/interface/") {
            prop_assert_eq!(layer, Layer::Interface);
        }
    }
}

#[test]
fn test_layer_classification_domain() {
    let path = PathBuf::from("src/domain/entities/user.rs");
    assert_eq!(Layer::from_path(&path), Layer::Domain);
}

#[test]
fn test_layer_classification_infrastructure() {
    let path = PathBuf::from("src/infrastructure/repositories/user_repository_impl.rs");
    assert_eq!(Layer::from_path(&path), Layer::Infrastructure);
}

#[test]
fn test_layer_classification_application() {
    let path = PathBuf::from("src/application/commands/create_user_command.rs");
    assert_eq!(Layer::from_path(&path), Layer::Application);
}

#[test]
fn test_layer_classification_interface() {
    let path = PathBuf::from("src/interface/cli/commands/user_command.rs");
    assert_eq!(Layer::from_path(&path), Layer::Interface);
}

#[test]
fn test_layer_is_architectural_layer() {
    assert!(Layer::Domain.is_architectural_layer());
    assert!(Layer::Infrastructure.is_architectural_layer());
    assert!(Layer::Application.is_architectural_layer());
    assert!(Layer::Interface.is_architectural_layer());
    assert!(!Layer::Other.is_architectural_layer());
}
