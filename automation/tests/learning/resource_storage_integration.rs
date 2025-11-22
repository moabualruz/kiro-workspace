#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resource_type_display() {
        assert_eq!(ResourceType::Boilerplate.to_string(), "boilerplate");
        assert_eq!(ResourceType::Template.to_string(), "template");
        assert_eq!(ResourceType::Standard.to_string(), "standard");
    }

    #[test]
    fn test_config_default() {
        let config = ResourceStorageConfig::default();
        assert!(config.enable_versioning);
        assert_eq!(config.max_versions, 10);
        assert!(config.enable_checksum);
        assert!(config.enable_backup);
    }

    #[test]
    fn test_resource_metadata_creation() {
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
        assert_eq!(metadata.resource_type, ResourceType::Template);
    }

    #[test]
    fn test_checksum_calculation() {
        let content = "test content";
        let checksum1 = calculate_checksum(content);
        let checksum2 = calculate_checksum(content);
        assert_eq!(checksum1, checksum2);

        let different_content = "different content";
        let checksum3 = calculate_checksum(different_content);
        assert_ne!(checksum1, checksum3);
    }
}

