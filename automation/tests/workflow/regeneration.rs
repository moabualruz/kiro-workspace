#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_regeneration_request_creation() {
        let request = RegenerationRequest::new("project-1".to_string(), RegenerationMode::Full);
        assert_eq!(request.project_id, "project-1");
        assert_eq!(request.mode, RegenerationMode::Full);
        assert!(request.create_snapshot);
        assert!(request.auto_resolve);
    }

    #[test]
    fn test_regeneration_request_with_components() {
        let request =
            RegenerationRequest::new("project-1".to_string(), RegenerationMode::Selective)
                .with_components(vec!["entity1".to_string(), "entity2".to_string()]);
        assert_eq!(request.components.unwrap().len(), 2);
    }

    #[test]
    fn test_regeneration_result_creation() {
        let result = RegenerationResult::new();
        assert!(result.success);
        assert_eq!(result.files_generated, 0);
        assert!(!result.has_unresolved_conflicts());
    }

    #[test]
    fn test_regeneration_conflict_display() {
        let conflict = RegenerationConflict::MetadataConflict {
            entity: "User".to_string(),
            field: "email".to_string(),
            current: "string".to_string(),
            new: "email".to_string(),
        };
        assert!(conflict.to_string().contains("Metadata conflict"));
    }
}

