#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_workspace_metadata_schema() {
        let identity = WorkspaceIdentity::personal("test-workspace");
        let schema = WorkspaceMetadataSchema::new(identity);
        assert!(schema.validate().is_ok());
    }

    #[test]
    fn test_project_metadata_schema() {
        let schema = ProjectMetadataSchema::new("test-project");
        assert!(schema.validate().is_ok());
    }

    #[test]
    fn test_entity_metadata_validation() {
        let entity = EntityMetadata {
            name: "User".to_string(),
            description: None,
            fields: vec![FieldMetadata {
                name: "id".to_string(),
                field_type: "string".to_string(),
                required: true,
                description: None,
            }],
            relationships: Vec::new(),
        };
        assert!(entity.validate().is_ok());
    }

    #[test]
    fn test_invalid_entity_metadata() {
        let entity = EntityMetadata {
            name: "".to_string(),
            description: None,
            fields: Vec::new(),
            relationships: Vec::new(),
        };
        assert!(entity.validate().is_err());
    }
}

