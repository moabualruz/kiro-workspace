//! CLI Dependency Injection Initialization
//!
//! Provides initialization logic for creating and configuring the service container
//! at CLI startup. This module handles the creation of the DI container and makes it
//! available to command handlers throughout the application.
//!
//! # Architecture
//!
//! The initialization process follows these steps:
//! 1. Parse CLI arguments
//! 2. Create the service container with concrete implementations
//! 3. Pass the container to command handlers
//! 4. Execute commands with injected dependencies
//!
//! # Example
//!
//! ```ignore
//! use crate::cli::di_initialization::CliInitializer;
//!
//! let initializer = CliInitializer::new();
//! let container = initializer.initialize_container()?;
//! // Use container with commands
//! ```

use crate::infrastructure::di::{DIContainerResult, ServiceContainer, ServiceContainerFactory};

/// CLI Initializer for dependency injection
///
/// Handles the creation and initialization of the service container
/// at CLI startup. Provides a single point of initialization for all
/// CLI commands.
pub struct CliInitializer;

impl CliInitializer {
    /// Create a new CLI initializer
    pub fn new() -> Self {
        Self
    }

    /// Initialize the service container with default implementations
    ///
    /// Creates a service container with production implementations of all
    /// trait abstractions. This container is then passed to command handlers
    /// for dependency injection.
    ///
    /// # Returns
    ///
    /// Returns a configured `ServiceContainer` or an error if initialization fails.
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - Any service fails to initialize
    /// - Configuration is invalid
    /// - Required resources are unavailable
    ///
    /// # Example
    ///
    /// ```ignore
    /// let initializer = CliInitializer::new();
    /// let container = initializer.initialize_container()?;
    /// ```
    pub fn initialize_container(&self) -> DIContainerResult<ServiceContainer> {
        // Create the service container with default implementations
        ServiceContainerFactory::create_default()
    }

    /// Initialize the service container with custom implementations
    ///
    /// Creates a service container with custom implementations of trait abstractions.
    /// This is useful for testing or when you need to provide specific implementations.
    ///
    /// # Arguments
    ///
    /// * `code_generator` - Custom code generator implementation
    /// * `standards_validator` - Custom standards validator implementation
    /// * `storage_provider` - Custom storage provider implementation
    ///
    /// # Returns
    ///
    /// Returns a configured `ServiceContainer` or an error if initialization fails.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let initializer = CliInitializer::new();
    /// let container = initializer.initialize_with_custom(
    ///     Arc::new(my_generator),
    ///     Arc::new(my_validator),
    ///     Arc::new(my_storage),
    /// )?;
    /// ```
    pub fn initialize_with_custom(
        &self,
        code_generator: std::sync::Arc<dyn crate::core::abstractions::CodeGenerator>,
        standards_validator: std::sync::Arc<dyn crate::core::abstractions::StandardsValidator>,
        storage_provider: std::sync::Arc<dyn crate::core::abstractions::StorageProvider>,
    ) -> DIContainerResult<ServiceContainer> {
        ServiceContainerFactory::create_with_implementations(
            code_generator,
            standards_validator,
            storage_provider,
        )
    }
}

impl Default for CliInitializer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_initializer_creates_container() {
        let initializer = CliInitializer::new();
        let result = initializer.initialize_container();
        assert!(
            result.is_ok(),
            "Initializer should create a valid container"
        );
    }

    #[test]
    fn test_initializer_default() {
        let _initializer = CliInitializer::default();
    }
}
