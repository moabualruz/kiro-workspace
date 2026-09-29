//! Test utilities for dependency injection setup
//!
//! Provides helper functions for setting up test containers with mock implementations.
//! These utilities enable isolated unit testing by providing pre-configured containers
//! with mock services that can be customized for specific test scenarios.
//!
//! # Architecture
//!
//! Test utilities follow the builder pattern to provide flexible container configuration:
//! - `create_test_container()`: Creates a basic test container with default mocks
//! - `create_mock_context()`: Creates template context for generation tests
//! - `TestContainerBuilder`: Fluent API for custom container configuration
//!
//! # Example
//!
//! ```ignore
//! use tests::test_utils::create_test_container;
//!
//! #[tokio::test]
//! async fn test_with_di() {
//!     let container = create_test_container().await.unwrap();
//!     let generator = container.get_code_generator();
//!     // Use generator in test
//! }
//! ```

use std::collections::HashMap;
use std::sync::Arc;
use workspace_tools::core::abstractions::code_generator::{GenerationConfig, TemplateContext};
use workspace_tools::core::abstractions::{CodeGenerator, StandardsValidator, StorageProvider};
use workspace_tools::infrastructure::di::{DIContainerResult, ServiceContainer};

use crate::mocks::{MockCodeGenerator, MockStandardsValidator, MockStorageProvider};

// Re-export mocks for convenience
pub use crate::mocks::{
    MockCodeGenerator as ReexportedMockCodeGenerator,
    MockStandardsValidator as ReexportedMockStandardsValidator,
    MockStorageProvider as ReexportedMockStorageProvider,
};

/// Create a basic test container with default mock implementations
///
/// This function creates a pre-configured service container with mock implementations
/// of all required services. The mocks are configured with default behavior (success).
///
/// # Returns
///
/// Returns a configured `ServiceContainer` ready for testing.
///
/// # Errors
///
/// Returns `DIContainerError` if container configuration fails.
///
/// # Example
///
/// ```ignore
/// let container = create_test_container().await?;
/// let generator = container.get_code_generator();
/// let result = generator.generate(config, context).await?;
/// ```
pub async fn create_test_container() -> DIContainerResult<ServiceContainer> {
    let code_generator = Arc::new(MockCodeGenerator::new());
    let standards_validator = Arc::new(MockStandardsValidator::new());
    let storage_provider = Arc::new(MockStorageProvider::new());

    ServiceContainer::builder()
        .with_code_generator(code_generator)
        .with_standards_validator(standards_validator)
        .with_storage_provider(storage_provider)
        .with_event_bus(std::sync::Arc::new(
            workspace_tools::application::EventBus::new(),
        ))
        .build()
}

/// Create a test container with custom mock implementations
///
/// This function provides a builder-based approach for creating test containers
/// with specific mock configurations for different test scenarios.
///
/// # Example
///
/// ```ignore
/// let container = TestContainerBuilder::new()
///     .with_code_generator(Arc::new(MockCodeGenerator::new()))
///     .build()
///     .await?;
/// ```
pub struct TestContainerBuilder {
    code_generator: Option<Arc<dyn CodeGenerator>>,
    standards_validator: Option<Arc<dyn StandardsValidator>>,
    storage_provider: Option<Arc<dyn StorageProvider>>,
}

impl TestContainerBuilder {
    /// Create a new test container builder
    pub fn new() -> Self {
        Self {
            code_generator: None,
            standards_validator: None,
            storage_provider: None,
        }
    }

    /// Set a custom code generator mock
    ///
    /// # Arguments
    ///
    /// * `generator` - Code generator implementation to use
    ///
    /// # Returns
    ///
    /// Returns self for method chaining
    pub fn with_code_generator(mut self, generator: Arc<dyn CodeGenerator>) -> Self {
        self.code_generator = Some(generator);
        self
    }

    /// Set a custom standards validator mock
    ///
    /// # Arguments
    ///
    /// * `validator` - Standards validator implementation to use
    ///
    /// # Returns
    ///
    /// Returns self for method chaining
    pub fn with_standards_validator(mut self, validator: Arc<dyn StandardsValidator>) -> Self {
        self.standards_validator = Some(validator);
        self
    }

    /// Set a custom storage provider mock
    ///
    /// # Arguments
    ///
    /// * `storage` - Storage provider implementation to use
    ///
    /// # Returns
    ///
    /// Returns self for method chaining
    pub fn with_storage_provider(mut self, storage: Arc<dyn StorageProvider>) -> Self {
        self.storage_provider = Some(storage);
        self
    }

    /// Build the test container
    ///
    /// Creates a service container with the configured mocks. Any mocks not explicitly
    /// configured will use default implementations.
    ///
    /// # Returns
    ///
    /// Returns a configured `ServiceContainer` ready for testing.
    ///
    /// # Errors
    ///
    /// Returns `DIContainerError` if container configuration fails.
    pub async fn build(self) -> DIContainerResult<ServiceContainer> {
        let code_generator = self
            .code_generator
            .unwrap_or_else(|| Arc::new(MockCodeGenerator::new()));

        let standards_validator = self
            .standards_validator
            .unwrap_or_else(|| Arc::new(MockStandardsValidator::new()));

        let storage_provider = self
            .storage_provider
            .unwrap_or_else(|| Arc::new(MockStorageProvider::new()));

        ServiceContainer::builder()
            .with_code_generator(code_generator)
            .with_standards_validator(standards_validator)
            .with_storage_provider(storage_provider)
            .with_event_bus(std::sync::Arc::new(
                workspace_tools::application::EventBus::new(),
            ))
            .build()
    }
}

impl Default for TestContainerBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Create a template context for generation tests
///
/// This function creates a pre-configured template context with common variables
/// used in code generation tests. The context can be customized by adding additional
/// variables as needed.
///
/// # Arguments
///
/// * `project_id` - Project ID for the generation context
///
/// # Returns
///
/// Returns a configured `TemplateContext` ready for use in tests.
///
/// # Example
///
/// ```ignore
/// let mut context = create_mock_context("test-project");
/// context.variables.insert("author".to_string(), "Test Author".to_string());
/// ```
pub fn create_mock_context(project_id: &str) -> TemplateContext {
    let mut variables = HashMap::new();
    variables.insert("project_id".to_string(), project_id.to_string());
    variables.insert("project_name".to_string(), project_id.replace('-', "_"));
    variables.insert("language".to_string(), "rust".to_string());
    variables.insert("version".to_string(), "0.1.0".to_string());

    TemplateContext {
        variables,
        nested: HashMap::new(),
    }
}

/// Create a generation configuration for tests
///
/// This function creates a pre-configured generation configuration with sensible
/// defaults for testing. The configuration can be customized as needed.
///
/// # Arguments
///
/// * `project_id` - Project ID for the generation
///
/// # Returns
///
/// Returns a configured `GenerationConfig` ready for use in tests.
///
/// # Example
///
/// ```ignore
/// let config = create_mock_generation_config("test-project");
/// let context = create_mock_context("test-project");
/// let result = generator.generate(config, context).await?;
/// ```
pub fn create_mock_generation_config(project_id: &str) -> GenerationConfig {
    GenerationConfig {
        project_id: project_id.to_string(),
        validate_output: true,
        update_metadata: true,
        create_audit_trail: true,
        max_retries: 3,
        rollback_on_validation_failure: true,
    }
}

/// Test setup context for complex test scenarios
///
/// Provides a complete setup for testing with pre-configured container,
/// context, and configuration. Useful for integration tests that need
/// multiple components working together.
///
/// # Example
///
/// ```ignore
/// let setup = TestSetup::new("test-project").await?;
/// let result = setup.container
///     .get_code_generator()
///     .generate(setup.config, setup.context)
///     .await?;
/// ```
pub struct TestSetup {
    /// Service container with mocks
    pub container: ServiceContainer,
    /// Template context for generation
    pub context: TemplateContext,
    /// Generation configuration
    pub config: GenerationConfig,
}

impl TestSetup {
    /// Create a new test setup with default configuration
    ///
    /// # Arguments
    ///
    /// * `project_id` - Project ID for the test setup
    ///
    /// # Returns
    ///
    /// Returns a configured `TestSetup` ready for testing.
    ///
    /// # Errors
    ///
    /// Returns `DIContainerError` if container creation fails.
    pub async fn new(project_id: &str) -> DIContainerResult<Self> {
        Ok(Self {
            container: create_test_container().await?,
            context: create_mock_context(project_id),
            config: create_mock_generation_config(project_id),
        })
    }

    /// Create a new test setup with custom container builder
    ///
    /// # Arguments
    ///
    /// * `project_id` - Project ID for the test setup
    /// * `builder` - Custom container builder
    ///
    /// # Returns
    ///
    /// Returns a configured `TestSetup` ready for testing.
    ///
    /// # Errors
    ///
    /// Returns `DIContainerError` if container creation fails.
    pub async fn with_builder(
        project_id: &str,
        builder: TestContainerBuilder,
    ) -> DIContainerResult<Self> {
        Ok(Self {
            container: builder.build().await?,
            context: create_mock_context(project_id),
            config: create_mock_generation_config(project_id),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_create_test_container() {
        let container = create_test_container().await;
        assert!(container.is_ok());

        let container = container.unwrap();
        let _generator = container.get_code_generator();
        let _validator = container.get_standards_validator();
        let _storage = container.get_storage_provider();
    }

    #[tokio::test]
    async fn test_test_container_builder() {
        let container = TestContainerBuilder::new().build().await;
        assert!(container.is_ok());
    }

    #[tokio::test]
    async fn test_test_container_builder_with_custom_mock() {
        let mock = Arc::new(MockCodeGenerator::new());
        mock.add_generated_file("test.rs", "fn test() {}");

        let container = TestContainerBuilder::new()
            .with_code_generator(mock)
            .build()
            .await
            .unwrap();

        let generator = container.get_code_generator();
        let config = create_mock_generation_config("test");
        let context = create_mock_context("test");

        let result = generator.generate(config, context).await.unwrap();
        assert_eq!(result.files.len(), 1);
    }

    #[test]
    fn test_create_mock_context() {
        let context = create_mock_context("my-project");

        assert_eq!(context.variables.get("project_id").unwrap(), "my-project");
        assert_eq!(context.variables.get("project_name").unwrap(), "my_project");
        assert_eq!(context.variables.get("language").unwrap(), "rust");
    }

    #[test]
    fn test_create_mock_generation_config() {
        let config = create_mock_generation_config("test-project");

        assert_eq!(config.project_id, "test-project");
        assert!(config.validate_output);
        assert!(config.update_metadata);
        assert!(config.create_audit_trail);
    }

    #[tokio::test]
    async fn test_test_setup() {
        let setup = TestSetup::new("test-project").await;
        assert!(setup.is_ok());

        let setup = setup.unwrap();
        assert_eq!(setup.config.project_id, "test-project");
        assert_eq!(
            setup.context.variables.get("project_id").unwrap(),
            "test-project"
        );
    }

    #[tokio::test]
    async fn test_test_setup_with_builder() {
        let mock = Arc::new(MockCodeGenerator::new());
        let builder = TestContainerBuilder::new().with_code_generator(mock);

        let setup = TestSetup::with_builder("test-project", builder).await;
        assert!(setup.is_ok());
    }
}
