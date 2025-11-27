//! DI Container Initialization
//!
//! Provides factory functions for creating and initializing the service container
//! with concrete implementations of trait abstractions.

use super::{DIContainerResult, ServiceContainer};
use crate::core::abstractions::{CodeGenerator, StandardsValidator, StorageProvider};
use crate::application::EventBus;
use std::sync::Arc;

// Re-export DIContainerError for use in this module
use super::DIContainerError;

/// Factory for creating service containers with concrete implementations
pub struct ServiceContainerFactory;

impl ServiceContainerFactory {
    /// Create a default service container with production implementations
    ///
    /// This creates a container with:
    /// - Default code generator implementation
    /// - Default standards validator implementation
    /// - Local file system storage provider
    /// - Event bus for event-driven architecture
    ///
    /// # Returns
    ///
    /// Returns a configured `ServiceContainer` or an error if initialization fails.
    ///
    /// # Errors
    ///
    /// Returns `DIContainerError` if any service fails to initialize.
    pub fn create_default() -> DIContainerResult<ServiceContainer> {
        // Create concrete implementations
        let code_generator = Self::create_code_generator()?;
        let standards_validator = Self::create_standards_validator()?;
        let storage_provider = Self::create_storage_provider()?;
        let event_bus = Self::create_event_bus()?;

        // Build and return container
        ServiceContainer::builder()
            .with_code_generator(code_generator)
            .with_standards_validator(standards_validator)
            .with_storage_provider(storage_provider)
            .with_event_bus(event_bus)
            .build()
    }

    /// Create a code generator implementation
    ///
    /// # Returns
    ///
    /// Returns an Arc-wrapped code generator implementation.
    ///
    /// # Errors
    ///
    /// Returns `DIContainerError` if initialization fails.
    fn create_code_generator() -> DIContainerResult<Arc<dyn CodeGenerator>> {
        use crate::infrastructure::generation::code_generator_impl::CodeGeneratorAdapter;
        use crate::infrastructure::generation::orchestrator::GenerationOrchestrator;
        use crate::infrastructure::generation::precedence::TemplatePrecedenceEngine;
        use crate::infrastructure::generation::conflict_resolver::ConflictResolver;
        use crate::infrastructure::metadata::file_store::FileMetadataStore;
        use std::env;

        // Create the required components
        let precedence_engine = TemplatePrecedenceEngine::default();
        let conflict_resolver = ConflictResolver::default();

        // Create metadata store with a temporary directory
        let metadata_dir = env::temp_dir().join("workspace-tools-metadata");
        let metadata_store = Box::new(
            FileMetadataStore::new(&metadata_dir)
                .map_err(|e| DIContainerError::configuration_error(format!(
                    "Failed to initialize metadata store: {:?}",
                    e
                )))?
        );

        // Create the orchestrator
        let orchestrator = GenerationOrchestrator::new(
            precedence_engine,
            conflict_resolver,
            metadata_store,
        );

        // Wrap it in the adapter
        let adapter = CodeGeneratorAdapter::new(orchestrator);

        Ok(Arc::new(adapter))
    }

    /// Create a standards validator implementation
    ///
    /// # Returns
    ///
    /// Returns an Arc-wrapped standards validator implementation.
    ///
    /// # Errors
    ///
    /// Returns `DIContainerError` if initialization fails.
    fn create_standards_validator() -> DIContainerResult<Arc<dyn StandardsValidator>> {
        use crate::infrastructure::standards::standards_validator_impl::StandardsValidatorAdapter;

        // Create the adapter with default standards
        let adapter = StandardsValidatorAdapter::new();

        Ok(Arc::new(adapter))
    }

    /// Create a storage provider implementation
    ///
    /// # Returns
    ///
    /// Returns an Arc-wrapped storage provider implementation.
    ///
    /// # Errors
    ///
    /// Returns `DIContainerError` if initialization fails.
    fn create_storage_provider() -> DIContainerResult<Arc<dyn StorageProvider>> {
        use crate::infrastructure::storage::storage_provider_impl::StorageProviderAdapter;

        // Create the adapter with local file system
        let adapter = StorageProviderAdapter::new();

        Ok(Arc::new(adapter))
    }

    /// Create an event bus implementation
    ///
    /// # Returns
    ///
    /// Returns an Arc-wrapped event bus implementation.
    ///
    /// # Errors
    ///
    /// Returns `DIContainerError` if initialization fails.
    fn create_event_bus() -> DIContainerResult<Arc<EventBus>> {
        // Create a new event bus instance
        let event_bus = EventBus::new();

        Ok(Arc::new(event_bus))
    }

    /// Create a service container with custom implementations
    ///
    /// # Arguments
    ///
    /// * `code_generator` - Custom code generator implementation
    /// * `standards_validator` - Custom standards validator implementation
    /// * `storage_provider` - Custom storage provider implementation
    ///
    /// # Returns
    ///
    /// Returns a configured `ServiceContainer`.
    pub fn create_with_implementations(
        code_generator: Arc<dyn CodeGenerator>,
        standards_validator: Arc<dyn StandardsValidator>,
        storage_provider: Arc<dyn StorageProvider>,
    ) -> DIContainerResult<ServiceContainer> {
        let event_bus = Self::create_event_bus()?;
        
        ServiceContainer::builder()
            .with_code_generator(code_generator)
            .with_standards_validator(standards_validator)
            .with_storage_provider(storage_provider)
            .with_event_bus(event_bus)
            .build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_factory_creates_valid_container() {
        // Default factory should create a valid container with all services
        let result = ServiceContainerFactory::create_default();
        assert!(result.is_ok(), "Factory should create a valid container");

        let container = result.unwrap();
        // Services are always present (Arc is never None)
        let _code_gen = container.get_code_generator();
        let _validator = container.get_standards_validator();
        let _storage = container.get_storage_provider();
        let _event_bus = container.get_event_bus();
    }

    #[test]
    fn test_factory_creates_independent_containers() {
        // Each call to create_default should create independent containers
        let result1 = ServiceContainerFactory::create_default();
        let result2 = ServiceContainerFactory::create_default();

        assert!(result1.is_ok());
        assert!(result2.is_ok());

        let container1 = result1.unwrap();
        let container2 = result2.unwrap();

        // Both containers should have all services
        let _gen1 = container1.get_code_generator();
        let _gen2 = container2.get_code_generator();
        let _bus1 = container1.get_event_bus();
        let _bus2 = container2.get_event_bus();
    }

    #[test]
    fn test_factory_with_custom_implementations() {
        use crate::infrastructure::generation::code_generator_impl::CodeGeneratorAdapter;
        use crate::infrastructure::generation::orchestrator::GenerationOrchestrator;
        use crate::infrastructure::generation::precedence::TemplatePrecedenceEngine;
        use crate::infrastructure::generation::conflict_resolver::ConflictResolver;
        use crate::infrastructure::metadata::file_store::FileMetadataStore;
        use crate::infrastructure::standards::standards_validator_impl::StandardsValidatorAdapter;
        use crate::infrastructure::storage::storage_provider_impl::StorageProviderAdapter;
        use std::env;

        // Create custom implementations
        let precedence_engine = TemplatePrecedenceEngine::default();
        let conflict_resolver = ConflictResolver::default();
        let metadata_dir = env::temp_dir().join("test-metadata");
        let metadata_store = Box::new(FileMetadataStore::new(&metadata_dir).unwrap());
        let orchestrator = GenerationOrchestrator::new(precedence_engine, conflict_resolver, metadata_store);
        
        let code_gen = Arc::new(CodeGeneratorAdapter::new(orchestrator));
        let validator = Arc::new(StandardsValidatorAdapter::new());
        let storage = Arc::new(StorageProviderAdapter::new());

        // Create container with custom implementations
        let result = ServiceContainerFactory::create_with_implementations(code_gen, validator, storage);

        assert!(result.is_ok(), "Factory should create container with custom implementations");

        let container = result.unwrap();
        let _gen = container.get_code_generator();
        let _val = container.get_standards_validator();
        let _stor = container.get_storage_provider();
        let _bus = container.get_event_bus();
    }

    #[test]
    fn test_factory_event_bus_is_initialized() {
        let result = ServiceContainerFactory::create_default();
        assert!(result.is_ok());

        let container = result.unwrap();
        let event_bus = container.get_event_bus();
        
        // Event bus should be initialized with no subscribers
        assert_eq!(event_bus.total_subscriber_count(), 0);
    }
}
