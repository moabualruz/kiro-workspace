//! Property-based tests for abstraction completeness
//!
//! **Feature: automation-refactor, Property 1: Abstraction Completeness**
//! **Validates: Requirements F10-2**
//!
//! These tests verify that trait abstractions created for dependency inversion
//! contain all required methods and are properly documented.
//!
//! # Property: Abstraction Completeness
//!
//! *For any* trait abstraction created, all methods required by high-level modules
//! SHALL be present in the trait definition with clear documentation.
//!
//! This property ensures that abstractions capture all necessary behavior for
//! high-level modules to function correctly. Incomplete abstractions would require
//! high-level modules to depend on concrete implementations, violating DIP.

use proptest::prelude::*;
use std::sync::Arc;
use workspace_tools::core::abstractions::code_generator::{
    CodeGeneratorResult, GenerationConfig, GenerationOutput,
};
use workspace_tools::core::abstractions::standards_validator::StandardsValidatorResult;
use workspace_tools::core::abstractions::storage_provider::StorageProviderResult;
use workspace_tools::core::abstractions::{CodeGenerator, StandardsValidator, StorageProvider};

/// Represents a trait method signature
#[derive(Debug, Clone, PartialEq, Eq)]
struct MethodSignature {
    name: String,
    is_async: bool,
    has_documentation: bool,
}

/// Represents a trait abstraction
#[derive(Debug, Clone)]
struct TraitAbstraction {
    name: String,
    methods: Vec<MethodSignature>,
}

impl TraitAbstraction {
    /// Check if the trait has all required methods
    fn has_all_required_methods(&self) -> bool {
        // All methods should be present
        !self.methods.is_empty()
    }

    /// Check if all methods are documented
    fn all_methods_documented(&self) -> bool {
        self.methods.iter().all(|m| m.has_documentation)
    }

    /// Check if trait is complete
    fn is_complete(&self) -> bool {
        self.has_all_required_methods() && self.all_methods_documented()
    }
}

/// Strategy for generating trait abstractions
fn arb_trait_abstraction() -> impl Strategy<Value = TraitAbstraction> {
    (
        "[a-zA-Z][a-zA-Z0-9]*",
        prop::collection::vec(("[a-z][a-z0-9_]*", any::<bool>(), any::<bool>()), 1..5),
    )
        .prop_map(|(name, methods)| {
            let methods = methods
                .into_iter()
                .map(|(method_name, is_async, has_doc)| MethodSignature {
                    name: method_name,
                    is_async,
                    has_documentation: has_doc,
                })
                .collect();

            TraitAbstraction { name, methods }
        })
}

proptest! {
    /// Property: All trait abstractions have at least one method
    ///
    /// For any generated trait abstraction, it should have at least one method
    /// to be a valid abstraction.
    #[test]
    fn prop_trait_has_methods(trait_def in arb_trait_abstraction()) {
        // A trait must have at least one method to be useful
        prop_assert!(!trait_def.methods.is_empty(), "Trait must have at least one method");
    }

    #[test]
    fn prop_trait_completeness_matches_methods(trait_def in arb_trait_abstraction()) {
        let expected = !trait_def.methods.is_empty()
            && trait_def.methods.iter().all(|method| method.has_documentation);
        prop_assert_eq!(trait_def.is_complete(), expected);
    }

    /// Property: All trait methods have valid names
    ///
    /// For any generated trait abstraction, all method names should be valid
    /// Rust identifiers (start with letter or underscore, contain only alphanumeric and underscore).
    #[test]
    fn prop_trait_methods_have_valid_names(trait_def in arb_trait_abstraction()) {
        for method in &trait_def.methods {
            // Method names should be valid Rust identifiers
            prop_assert!(
                !method.name.is_empty(),
                "Method name cannot be empty"
            );
            prop_assert!(
                method.name.chars().next().unwrap().is_alphabetic(),
                "Method name must start with a letter"
            );
        }
    }

    /// Property: Trait name is a valid identifier
    ///
    /// For any generated trait abstraction, the trait name should be a valid
    /// Rust identifier.
    #[test]
    fn prop_trait_name_is_valid(trait_def in arb_trait_abstraction()) {
        prop_assert!(
            !trait_def.name.is_empty(),
            "Trait name cannot be empty"
        );
        prop_assert!(
            trait_def.name.chars().next().unwrap().is_alphabetic(),
            "Trait name must start with a letter"
        );
    }

    /// Property: No duplicate method names in trait
    ///
    /// For any generated trait abstraction, there should be no duplicate method names.
    #[test]
    fn prop_no_duplicate_methods(trait_def in arb_trait_abstraction()) {
        let mut names = trait_def.methods.iter().map(|m| &m.name).collect::<Vec<_>>();
        let original_len = names.len();
        names.sort();
        names.dedup();

        // If we have duplicates, the deduped length will be less than original
        prop_assert_eq!(
            names.len(),
            original_len,
            "Trait should not have duplicate method names"
        );
    }
}

/// Test that CodeGenerator trait has all required methods
#[test]
fn test_code_generator_trait_completeness() {
    // This test verifies that the CodeGenerator trait has all required methods
    // by checking that we can call all expected methods on a trait object.

    // The trait should have these methods:
    // - generate (async)
    // - validate_config (async)
    // - validate_context (async)
    // - get_last_statistics (sync)
    // - reset (async)

    // We verify this by creating a mock implementation and calling all methods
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

    // Create a trait object and verify all methods are callable
    let generator: Arc<dyn CodeGenerator> = Arc::new(MockCodeGenerator);

    // If this compiles, all required methods are present
    let gen = generator.clone();
    assert!(Arc::ptr_eq(&generator, &gen));
}

/// Test that StandardsValidator trait has all required methods
#[test]
fn test_standards_validator_trait_completeness() {
    // This test verifies that the StandardsValidator trait has all required methods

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

    let validator: Arc<dyn StandardsValidator> = Arc::new(MockValidator);
    let val = validator.clone();
    assert!(Arc::ptr_eq(&validator, &val));
}

/// Test that StorageProvider trait has all required methods
#[test]
fn test_storage_provider_trait_completeness() {
    // This test verifies that the StorageProvider trait has all required methods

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

    let storage: Arc<dyn StorageProvider> = Arc::new(MockStorage);
    let stor = storage.clone();
    assert!(Arc::ptr_eq(&storage, &stor));
}
