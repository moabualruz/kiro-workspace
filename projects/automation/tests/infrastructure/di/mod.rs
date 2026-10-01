use std::sync::Arc;
use workspace_tools::application::EventBus;
use workspace_tools::core::abstractions::{CodeGenerator, StandardsValidator, StorageProvider};
use workspace_tools::infrastructure::di::*;

/// Mock code generator for testing
struct MockCodeGenerator;

#[async_trait::async_trait]
impl CodeGenerator for MockCodeGenerator {
    async fn generate(
        &self,
        _config: workspace_tools::core::abstractions::code_generator::GenerationConfig,
        _context: workspace_tools::core::abstractions::code_generator::TemplateContext,
    ) -> workspace_tools::core::abstractions::code_generator::CodeGeneratorResult<
        workspace_tools::core::abstractions::code_generator::GenerationOutput,
    > {
        Ok(
            workspace_tools::core::abstractions::code_generator::GenerationOutput {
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
            },
        )
    }

    async fn validate_config(
        &self,
        _config: &workspace_tools::core::abstractions::code_generator::GenerationConfig,
    ) -> workspace_tools::core::abstractions::code_generator::CodeGeneratorResult<()> {
        Ok(())
    }

    async fn validate_context(
        &self,
        _context: &workspace_tools::core::abstractions::code_generator::TemplateContext,
    ) -> workspace_tools::core::abstractions::code_generator::CodeGeneratorResult<()> {
        Ok(())
    }

    fn get_last_statistics(
        &self,
    ) -> Option<workspace_tools::core::abstractions::code_generator::GenerationStatistics> {
        None
    }

    async fn reset(
        &self,
    ) -> workspace_tools::core::abstractions::code_generator::CodeGeneratorResult<()> {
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
    ) -> workspace_tools::core::abstractions::standards_validator::StandardsValidatorResult<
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
    ) -> workspace_tools::core::abstractions::standards_validator::StandardsValidatorResult<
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
    ) -> workspace_tools::core::abstractions::standards_validator::StandardsValidatorResult<
        Vec<workspace_tools::core::abstractions::standards_validator::StandardViolation>,
    > {
        Ok(vec![])
    }

    async fn load_standards(
        &self,
        _config_path: &str,
    ) -> workspace_tools::core::abstractions::standards_validator::StandardsValidatorResult<()>
    {
        Ok(())
    }

    fn get_standards(
        &self,
    ) -> Vec<workspace_tools::core::abstractions::standards_validator::StandardDefinition> {
        vec![]
    }

    async fn reset(
        &self,
    ) -> workspace_tools::core::abstractions::standards_validator::StandardsValidatorResult<()>
    {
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
    ) -> workspace_tools::core::abstractions::storage_provider::StorageProviderResult<Vec<u8>> {
        Ok(vec![])
    }

    async fn write(
        &self,
        _path: &std::path::Path,
        _content: &[u8],
    ) -> workspace_tools::core::abstractions::storage_provider::StorageProviderResult<()> {
        Ok(())
    }

    async fn exists(
        &self,
        _path: &std::path::Path,
    ) -> workspace_tools::core::abstractions::storage_provider::StorageProviderResult<bool> {
        Ok(false)
    }

    async fn delete(
        &self,
        _path: &std::path::Path,
    ) -> workspace_tools::core::abstractions::storage_provider::StorageProviderResult<()> {
        Ok(())
    }

    async fn list_dir(
        &self,
        _path: &std::path::Path,
    ) -> workspace_tools::core::abstractions::storage_provider::StorageProviderResult<Vec<String>>
    {
        Ok(vec![])
    }

    async fn create_dir(
        &self,
        _path: &std::path::Path,
    ) -> workspace_tools::core::abstractions::storage_provider::StorageProviderResult<()> {
        Ok(())
    }

    async fn delete_dir(
        &self,
        _path: &std::path::Path,
    ) -> workspace_tools::core::abstractions::storage_provider::StorageProviderResult<()> {
        Ok(())
    }

    async fn copy(
        &self,
        _from: &std::path::Path,
        _to: &std::path::Path,
    ) -> workspace_tools::core::abstractions::storage_provider::StorageProviderResult<()> {
        Ok(())
    }

    async fn metadata(
        &self,
        _path: &std::path::Path,
    ) -> workspace_tools::core::abstractions::storage_provider::StorageProviderResult<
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
    ) -> workspace_tools::core::abstractions::storage_provider::StorageProviderResult<()> {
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
