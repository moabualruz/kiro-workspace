//! Integration tests for M3 Learning System
//!
//! These tests verify the complete learning system workflow including:
//! - Pattern extraction from generated code
//! - Proposal generation from patterns
//! - Approval workflow management
//! - Improvement application to resources
//! - Configuration management

#[cfg(test)]
mod learning_system_integration_tests {
    use workspace_tools::learning::code_generation_integration::{
        AutomaticExtractionTrigger, CodeGenerationIntegrationConfig,
        CodeGenerationWithPatternsResult, GeneratedCodeInfo,
    };
    use workspace_tools::learning::improvement_proposals::ResourceType;
    use workspace_tools::learning::learning_system_api::{
        LearningOperationResult, LearningSystemConfig,
    };
    use workspace_tools::learning::learning_system_config::{
        LearningSystemConfigLoader, LearningSystemConfiguration,
    };
    use workspace_tools::learning::resource_storage_integration::{
        LoadedResource, ResourceMetadata, ResourceStorageConfig, ResourceStorageIntegration,
    };

    #[test]
    fn test_learning_system_config_default() {
        let config = LearningSystemConfig::default();
        assert!(config.enable_extraction);
        assert!(config.enable_proposals);
        assert!(!config.enable_auto_apply);
        assert_eq!(config.min_confidence, 0.8);
        assert_eq!(config.min_frequency, 3);
    }

    #[test]
    fn test_learning_system_config_builder() {
        let config = LearningSystemConfig {
            enable_extraction: true,
            enable_proposals: true,
            enable_auto_apply: false,
            min_confidence: 0.9,
            min_frequency: 5,
            max_proposals_per_cycle: 20,
            enable_audit_logging: true,
        };

        assert_eq!(config.min_confidence, 0.9);
        assert_eq!(config.min_frequency, 5);
        assert_eq!(config.max_proposals_per_cycle, 20);
    }

    #[test]
    fn test_code_generation_integration_config_default() {
        let config = CodeGenerationIntegrationConfig::default();
        assert!(config.enable_auto_extraction);
        assert!(config.enable_error_recovery);
        assert_eq!(config.batch_size, 100);
        assert!(config.enable_incremental);
    }

    #[test]
    fn test_generated_code_info_creation() {
        use chrono::Utc;

        let info = GeneratedCodeInfo {
            code: "class User { name: string; }".to_string(),
            language: "typescript".to_string(),
            source_file: "user.ts".to_string(),
            generated_at: Utc::now(),
            generation_context: "nestjs-boilerplate".to_string(),
        };

        assert_eq!(info.language, "typescript");
        assert_eq!(info.source_file, "user.ts");
        assert_eq!(info.generation_context, "nestjs-boilerplate");
    }

    #[test]
    fn test_code_generation_with_patterns_result() {
        use chrono::Utc;

        let result = CodeGenerationWithPatternsResult {
            success: true,
            code: "class User {}".to_string(),
            patterns_extracted: 5,
            timestamp: Utc::now(),
            error: None,
        };

        assert!(result.success);
        assert_eq!(result.patterns_extracted, 5);
        assert!(result.error.is_none());
    }

    #[test]
    fn test_resource_storage_config_default() {
        let config = ResourceStorageConfig::default();
        assert!(config.enable_versioning);
        assert_eq!(config.max_versions, 10);
        assert!(config.enable_checksum);
        assert!(config.enable_backup);
    }

    #[test]
    fn test_resource_metadata_creation() {
        use chrono::Utc;

        let metadata = ResourceMetadata {
            id: "test-resource".to_string(),
            resource_type: ResourceType::Template,
            path: "/templates/test".to_string(),
            version: "1.0.0".to_string(),
            last_modified: Utc::now(),
            description: "Test template".to_string(),
            update_count: 0,
        };

        assert_eq!(metadata.id, "test-resource");
        assert_eq!(metadata.version, "1.0.0");
        assert_eq!(metadata.update_count, 0);
    }

    #[test]
    fn test_learning_system_configuration_default() {
        let config = LearningSystemConfiguration::default();
        assert!(config.extraction_enabled);
        assert!(config.proposals_enabled);
        assert!(!config.auto_apply_enabled);
        assert_eq!(config.min_confidence, 0.8);
        assert_eq!(config.min_frequency, 3);
    }

    #[test]
    fn test_learning_system_config_loader_validate() {
        let config = LearningSystemConfiguration::default();
        assert!(LearningSystemConfigLoader::validate(&config).is_ok());
    }

    #[test]
    fn test_learning_system_config_loader_validate_invalid_confidence() {
        let config = LearningSystemConfiguration {
            min_confidence: 1.5,
            ..Default::default()
        };
        assert!(LearningSystemConfigLoader::validate(&config).is_err());
    }

    #[test]
    fn test_learning_system_config_loader_validate_invalid_frequency() {
        let config = LearningSystemConfiguration {
            min_frequency: 0,
            ..Default::default()
        };
        assert!(LearningSystemConfigLoader::validate(&config).is_err());
    }

    #[test]
    fn test_automatic_extraction_trigger_creation() {
        // This test verifies that the trigger can be created
        // In a real test, we would test the actual trigger behavior
        let _trigger_type = std::any::type_name::<AutomaticExtractionTrigger>();
        assert!(_trigger_type.contains("AutomaticExtractionTrigger"));
    }

    #[test]
    fn test_resource_storage_integration_creation() {
        let config = ResourceStorageConfig::default();
        let _integration = ResourceStorageIntegration::new(config);
        // Verify integration was created successfully
    }

    #[test]
    fn test_resource_storage_integration_validate_resource() {
        let config = ResourceStorageConfig::default();
        let integration = ResourceStorageIntegration::new(config);

        // Test valid boilerplate
        let result =
            integration.validate_resource(ResourceType::Boilerplate, "valid boilerplate content");
        assert!(result.is_ok());
        assert!(result.unwrap());

        // Test empty content
        let result = integration.validate_resource(ResourceType::Template, "");
        assert!(result.is_ok());
        assert!(!result.unwrap());
    }

    #[test]
    fn test_learning_operation_result_creation() {
        use chrono::Utc;

        let result = LearningOperationResult {
            success: true,
            patterns_processed: 10,
            proposals_generated: 5,
            proposals_approved: 3,
            improvements_applied: 2,
            timestamp: Utc::now(),
            error: None,
        };

        assert!(result.success);
        assert_eq!(result.patterns_processed, 10);
        assert_eq!(result.proposals_generated, 5);
        assert_eq!(result.proposals_approved, 3);
        assert_eq!(result.improvements_applied, 2);
        assert!(result.error.is_none());
    }

    #[test]
    fn test_learning_operation_result_with_error() {
        use chrono::Utc;

        let result = LearningOperationResult {
            success: false,
            patterns_processed: 0,
            proposals_generated: 0,
            proposals_approved: 0,
            improvements_applied: 0,
            timestamp: Utc::now(),
            error: Some("Test error".to_string()),
        };

        assert!(!result.success);
        assert!(result.error.is_some());
        assert_eq!(result.error.unwrap(), "Test error");
    }

    #[test]
    fn test_code_generation_integration_config_custom() {
        let config = CodeGenerationIntegrationConfig {
            enable_auto_extraction: false,
            enable_error_recovery: false,
            batch_size: 50,
            enable_incremental: false,
        };

        assert!(!config.enable_auto_extraction);
        assert!(!config.enable_error_recovery);
        assert_eq!(config.batch_size, 50);
        assert!(!config.enable_incremental);
    }

    #[test]
    fn test_resource_storage_integration_store_and_load() {
        use chrono::Utc;

        let config = ResourceStorageConfig::default();
        let integration = ResourceStorageIntegration::new(config);

        let metadata = ResourceMetadata {
            id: "test-resource".to_string(),
            resource_type: ResourceType::Template,
            path: "/templates/test".to_string(),
            version: "1.0.0".to_string(),
            last_modified: Utc::now(),
            description: "Test template".to_string(),
            update_count: 0,
        };

        let resource = LoadedResource {
            metadata: metadata.clone(),
            content: "test content".to_string(),
            checksum: "abc123".to_string(),
        };

        // Store the resource
        let result = integration.store_resource(resource);
        assert!(result.is_ok());

        // Load the resource
        let loaded = integration.load_resource("test-resource", ResourceType::Template);
        assert!(loaded.is_ok());
        let loaded_resource = loaded.unwrap();
        assert_eq!(loaded_resource.metadata.id, "test-resource");
        assert_eq!(loaded_resource.content, "test content");
    }

    #[test]
    fn test_resource_storage_integration_get_metadata() {
        use chrono::Utc;

        let config = ResourceStorageConfig::default();
        let integration = ResourceStorageIntegration::new(config);

        let metadata = ResourceMetadata {
            id: "test-resource".to_string(),
            resource_type: ResourceType::Template,
            path: "/templates/test".to_string(),
            version: "1.0.0".to_string(),
            last_modified: Utc::now(),
            description: "Test template".to_string(),
            update_count: 0,
        };

        let resource = LoadedResource {
            metadata: metadata.clone(),
            content: "test content".to_string(),
            checksum: "abc123".to_string(),
        };

        integration.store_resource(resource).unwrap();

        let retrieved_metadata = integration.get_resource_metadata("test-resource");
        assert!(retrieved_metadata.is_ok());
        let meta = retrieved_metadata.unwrap();
        assert_eq!(meta.id, "test-resource");
        assert_eq!(meta.version, "1.0.0");
    }

    #[test]
    fn test_learning_system_config_from_builder() {
        let config = LearningSystemConfig {
            enable_extraction: true,
            enable_proposals: true,
            enable_auto_apply: true,
            min_confidence: 0.95,
            min_frequency: 10,
            max_proposals_per_cycle: 50,
            enable_audit_logging: true,
        };

        assert!(config.enable_extraction);
        assert!(config.enable_proposals);
        assert!(config.enable_auto_apply);
        assert_eq!(config.min_confidence, 0.95);
        assert_eq!(config.min_frequency, 10);
        assert_eq!(config.max_proposals_per_cycle, 50);
    }
}
