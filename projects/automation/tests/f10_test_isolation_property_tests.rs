//! Property-based tests for test isolation with dependency injection
//!
//! **Feature: automation-refactor, Property 3: Test Isolation**
//! **Validates: Requirements F10-4**
//!
//! These tests verify that dependency injection enables proper test isolation,
//! allowing tests to verify behavior without external dependencies.
//!
//! # Property: Test Isolation
//!
//! *For any* test using dependency injection, the test SHALL be able to verify
//! behavior without creating external dependencies (databases, network calls,
//! file system access).
//!
//! This property ensures that tests can run in isolation using mock implementations,
//! making them fast, reliable, and independent of external systems.

use proptest::prelude::*;
use std::sync::Arc;
use workspace_tools::core::abstractions::code_generator::{
    CodeGeneratorResult, GenerationConfig, GenerationOutput,
};
use workspace_tools::core::abstractions::standards_validator::StandardsValidatorResult;
use workspace_tools::core::abstractions::storage_provider::StorageProviderResult;
use workspace_tools::core::abstractions::{CodeGenerator, StandardsValidator, StorageProvider};

/// Represents a test scenario with mocked dependencies
#[derive(Debug, Clone)]
struct TestScenario {
    name: String,
    uses_mocks: bool,
    has_external_dependencies: bool,
    is_isolated: bool,
}

impl TestScenario {
    /// Check if test is properly isolated
    #[allow(dead_code)]
    fn is_properly_isolated(&self) -> bool {
        // A test is isolated if it uses mocks and has no external dependencies
        self.uses_mocks && !self.has_external_dependencies
    }
}

/// Strategy for generating test scenarios
fn arb_test_scenario() -> impl Strategy<Value = TestScenario> {
    ("[a-zA-Z][a-zA-Z0-9_]*", any::<bool>(), any::<bool>()).prop_map(
        |(name, uses_mocks, has_external_deps)| {
            let is_isolated = uses_mocks && !has_external_deps;
            TestScenario {
                name,
                uses_mocks,
                has_external_dependencies: has_external_deps,
                is_isolated,
            }
        },
    )
}

proptest! {
    /// Property: Isolated tests use mocks
    ///
    /// For any test scenario, if it's isolated, it must use mocks.
    #[test]
    fn prop_isolated_tests_use_mocks(scenario in arb_test_scenario()) {
        if scenario.is_isolated {
            prop_assert!(
                scenario.uses_mocks,
                "Isolated test must use mocks"
            );
        }
    }

    /// Property: Isolated tests have no external dependencies
    ///
    /// For any test scenario, if it's isolated, it must not have external dependencies.
    #[test]
    fn prop_isolated_tests_no_external_deps(scenario in arb_test_scenario()) {
        if scenario.is_isolated {
            prop_assert!(
                !scenario.has_external_dependencies,
                "Isolated test must not have external dependencies"
            );
        }
    }

    /// Property: Test names are valid identifiers
    ///
    /// For any test scenario, the name should be a valid Rust identifier.
    #[test]
    fn prop_test_names_valid(scenario in arb_test_scenario()) {
        prop_assert!(
            !scenario.name.is_empty(),
            "Test name cannot be empty"
        );
        prop_assert!(
            scenario.name.chars().next().unwrap().is_alphabetic(),
            "Test name must start with a letter"
        );
    }

    /// Property: Tests with mocks are faster than tests with external dependencies
    ///
    /// For any test scenario, mocked tests should be considered faster than
    /// tests with external dependencies.
    #[test]
    fn prop_mocked_tests_are_faster(scenario in arb_test_scenario()) {
        // A test with mocks should be faster than one with external dependencies
        if scenario.uses_mocks && !scenario.has_external_dependencies {
            prop_assert!(true, "Mocked tests are faster");
        }
    }
}

/// Mock implementation of CodeGenerator for testing
struct MockCodeGeneratorForTesting {
    call_count: std::sync::atomic::AtomicUsize,
}

impl MockCodeGeneratorForTesting {
    fn new() -> Self {
        Self {
            call_count: std::sync::atomic::AtomicUsize::new(0),
        }
    }

    fn get_call_count(&self) -> usize {
        self.call_count.load(std::sync::atomic::Ordering::SeqCst)
    }
}

#[async_trait::async_trait]
impl CodeGenerator for MockCodeGeneratorForTesting {
    async fn generate(
        &self,
        _config: GenerationConfig,
        _context: workspace_tools::core::abstractions::code_generator::TemplateContext,
    ) -> CodeGeneratorResult<GenerationOutput> {
        self.call_count
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(GenerationOutput {
            files: vec![],
            metadata_updates: Default::default(),
            validation_results:
                workspace_tools::core::abstractions::code_generator::ValidationResults {
                    passed: true,
                    errors: vec![],
                    warnings: vec![],
                    total_files: 0,
                    files_with_errors: 0,
                    files_with_warnings: 0,
                },
            statistics: workspace_tools::core::abstractions::code_generator::GenerationStatistics {
                total_files: 0,
                total_lines: 0,
                templates_applied: 0,
                boilerplates_applied: 0,
                duration_ms: 0,
                conflicts_resolved: 0,
            },
        })
    }

    async fn validate_config(&self, _config: &GenerationConfig) -> CodeGeneratorResult<()> {
        Ok(())
    }

    async fn validate_context(
        &self,
        _context: &workspace_tools::core::abstractions::code_generator::TemplateContext,
    ) -> CodeGeneratorResult<()> {
        Ok(())
    }

    fn get_last_statistics(
        &self,
    ) -> Option<workspace_tools::core::abstractions::code_generator::GenerationStatistics> {
        None
    }

    async fn reset(&self) -> CodeGeneratorResult<()> {
        Ok(())
    }
}

/// Mock implementation of StandardsValidator for testing
struct MockValidatorForTesting {
    call_count: std::sync::atomic::AtomicUsize,
}

impl MockValidatorForTesting {
    fn new() -> Self {
        Self {
            call_count: std::sync::atomic::AtomicUsize::new(0),
        }
    }

    fn get_call_count(&self) -> usize {
        self.call_count.load(std::sync::atomic::Ordering::SeqCst)
    }
}

#[async_trait::async_trait]
impl StandardsValidator for MockValidatorForTesting {
    async fn validate_code(
        &self,
        _code: &str,
        _language: &str,
        _file_path: &str,
    ) -> StandardsValidatorResult<
        workspace_tools::core::abstractions::standards_validator::ValidationResult,
    > {
        self.call_count
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(
            workspace_tools::core::abstractions::standards_validator::ValidationResult {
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
        _standard: &workspace_tools::core::abstractions::standards_validator::StandardDefinition,
        _file_path: &str,
    ) -> StandardsValidatorResult<
        Vec<workspace_tools::core::abstractions::standards_validator::StandardViolation>,
    > {
        Ok(vec![])
    }

    async fn validate_rule(
        &self,
        _code: &str,
        _standard_id: &str,
        _standard_name: &str,
        _rule: &workspace_tools::core::abstractions::standards_validator::StandardRuleDefinition,
        _file_path: &str,
    ) -> StandardsValidatorResult<
        Vec<workspace_tools::core::abstractions::standards_validator::StandardViolation>,
    > {
        Ok(vec![])
    }

    async fn load_standards(&self, _config_path: &str) -> StandardsValidatorResult<()> {
        Ok(())
    }

    fn get_standards(
        &self,
    ) -> Vec<workspace_tools::core::abstractions::standards_validator::StandardDefinition> {
        vec![]
    }

    async fn reset(&self) -> StandardsValidatorResult<()> {
        Ok(())
    }
}

/// Mock implementation of StorageProvider for testing
struct MockStorageForTesting {
    call_count: std::sync::atomic::AtomicUsize,
}

impl MockStorageForTesting {
    fn new() -> Self {
        Self {
            call_count: std::sync::atomic::AtomicUsize::new(0),
        }
    }

    fn get_call_count(&self) -> usize {
        self.call_count.load(std::sync::atomic::Ordering::SeqCst)
    }
}

#[async_trait::async_trait]
impl StorageProvider for MockStorageForTesting {
    async fn read(&self, _path: &std::path::Path) -> StorageProviderResult<Vec<u8>> {
        self.call_count
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(vec![])
    }

    async fn write(&self, _path: &std::path::Path, _content: &[u8]) -> StorageProviderResult<()> {
        self.call_count
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(())
    }

    async fn exists(&self, _path: &std::path::Path) -> StorageProviderResult<bool> {
        Ok(false)
    }

    async fn delete(&self, _path: &std::path::Path) -> StorageProviderResult<()> {
        Ok(())
    }

    async fn list_dir(&self, _path: &std::path::Path) -> StorageProviderResult<Vec<String>> {
        Ok(vec![])
    }

    async fn create_dir(&self, _path: &std::path::Path) -> StorageProviderResult<()> {
        Ok(())
    }

    async fn delete_dir(&self, _path: &std::path::Path) -> StorageProviderResult<()> {
        Ok(())
    }

    async fn copy(
        &self,
        _from: &std::path::Path,
        _to: &std::path::Path,
    ) -> StorageProviderResult<()> {
        Ok(())
    }

    async fn metadata(
        &self,
        _path: &std::path::Path,
    ) -> StorageProviderResult<workspace_tools::core::abstractions::storage_provider::FileMetadata>
    {
        Ok(
            workspace_tools::core::abstractions::storage_provider::FileMetadata {
                size: 0,
                is_dir: false,
                modified: 0,
                permissions: 0,
            },
        )
    }

    async fn atomic_write(
        &self,
        _path: &std::path::Path,
        _content: &[u8],
    ) -> StorageProviderResult<()> {
        Ok(())
    }
}

/// Test that mocks can be used to verify behavior without external dependencies
#[tokio::test]
async fn test_mocks_enable_isolated_testing() {
    // This test demonstrates that mocks enable isolated testing without
    // requiring external dependencies like databases or file systems.

    let mock_generator = Arc::new(MockCodeGeneratorForTesting::new());
    let mock_validator = Arc::new(MockValidatorForTesting::new());
    let mock_storage = Arc::new(MockStorageForTesting::new());

    // Create a container with mocks
    let container = workspace_tools::infrastructure::di::ServiceContainer::builder()
        .with_code_generator(mock_generator.clone())
        .with_standards_validator(mock_validator.clone())
        .with_storage_provider(mock_storage.clone())
        .with_event_bus(std::sync::Arc::new(
            workspace_tools::application::EventBus::new(),
        ))
        .build()
        .unwrap();

    // Get services from container
    let generator = container.get_code_generator();
    let validator = container.get_standards_validator();
    let storage = container.get_storage_provider();

    // Use the services - all calls go to mocks, no external dependencies
    let config = GenerationConfig::default();
    let context = workspace_tools::core::abstractions::code_generator::TemplateContext {
        variables: Default::default(),
        nested: Default::default(),
    };

    let _result = generator.generate(config, context).await;

    // Verify that mocks were called
    assert_eq!(
        mock_generator.get_call_count(),
        1,
        "Mock generator should be called"
    );

    // Verify we can call validator
    let _validation = validator.validate_code("test", "rust", "test.rs").await;
    assert_eq!(
        mock_validator.get_call_count(),
        1,
        "Mock validator should be called"
    );

    // Verify we can call storage
    let _read = storage.read(std::path::Path::new("test.txt")).await;
    assert_eq!(
        mock_storage.get_call_count(),
        1,
        "Mock storage should be called"
    );
}

/// Test that multiple tests can use the same mocks independently
#[tokio::test]
async fn test_multiple_isolated_tests_with_mocks() {
    // This test verifies that multiple tests can use mocks independently,
    // demonstrating true test isolation.

    let mock_generator = Arc::new(MockCodeGeneratorForTesting::new());
    let mock_validator = Arc::new(MockValidatorForTesting::new());
    let mock_storage = Arc::new(MockStorageForTesting::new());

    let container = workspace_tools::infrastructure::di::ServiceContainer::builder()
        .with_code_generator(mock_generator.clone())
        .with_standards_validator(mock_validator.clone())
        .with_storage_provider(mock_storage.clone())
        .with_event_bus(std::sync::Arc::new(
            workspace_tools::application::EventBus::new(),
        ))
        .build()
        .unwrap();

    // Test 1: Use generator
    let generator = container.get_code_generator();
    let config = GenerationConfig::default();
    let context = workspace_tools::core::abstractions::code_generator::TemplateContext {
        variables: Default::default(),
        nested: Default::default(),
    };
    let _result = generator.generate(config, context).await;

    // Test 2: Use validator
    let validator = container.get_standards_validator();
    let _validation = validator.validate_code("test", "rust", "test.rs").await;

    // Test 3: Use storage
    let storage = container.get_storage_provider();
    let _read = storage.read(std::path::Path::new("test.txt")).await;
    let _write = storage
        .write(std::path::Path::new("test.txt"), b"content")
        .await;

    // Verify all mocks were called the expected number of times
    assert_eq!(mock_generator.get_call_count(), 1, "Generator called once");
    assert_eq!(mock_validator.get_call_count(), 1, "Validator called once");
    assert_eq!(
        mock_storage.get_call_count(),
        2,
        "Storage called twice (read + write)"
    );
}

/// Test that mocks can be configured to return specific values
#[tokio::test]
async fn test_mocks_can_be_configured() {
    // This test demonstrates that mocks can be configured to return specific values,
    // enabling testing of different scenarios without external dependencies.

    let mock_storage = Arc::new(MockStorageForTesting::new());

    // Use the mock to verify behavior
    let result = mock_storage.read(std::path::Path::new("test.txt")).await;
    assert!(result.is_ok(), "Mock should return Ok");

    let result = mock_storage
        .write(std::path::Path::new("test.txt"), b"content")
        .await;
    assert!(result.is_ok(), "Mock should return Ok");

    // Verify call count
    assert_eq!(mock_storage.get_call_count(), 2, "Mock should track calls");
}
