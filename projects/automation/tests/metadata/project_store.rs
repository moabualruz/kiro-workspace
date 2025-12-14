#[cfg(test)]
use serde_json::json;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_project_metadata_creation() {
        let metadata = ProjectMetadata::new("proj-1", "Test Project", "com.test.project");
        assert_eq!(metadata.id, "proj-1");
        assert_eq!(metadata.name, "Test Project");
        assert_eq!(metadata.namespace, "com.test.project");
        assert!(metadata.validate().is_ok());
    }

    #[test]
    fn test_project_metadata_validation() {
        let mut metadata = ProjectMetadata::new("proj-1", "Test Project", "com.test.project");
        metadata.id = String::new();
        assert!(metadata.validate().is_err());
    }

    #[test]
    fn test_metadata_normalizer_deduplication() {
        let normalizer = MetadataNormalizer::new();
        let mut metadata = ProjectMetadata::new("proj-1", "Test Project", "com.test.project");

        metadata.entities = vec![
            json!({"name": "User"}),
            json!({"name": "User"}),
            json!({"name": "Order"}),
        ];

        assert!(normalizer.normalize(&mut metadata).is_ok());
        assert_eq!(metadata.entities.len(), 2);
    }

    #[test]
    fn test_metadata_normalizer_compliance_deduplication() {
        let normalizer = MetadataNormalizer::new();
        let mut metadata = ProjectMetadata::new("proj-1", "Test Project", "com.test.project");

        metadata.compliance_requirements = vec![
            "HIPAA".to_string(),
            "HIPAA".to_string(),
            "PCI-DSS".to_string(),
        ];

        assert!(normalizer.normalize(&mut metadata).is_ok());
        assert_eq!(metadata.compliance_requirements.len(), 2);
    }
}

