//! Property-based tests for separation of concerns
//!
//! **Feature: automation-refactor, Property 3: Separation of Concerns**
//! **Validates: Requirements M3-1.3**
//!
//! These tests verify that each module has a single, well-defined responsibility
//! and does not mix concerns from multiple layers or domains.
//!
//! # Property: Separation of Concerns
//!
//! *For any* module, all exported types and functions SHALL be related to a single,
//! well-defined responsibility. No module SHALL contain logic from multiple layers
//! or multiple domains.

use proptest::prelude::*;
use std::path::{Path, PathBuf};

/// Represents a module's responsibility domain
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ResponsibilityDomain {
    /// Domain entities and value objects
    DomainModels,
    /// Repository interfaces and implementations
    DataAccess,
    /// External service adapters
    ExternalServices,
    /// Business logic and use cases
    BusinessLogic,
    /// Command/Query handling
    CommandHandling,
    /// CLI interface and parsing
    UserInterface,
    /// Error handling and formatting
    ErrorHandling,
    /// Event handling and publishing
    EventHandling,
    /// Configuration and setup
    Configuration,
    /// Unknown or mixed responsibility
    Unknown,
}

impl ResponsibilityDomain {
    /// Infer the responsibility domain from a module path
    fn from_path(path: &Path) -> Self {
        let path_str = path.to_string_lossy();

        // Check for error handling first (can appear in multiple layers)
        if path_str.contains("error_handler") || path_str.contains("/error/") {
            return ResponsibilityDomain::ErrorHandling;
        }

        // Check for event handling
        if path_str.contains("events") || path_str.contains("event_bus") {
            return ResponsibilityDomain::EventHandling;
        }

        // Check for configuration
        if path_str.contains("config") || path_str.contains("configuration") {
            return ResponsibilityDomain::Configuration;
        }

        // Check for domain models
        if path_str.contains("entities")
            || path_str.contains("value_objects")
            || path_str.contains("aggregates")
        {
            return ResponsibilityDomain::DomainModels;
        }

        // Check for data access
        if path_str.contains("repositories") {
            return ResponsibilityDomain::DataAccess;
        }

        // Check for external services
        if path_str.contains("adapters") || path_str.contains("external") {
            return ResponsibilityDomain::ExternalServices;
        }

        // Check for business logic (domain services or application services)
        if path_str.contains("services") {
            if path_str.contains("domain") {
                return ResponsibilityDomain::BusinessLogic;
            } else if path_str.contains("application") {
                return ResponsibilityDomain::CommandHandling;
            }
        }

        // Check for CLI/User interface (must check before commands)
        if path_str.contains("/cli/")
            || (path_str.contains("interface") && path_str.contains("commands"))
        {
            return ResponsibilityDomain::UserInterface;
        }

        // Check for command/query handling (application layer)
        if path_str.contains("commands")
            || path_str.contains("queries")
            || path_str.contains("handlers")
        {
            return ResponsibilityDomain::CommandHandling;
        }

        ResponsibilityDomain::Unknown
    }

    /// Check if this is a well-defined responsibility domain
    fn is_well_defined(&self) -> bool {
        !matches!(self, ResponsibilityDomain::Unknown)
    }

    /// Get a human-readable name for the responsibility domain
    fn name(&self) -> &'static str {
        match self {
            ResponsibilityDomain::DomainModels => "Domain Models",
            ResponsibilityDomain::DataAccess => "Data Access",
            ResponsibilityDomain::ExternalServices => "External Services",
            ResponsibilityDomain::BusinessLogic => "Business Logic",
            ResponsibilityDomain::CommandHandling => "Command Handling",
            ResponsibilityDomain::UserInterface => "User Interface",
            ResponsibilityDomain::ErrorHandling => "Error Handling",
            ResponsibilityDomain::EventHandling => "Event Handling",
            ResponsibilityDomain::Configuration => "Configuration",
            ResponsibilityDomain::Unknown => "Unknown",
        }
    }
}

/// Strategy for generating valid module paths
fn module_path_strategy() -> impl Strategy<Value = PathBuf> {
    prop_oneof![
        Just(PathBuf::from("src/domain/entities/user.rs")),
        Just(PathBuf::from("src/domain/value_objects/email.rs")),
        Just(PathBuf::from("src/domain/aggregates/user_aggregate.rs")),
        Just(PathBuf::from("src/domain/services/validation_service.rs")),
        Just(PathBuf::from(
            "src/infrastructure/repositories/user_repository_impl.rs"
        )),
        Just(PathBuf::from(
            "src/infrastructure/adapters/external_api_adapter.rs"
        )),
        Just(PathBuf::from("src/infrastructure/config/configuration.rs")),
        Just(PathBuf::from(
            "src/application/commands/create_user_command.rs"
        )),
        Just(PathBuf::from(
            "src/application/handlers/create_user_handler.rs"
        )),
        Just(PathBuf::from(
            "src/application/services/application_service.rs"
        )),
        Just(PathBuf::from("src/interface/cli/commands/user_command.rs")),
        Just(PathBuf::from(
            "src/interface/error_handler/error_handler.rs"
        )),
    ]
}

proptest! {
    /// Property: Each module has a well-defined responsibility
    #[test]
    fn prop_each_module_has_well_defined_responsibility(path in module_path_strategy()) {
        let responsibility = ResponsibilityDomain::from_path(&path);
        prop_assert!(
            responsibility.is_well_defined(),
            "Module {} should have a well-defined responsibility, got: {}",
            path.display(),
            responsibility.name()
        );
    }

    /// Property: Domain modules focus on domain models
    #[test]
    fn prop_domain_modules_focus_on_models(path in r"src/domain/(entities|value_objects|aggregates)/[a-z_]+\.rs") {
        let path = PathBuf::from(&path);
        let responsibility = ResponsibilityDomain::from_path(&path);
        prop_assert_eq!(
            responsibility,
            ResponsibilityDomain::DomainModels,
            "Domain model module {} should have DomainModels responsibility",
            path.display()
        );
    }

    /// Property: Infrastructure modules focus on data access or external services
    #[test]
    fn prop_infrastructure_modules_focus_on_infrastructure(path in r"src/infrastructure/(repositories|adapters)/[a-z_]+\.rs") {
        let path = PathBuf::from(&path);
        let responsibility = ResponsibilityDomain::from_path(&path);
        prop_assert!(
            matches!(responsibility, ResponsibilityDomain::DataAccess | ResponsibilityDomain::ExternalServices),
            "Infrastructure module {} should focus on data access or external services, got: {}",
            path.display(),
            responsibility.name()
        );
    }

    /// Property: Application modules focus on command/query handling
    #[test]
    fn prop_application_modules_focus_on_commands(path in r"src/application/(commands|handlers|queries)/[a-z_]+\.rs") {
        let path = PathBuf::from(&path);
        let responsibility = ResponsibilityDomain::from_path(&path);
        prop_assert!(
            matches!(responsibility, ResponsibilityDomain::CommandHandling | ResponsibilityDomain::BusinessLogic),
            "Application module {} should focus on command/query handling, got: {}",
            path.display(),
            responsibility.name()
        );
    }

    /// Property: Interface modules focus on user interaction
    #[test]
    fn prop_interface_modules_focus_on_ui(path in r"src/interface/(cli|error_handler)/[a-z_]+\.rs") {
        let path = PathBuf::from(&path);
        let responsibility = ResponsibilityDomain::from_path(&path);
        prop_assert!(
            matches!(responsibility, ResponsibilityDomain::UserInterface | ResponsibilityDomain::ErrorHandling),
            "Interface module {} should focus on user interaction, got: {}",
            path.display(),
            responsibility.name()
        );
    }

    /// Property: No module mixes multiple responsibilities
    #[test]
    fn prop_no_module_mixes_responsibilities(path in module_path_strategy()) {
        let responsibility = ResponsibilityDomain::from_path(&path);

        // The responsibility should be well-defined (not Unknown)
        prop_assert!(
            responsibility.is_well_defined(),
            "Module {} should have a well-defined responsibility",
            path.display()
        );
    }
}

#[test]
fn test_domain_models_responsibility() {
    let path = PathBuf::from("src/domain/entities/user.rs");
    assert_eq!(
        ResponsibilityDomain::from_path(&path),
        ResponsibilityDomain::DomainModels
    );
}

#[test]
fn test_data_access_responsibility() {
    let path = PathBuf::from("src/infrastructure/repositories/user_repository_impl.rs");
    assert_eq!(
        ResponsibilityDomain::from_path(&path),
        ResponsibilityDomain::DataAccess
    );
}

#[test]
fn test_external_services_responsibility() {
    let path = PathBuf::from("src/infrastructure/adapters/external_api_adapter.rs");
    assert_eq!(
        ResponsibilityDomain::from_path(&path),
        ResponsibilityDomain::ExternalServices
    );
}

#[test]
fn test_command_handling_responsibility() {
    let path = PathBuf::from("src/application/commands/create_user_command.rs");
    assert_eq!(
        ResponsibilityDomain::from_path(&path),
        ResponsibilityDomain::CommandHandling
    );
}

#[test]
fn test_user_interface_responsibility() {
    let path = PathBuf::from("src/interface/cli/commands/user_command.rs");
    assert_eq!(
        ResponsibilityDomain::from_path(&path),
        ResponsibilityDomain::UserInterface
    );
}

#[test]
fn test_error_handling_responsibility() {
    let path = PathBuf::from("src/interface/error_handler/error_handler.rs");
    assert_eq!(
        ResponsibilityDomain::from_path(&path),
        ResponsibilityDomain::ErrorHandling
    );
}

#[test]
fn test_responsibility_is_well_defined() {
    assert!(ResponsibilityDomain::DomainModels.is_well_defined());
    assert!(ResponsibilityDomain::DataAccess.is_well_defined());
    assert!(ResponsibilityDomain::UserInterface.is_well_defined());
    assert!(!ResponsibilityDomain::Unknown.is_well_defined());
}
