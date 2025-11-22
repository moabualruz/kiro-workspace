#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_safe_regeneration_engine_creation() {
        let mut metadata = ProjectMetadata::new("project-1", "Project 1", "com.example");
        metadata.entities.push(serde_json::json!({"name": "User"}));
        let engine = SafeRegenerationEngine::new("project-1".to_string(), metadata);
        // Just verify it creates without error
        assert!(engine.validate_metadata_completeness().is_ok());
    }

    #[test]
    fn test_validate_metadata_completeness() {
        let mut metadata = ProjectMetadata::new("project-1", "Project 1", "com.example");
        metadata.entities.push(serde_json::json!({"name": "User"}));

        let engine = SafeRegenerationEngine::new("project-1".to_string(), metadata);
        assert!(engine.validate_metadata_completeness().is_ok());
    }

    #[test]
    fn test_validate_metadata_completeness_missing_project_id() {
        let metadata = ProjectMetadata::new("", "Project 1", "com.example");
        let engine = SafeRegenerationEngine::new("project-1".to_string(), metadata);
        assert!(engine.validate_metadata_completeness().is_err());
    }

    #[test]
    fn test_create_snapshot() {
        let metadata = ProjectMetadata::new("project-1", "Project 1", "com.example");
        let engine = SafeRegenerationEngine::new("project-1".to_string(), metadata.clone());
        let snapshot = engine.create_snapshot();
        assert_eq!(snapshot.id, metadata.id);
    }

    #[test]
    #[ignore]
    fn test_compare_with_previous() {
        let mut current = ProjectMetadata::new("project-1", "Project 1", "com.example");
        current
            .metadata
            .insert("version".to_string(), serde_json::json!("1.0.0"));

        let mut generated = ProjectMetadata::new("project-1", "Project 1", "com.example");
        generated
            .metadata
            .insert("version".to_string(), serde_json::json!("1.1.0"));

        let engine = SafeRegenerationEngine::new("project-1".to_string(), current);
        let changes = engine.compare_with_previous(&generated);
        assert!(changes.contains_key("version"));
    }
}

