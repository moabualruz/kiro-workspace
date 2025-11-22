#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_conflict_detector_creation() {
        let current = ProjectMetadata::new("proj1", "Project 1", "com.example");
        let generated = ProjectMetadata::new("proj2", "Project 2", "com.example");
        let detector = ConflictDetector::new(current, generated);
        assert_eq!(detector.detect_conflicts().len(), 0);
    }

    #[test]
    #[ignore]
    fn test_detect_version_conflict() {
        let mut current = ProjectMetadata::new("proj1", "Project 1", "com.example");
        let mut generated = ProjectMetadata::new("proj2", "Project 2", "com.example");
        current
            .metadata
            .insert("version".to_string(), serde_json::json!("1.0.0"));
        generated
            .metadata
            .insert("version".to_string(), serde_json::json!("1.1.0"));

        let detector = ConflictDetector::new(current, generated);
        let conflicts = detector.detect_conflicts();
        assert!(!conflicts.is_empty());
    }
}

