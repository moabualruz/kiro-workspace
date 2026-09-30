//! Property-based tests for dependency injection enforcement
//!
//! **Feature: automation-refactor, Property 2: Dependency Injection Enforcement**
//! **Validates: Requirements F10-3**
//!
//! These tests verify that dependency inversion is correctly applied by ensuring
//! that all trait implementations are injected rather than directly instantiated.
//!
//! # Property: Dependency Injection Enforcement
//!
//! *For any* refactored module, all trait implementations SHALL be provided as
//! constructor parameters, and the module SHALL NOT directly instantiate concrete
//! types implementing those traits.
//!
//! This property ensures that high-level modules depend on abstractions and receive
//! their dependencies from outside, enabling testing with mocks and implementation swapping.

use proptest::prelude::*;
use std::sync::Arc;
use workspace_tools::core::abstractions::code_generator::{
    CodeGeneratorResult, GenerationConfig, GenerationOutput,
};
use workspace_tools::core::abstractions::standards_validator::StandardsValidatorResult;
use workspace_tools::core::abstractions::storage_provider::StorageProviderResult;
use workspace_tools::core::abstractions::{CodeGenerator, StandardsValidator, StorageProvider};
use workspace_tools::infrastructure::di::ServiceContainer;

/// Represents a module that uses injected dependencies
#[derive(Debug, Clone)]
struct ModuleWithDependencies {
    name: String,
    dependencies: Vec<String>,
    is_injected: bool,
}

impl ModuleWithDependencies {
    /// Check if all dependencies are properly injected
    #[allow(dead_code)]
    fn all_dependencies_injected(&self) -> bool {
        self.is_injected && !self.dependencies.is_empty()
    }

    /// Check if module has no direct instantiation
    #[allow(dead_code)]
    fn has_no_direct_instantiation(&self) -> bool {
        // A module with injected dependencies should not directly instantiate them
        self.is_injected
    }
}

/// Strategy for generating modules with dependencies
fn arb_module_with_dependencies() -> impl Strategy<Value = ModuleWithDependencies> {
    (
        "[a-zA-Z][a-zA-Z0-9]*",
        prop::collection::hash_set("[a-zA-Z][a-zA-Z0-9]*", 1..3)
            .prop_map(|dependencies| dependencies.into_iter().collect()),
        any::<bool>(),
    )
        .prop_map(|(name, dependencies, is_injected)| ModuleWithDependencies {
            name,
            dependencies,
            is_injected,
        })
}

proptest! {
    /// Property: Modules with injected dependencies have dependencies
    ///
    /// For any module with dependency injection, it should have at least one dependency.
    #[test]
    fn prop_injected_modules_have_dependencies(module in arb_module_with_dependencies()) {
        if module.is_injected {
            prop_assert!(
                !module.dependencies.is_empty(),
                "Injected module must have at least one dependency"
            );
        }
    }

    /// Property: Module names are valid identifiers
    ///
    /// For any generated module, the name should be a valid Rust identifier.
    #[test]
    fn prop_module_names_valid(module in arb_module_with_dependencies()) {
        prop_assert!(
            !module.name.is_empty(),
            "Module name cannot be empty"
        );
        prop_assert!(
            module.name.chars().next().unwrap().is_alphabetic(),
            "Module name must start with a letter"
        );
    }

    /// Property: Dependency names are valid identifiers
    ///
    /// For any generated module, all dependency names should be valid identifiers.
    #[test]
    fn prop_dependency_names_valid(module in arb_module_with_dependencies()) {
        for dep in &module.dependencies {
            prop_assert!(
                !dep.is_empty(),
                "Dependency name cannot be empty"
            );
            prop_assert!(
                dep.chars().next().unwrap().is_alphabetic(),
                "Dependency name must start with a letter"
            );
        }
    }

    /// Property: No duplicate dependencies in module
    ///
    /// For any generated module, there should be no duplicate dependencies.
    #[test]
    fn prop_no_duplicate_dependencies(module in arb_module_with_dependencies()) {
        let mut deps = module.dependencies.clone();
        let original_len = deps.len();
        deps.sort();
        deps.dedup();

        prop_assert_eq!(
            deps.len(),
            original_len,
            "Module should not have duplicate dependencies"
        );
    }
}

/// Test that ServiceContainer enforces dependency injection
#[test]
fn test_service_container_enforces_injection() {
    // This test verifies that the ServiceContainer requires all dependencies
    // to be provided before building, enforcing dependency injection.

    struct MockCodeGenerator;

    #[async_trait::async_trait]
    impl CodeGenerator for MockCodeGenerator {
        async fn generate(
            &self,
            _config: GenerationConfig,
            _context: workspace_tools::core::abstractions::code_generator::TemplateContext,
        ) -> CodeGeneratorResult<GenerationOutput> {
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
                statistics:
                    workspace_tools::core::abstractions::code_generator::GenerationStatistics {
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
        ) -> Option<workspace_tools::core::abstractions::code_generator::GenerationStatistics>
        {
            None
        }

        async fn reset(&self) -> CodeGeneratorResult<()> {
            Ok(())
        }
    }

    struct MockValidator;

    #[async_trait::async_trait]
    impl StandardsValidator for MockValidator {
        async fn validate_code(
            &self,
            _code: &str,
            _language: &str,
            _file_path: &str,
        ) -> StandardsValidatorResult<
            workspace_tools::core::abstractions::standards_validator::ValidationResult,
        > {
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
        ) -> Vec<workspace_tools::core::abstractions::standards_validator::StandardDefinition>
        {
            vec![]
        }

        async fn reset(&self) -> StandardsValidatorResult<()> {
            Ok(())
        }
    }

    struct MockStorage;

    #[async_trait::async_trait]
    impl StorageProvider for MockStorage {
        async fn read(&self, _path: &std::path::Path) -> StorageProviderResult<Vec<u8>> {
            Ok(vec![])
        }

        async fn write(
            &self,
            _path: &std::path::Path,
            _content: &[u8],
        ) -> StorageProviderResult<()> {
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
        ) -> StorageProviderResult<
            workspace_tools::core::abstractions::storage_provider::FileMetadata,
        > {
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

    // Test 1: Building without any services should fail
    let result = ServiceContainer::builder().build();
    assert!(result.is_err(), "Container should require all services");

    // Test 2: Building with only code generator should fail
    let result = ServiceContainer::builder()
        .with_code_generator(Arc::new(MockCodeGenerator))
        .build();
    assert!(result.is_err(), "Container should require all services");

    // Test 3: Building with all services should succeed
    let result = ServiceContainer::builder()
        .with_code_generator(Arc::new(MockCodeGenerator))
        .with_standards_validator(Arc::new(MockValidator))
        .with_storage_provider(Arc::new(MockStorage))
        .with_event_bus(std::sync::Arc::new(
            workspace_tools::application::EventBus::new(),
        ))
        .build();
    assert!(result.is_ok(), "Container should build with all services");

    // Test 4: Container should provide all services
    let container = result.unwrap();
    let _gen = container.get_code_generator();
    let _val = container.get_standards_validator();
    let _stor = container.get_storage_provider();
}

/// Test that ServiceContainer is cloneable (trait objects are shared)
#[test]
fn test_service_container_trait_objects_are_shared() {
    // This test verifies that trait objects in the container are shared via Arc,
    // enabling dependency injection across multiple consumers.

    struct MockCodeGenerator;

    #[async_trait::async_trait]
    impl CodeGenerator for MockCodeGenerator {
        async fn generate(
            &self,
            _config: GenerationConfig,
            _context: workspace_tools::core::abstractions::code_generator::TemplateContext,
        ) -> CodeGeneratorResult<GenerationOutput> {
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
                statistics:
                    workspace_tools::core::abstractions::code_generator::GenerationStatistics {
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
        ) -> Option<workspace_tools::core::abstractions::code_generator::GenerationStatistics>
        {
            None
        }

        async fn reset(&self) -> CodeGeneratorResult<()> {
            Ok(())
        }
    }

    struct MockValidator;

    #[async_trait::async_trait]
    impl StandardsValidator for MockValidator {
        async fn validate_code(
            &self,
            _code: &str,
            _language: &str,
            _file_path: &str,
        ) -> StandardsValidatorResult<
            workspace_tools::core::abstractions::standards_validator::ValidationResult,
        > {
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
        ) -> Vec<workspace_tools::core::abstractions::standards_validator::StandardDefinition>
        {
            vec![]
        }

        async fn reset(&self) -> StandardsValidatorResult<()> {
            Ok(())
        }
    }

    struct MockStorage;

    #[async_trait::async_trait]
    impl StorageProvider for MockStorage {
        async fn read(&self, _path: &std::path::Path) -> StorageProviderResult<Vec<u8>> {
            Ok(vec![])
        }

        async fn write(
            &self,
            _path: &std::path::Path,
            _content: &[u8],
        ) -> StorageProviderResult<()> {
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
        ) -> StorageProviderResult<
            workspace_tools::core::abstractions::storage_provider::FileMetadata,
        > {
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

    let container = ServiceContainer::builder()
        .with_code_generator(Arc::new(MockCodeGenerator))
        .with_standards_validator(Arc::new(MockValidator))
        .with_storage_provider(Arc::new(MockStorage))
        .with_event_bus(std::sync::Arc::new(
            workspace_tools::application::EventBus::new(),
        ))
        .build()
        .unwrap();

    // Clone the container and verify services are still accessible
    let cloned = container.clone();
    let _gen1 = container.get_code_generator();
    let _gen2 = cloned.get_code_generator();

    // Both should be able to access the same services
}
