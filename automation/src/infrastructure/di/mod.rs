//! Dependency Injection Container
//!
//! Provides a centralized dependency injection container for managing trait implementations
//! and providing them to command modules. This enables loose coupling between high-level
//! business logic and low-level implementations.
//!
//! # Architecture
//!
//! The DI container follows the Service Locator pattern combined with constructor injection:
//! - Services are registered with the container
//! - Services are retrieved by trait type
//! - Services are provided to consumers via constructor parameters
//!
//! # Example
//!
//! ```ignore
//! use crate::infrastructure::di::ServiceContainer;
//! use std::sync::Arc;
//!
//! // Create and configure container
//! let container = ServiceContainer::builder()
//!     .with_code_generator(Arc::new(MyCodeGenerator::new()))
//!     .with_standards_validator(Arc::new(MyValidator::new()))
//!     .with_storage_provider(Arc::new(MyStorage::new()))
//!     .build()?;
//!
//! // Use services
//! let generator = container.get_code_generator();
//! let result = generator.generate(config, context).await?;
//! ```

pub mod initialization;

use crate::application::EventBus;
use crate::core::abstractions::{CodeGenerator, StandardsValidator, StorageProvider};
use std::sync::Arc;

// Re-export factory for convenient access
pub use initialization::ServiceContainerFactory;

/// Error type for DI container operations
#[derive(Debug, Clone)]
pub struct DIContainerError {
    /// Error message
    pub message: String,
}

impl DIContainerError {
    /// Create a new DI container error
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    /// Service not registered error
    pub fn service_not_registered(service_name: &str) -> Self {
        Self::new(format!("Service not registered: {}", service_name))
    }

    /// Configuration error
    pub fn configuration_error(message: impl Into<String>) -> Self {
        Self::new(format!("Configuration error: {}", message.into()))
    }
}

impl std::fmt::Display for DIContainerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "DI Container Error: {}", self.message)
    }
}

impl std::error::Error for DIContainerError {}

/// Result type for DI container operations
pub type DIContainerResult<T> = Result<T, DIContainerError>;

/// Service Container for dependency injection
///
/// Manages trait implementations and provides them to consumers.
/// Supports both concrete and trait object injection.
///
/// # Thread Safety
///
/// The container is thread-safe and can be shared across threads using `Arc`.
/// All services are wrapped in `Arc` for shared ownership.
#[derive(Clone)]
pub struct ServiceContainer {
    /// Code generator service
    code_generator: Arc<dyn CodeGenerator>,
    /// Standards validator service
    standards_validator: Arc<dyn StandardsValidator>,
    /// Storage provider service
    storage_provider: Arc<dyn StorageProvider>,
    /// Event bus service for event-driven architecture
    event_bus: Arc<EventBus>,
}

impl ServiceContainer {
    /// Create a new service container builder
    ///
    /// # Example
    ///
    /// ```ignore
    /// let container = ServiceContainer::builder()
    ///     .with_code_generator(Arc::new(MyCodeGenerator::new()))
    ///     .build()?;
    /// ```
    pub fn builder() -> ServiceContainerBuilder {
        ServiceContainerBuilder::new()
    }

    /// Get the code generator service
    ///
    /// # Returns
    ///
    /// Returns a reference to the code generator service.
    pub fn get_code_generator(&self) -> Arc<dyn CodeGenerator> {
        Arc::clone(&self.code_generator)
    }

    /// Get the standards validator service
    ///
    /// # Returns
    ///
    /// Returns a reference to the standards validator service.
    pub fn get_standards_validator(&self) -> Arc<dyn StandardsValidator> {
        Arc::clone(&self.standards_validator)
    }

    /// Get the storage provider service
    ///
    /// # Returns
    ///
    /// Returns a reference to the storage provider service.
    pub fn get_storage_provider(&self) -> Arc<dyn StorageProvider> {
        Arc::clone(&self.storage_provider)
    }

    /// Get the event bus service
    ///
    /// # Returns
    ///
    /// Returns a reference to the event bus service.
    pub fn get_event_bus(&self) -> Arc<EventBus> {
        Arc::clone(&self.event_bus)
    }
}

/// Builder for ServiceContainer
///
/// Provides a fluent API for configuring and building a service container.
/// All services must be provided before building.
///
/// # Example
///
/// ```ignore
/// let container = ServiceContainer::builder()
///     .with_code_generator(Arc::new(MyCodeGenerator::new()))
///     .with_standards_validator(Arc::new(MyValidator::new()))
///     .with_storage_provider(Arc::new(MyStorage::new()))
///     .with_event_bus(Arc::new(EventBus::new()))
///     .build()?;
/// ```
pub struct ServiceContainerBuilder {
    code_generator: Option<Arc<dyn CodeGenerator>>,
    standards_validator: Option<Arc<dyn StandardsValidator>>,
    storage_provider: Option<Arc<dyn StorageProvider>>,
    event_bus: Option<Arc<EventBus>>,
}

impl ServiceContainerBuilder {
    /// Create a new service container builder
    pub fn new() -> Self {
        Self {
            code_generator: None,
            standards_validator: None,
            storage_provider: None,
            event_bus: None,
        }
    }

    /// Set the code generator service
    ///
    /// # Arguments
    ///
    /// * `service` - Code generator implementation
    ///
    /// # Returns
    ///
    /// Returns self for method chaining
    pub fn with_code_generator(mut self, service: Arc<dyn CodeGenerator>) -> Self {
        self.code_generator = Some(service);
        self
    }

    /// Set the standards validator service
    ///
    /// # Arguments
    ///
    /// * `service` - Standards validator implementation
    ///
    /// # Returns
    ///
    /// Returns self for method chaining
    pub fn with_standards_validator(mut self, service: Arc<dyn StandardsValidator>) -> Self {
        self.standards_validator = Some(service);
        self
    }

    /// Set the storage provider service
    ///
    /// # Arguments
    ///
    /// * `service` - Storage provider implementation
    ///
    /// # Returns
    ///
    /// Returns self for method chaining
    pub fn with_storage_provider(mut self, service: Arc<dyn StorageProvider>) -> Self {
        self.storage_provider = Some(service);
        self
    }

    /// Set the event bus service
    ///
    /// # Arguments
    ///
    /// * `service` - Event bus implementation
    ///
    /// # Returns
    ///
    /// Returns self for method chaining
    pub fn with_event_bus(mut self, service: Arc<EventBus>) -> Self {
        self.event_bus = Some(service);
        self
    }

    /// Build the service container
    ///
    /// Validates that all required services are configured and creates the container.
    ///
    /// # Returns
    ///
    /// Returns a configured `ServiceContainer` or an error if any required service is missing.
    ///
    /// # Errors
    ///
    /// Returns `DIContainerError` if:
    /// - Code generator is not configured
    /// - Standards validator is not configured
    /// - Storage provider is not configured
    /// - Event bus is not configured
    pub fn build(self) -> DIContainerResult<ServiceContainer> {
        let code_generator = self
            .code_generator
            .ok_or_else(|| DIContainerError::service_not_registered("CodeGenerator"))?;

        let standards_validator = self
            .standards_validator
            .ok_or_else(|| DIContainerError::service_not_registered("StandardsValidator"))?;

        let storage_provider = self
            .storage_provider
            .ok_or_else(|| DIContainerError::service_not_registered("StorageProvider"))?;

        let event_bus = self
            .event_bus
            .ok_or_else(|| DIContainerError::service_not_registered("EventBus"))?;

        Ok(ServiceContainer {
            code_generator,
            standards_validator,
            storage_provider,
            event_bus,
        })
    }
}

impl Default for ServiceContainerBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Mock code generator for testing
    struct MockCodeGenerator;

    #[async_trait::async_trait]
    impl CodeGenerator for MockCodeGenerator {
        async fn generate(
            &self,
            _config: crate::core::abstractions::code_generator::GenerationConfig,
            _context: crate::core::abstractions::code_generator::TemplateContext,
        ) -> crate::core::abstractions::code_generator::CodeGeneratorResult<
            crate::core::abstractions::code_generator::GenerationOutput,
        > {
            Ok(
                crate::core::abstractions::code_generator::GenerationOutput {
                    files: vec![],
                    metadata_updates: Default::default(),
                    validation_results:
                        crate::core::abstractions::code_generator::ValidationResults {
                            passed: true,
                            errors: vec![],
                            warnings: vec![],
                            total_files: 0,
                            files_with_errors: 0,
                            files_with_warnings: 0,
                        },
                    statistics: crate::core::abstractions::code_generator::GenerationStatistics {
                        total_files: 0,
                        total_lines: 0,
                        templates_applied: 0,
                        boilerplates_applied: 0,
                        duration_ms: 0,
                        conflicts_resolved: 0,
                    },
                },
            )
        }

        async fn validate_config(
            &self,
            _config: &crate::core::abstractions::code_generator::GenerationConfig,
        ) -> crate::core::abstractions::code_generator::CodeGeneratorResult<()> {
            Ok(())
        }

        async fn validate_context(
            &self,
            _context: &crate::core::abstractions::code_generator::TemplateContext,
        ) -> crate::core::abstractions::code_generator::CodeGeneratorResult<()> {
            Ok(())
        }

        fn get_last_statistics(
            &self,
        ) -> Option<crate::core::abstractions::code_generator::GenerationStatistics> {
            None
        }

        async fn reset(
            &self,
        ) -> crate::core::abstractions::code_generator::CodeGeneratorResult<()> {
            Ok(())
        }
    }

    /// Mock standards validator for testing
    struct MockStandardsValidator;

    #[async_trait::async_trait]
    impl StandardsValidator for MockStandardsValidator {
        async fn validate_code(
            &self,
            _code: &str,
            _language: &str,
            _file_path: &str,
        ) -> crate::core::abstractions::standards_validator::StandardsValidatorResult<
            crate::core::abstractions::standards_validator::ValidationResult,
        > {
            Ok(
                crate::core::abstractions::standards_validator::ValidationResult {
                    passed: true,
                    violations: vec![],
                    total_violations: 0,
                    violations_by_severity: Default::default(),
                },
            )
        }

        async fn validate_against_standard(
            &self,
            _code: &str,
            _standard: &crate::core::abstractions::standards_validator::StandardDefinition,
            _file_path: &str,
        ) -> crate::core::abstractions::standards_validator::StandardsValidatorResult<
            Vec<crate::core::abstractions::standards_validator::StandardViolation>,
        > {
            Ok(vec![])
        }

        async fn validate_rule(
            &self,
            _code: &str,
            _standard_id: &str,
            _standard_name: &str,
            _rule: &crate::core::abstractions::standards_validator::StandardRuleDefinition,
            _file_path: &str,
        ) -> crate::core::abstractions::standards_validator::StandardsValidatorResult<
            Vec<crate::core::abstractions::standards_validator::StandardViolation>,
        > {
            Ok(vec![])
        }

        async fn load_standards(
            &self,
            _config_path: &str,
        ) -> crate::core::abstractions::standards_validator::StandardsValidatorResult<()> {
            Ok(())
        }

        fn get_standards(
            &self,
        ) -> Vec<crate::core::abstractions::standards_validator::StandardDefinition> {
            vec![]
        }

        async fn reset(
            &self,
        ) -> crate::core::abstractions::standards_validator::StandardsValidatorResult<()> {
            Ok(())
        }
    }

    /// Mock storage provider for testing
    struct MockStorageProvider;

    #[async_trait::async_trait]
    impl StorageProvider for MockStorageProvider {
        async fn read(
            &self,
            _path: &std::path::Path,
        ) -> crate::core::abstractions::storage_provider::StorageProviderResult<Vec<u8>> {
            Ok(vec![])
        }

        async fn write(
            &self,
            _path: &std::path::Path,
            _content: &[u8],
        ) -> crate::core::abstractions::storage_provider::StorageProviderResult<()> {
            Ok(())
        }

        async fn exists(
            &self,
            _path: &std::path::Path,
        ) -> crate::core::abstractions::storage_provider::StorageProviderResult<bool> {
            Ok(false)
        }

        async fn delete(
            &self,
            _path: &std::path::Path,
        ) -> crate::core::abstractions::storage_provider::StorageProviderResult<()> {
            Ok(())
        }

        async fn list_dir(
            &self,
            _path: &std::path::Path,
        ) -> crate::core::abstractions::storage_provider::StorageProviderResult<Vec<String>>
        {
            Ok(vec![])
        }

        async fn create_dir(
            &self,
            _path: &std::path::Path,
        ) -> crate::core::abstractions::storage_provider::StorageProviderResult<()> {
            Ok(())
        }

        async fn delete_dir(
            &self,
            _path: &std::path::Path,
        ) -> crate::core::abstractions::storage_provider::StorageProviderResult<()> {
            Ok(())
        }

        async fn copy(
            &self,
            _from: &std::path::Path,
            _to: &std::path::Path,
        ) -> crate::core::abstractions::storage_provider::StorageProviderResult<()> {
            Ok(())
        }

        async fn metadata(
            &self,
            _path: &std::path::Path,
        ) -> crate::core::abstractions::storage_provider::StorageProviderResult<
            crate::core::abstractions::storage_provider::FileMetadata,
        > {
            Ok(crate::core::abstractions::storage_provider::FileMetadata {
                size: 0,
                is_dir: false,
                modified: 0,
                permissions: 0,
            })
        }

        async fn atomic_write(
            &self,
            _path: &std::path::Path,
            _content: &[u8],
        ) -> crate::core::abstractions::storage_provider::StorageProviderResult<()> {
            Ok(())
        }
    }

    #[test]
    fn test_builder_requires_all_services() {
        let builder = ServiceContainer::builder();
        let result = builder.build();
        assert!(result.is_err());
    }

    #[test]
    fn test_builder_with_all_services() {
        let builder = ServiceContainer::builder()
            .with_code_generator(Arc::new(MockCodeGenerator))
            .with_standards_validator(Arc::new(MockStandardsValidator))
            .with_storage_provider(Arc::new(MockStorageProvider))
            .with_event_bus(Arc::new(EventBus::new()));

        let result = builder.build();
        assert!(result.is_ok());
    }

    #[test]
    fn test_container_provides_services() {
        let container = ServiceContainer::builder()
            .with_code_generator(Arc::new(MockCodeGenerator))
            .with_standards_validator(Arc::new(MockStandardsValidator))
            .with_storage_provider(Arc::new(MockStorageProvider))
            .with_event_bus(Arc::new(EventBus::new()))
            .build()
            .unwrap();

        let _generator = container.get_code_generator();
        let _validator = container.get_standards_validator();
        let _storage = container.get_storage_provider();
        let _event_bus = container.get_event_bus();
    }

    #[test]
    fn test_container_is_cloneable() {
        let container = ServiceContainer::builder()
            .with_code_generator(Arc::new(MockCodeGenerator))
            .with_standards_validator(Arc::new(MockStandardsValidator))
            .with_storage_provider(Arc::new(MockStorageProvider))
            .with_event_bus(Arc::new(EventBus::new()))
            .build()
            .unwrap();

        let _cloned = container.clone();
    }

    #[test]
    fn test_container_event_bus_is_accessible() {
        let event_bus = Arc::new(EventBus::new());
        let container = ServiceContainer::builder()
            .with_code_generator(Arc::new(MockCodeGenerator))
            .with_standards_validator(Arc::new(MockStandardsValidator))
            .with_storage_provider(Arc::new(MockStorageProvider))
            .with_event_bus(event_bus.clone())
            .build()
            .unwrap();

        let retrieved_bus = container.get_event_bus();
        assert_eq!(retrieved_bus.total_subscriber_count(), 0);
    }
}
