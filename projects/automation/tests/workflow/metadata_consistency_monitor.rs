#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_consistency_issue_creation() {
        let issue = ConsistencyIssue {
            issue_type: ConsistencyIssueType::OrphanedReference,
            severity: IssueSeverity::High,
            description: "Test issue".to_string(),
            affected_resources: vec!["resource1".to_string()],
            remediation: "Fix it".to_string(),
            detected_at: Local::now().to_rfc3339(),
        };

        assert_eq!(issue.issue_type, ConsistencyIssueType::OrphanedReference);
        assert_eq!(issue.severity, IssueSeverity::High);
    }

    #[test]
    fn test_consistency_check_result_add_issue() {
        let mut result = ConsistencyCheckResult::new();
        let issue = ConsistencyIssue {
            issue_type: ConsistencyIssueType::OrphanedReference,
            severity: IssueSeverity::Critical,
            description: "Test".to_string(),
            affected_resources: vec![],
            remediation: "Fix".to_string(),
            detected_at: Local::now().to_rfc3339(),
        };

        result.add_issue(issue);

        assert_eq!(result.total_issues, 1);
        assert_eq!(result.critical_count, 1);
        assert!(!result.passed);
    }

    #[test]
    fn test_orphaned_reference_detector() {
        let mut metadata = HashMap::new();
        let mut projects = Vec::new();
        let mut project = serde_json::Map::new();
        project.insert("name".to_string(), serde_json::json!("test-project"));
        project.insert("path".to_string(), serde_json::json!("/nonexistent/path"));
        projects.push(serde_json::json!(project));
        metadata.insert("projects".to_string(), serde_json::json!(projects));

        let issues = OrphanedReferenceDetector::detect_orphaned_references(&metadata);
        assert!(!issues.is_empty());
        assert_eq!(
            issues[0].issue_type,
            ConsistencyIssueType::OrphanedReference
        );
    }

    #[test]
    fn test_schema_violation_detector() {
        let metadata = HashMap::new();
        let issues = SchemaViolationDetector::detect_schema_violations(&metadata);
        assert!(!issues.is_empty());
        assert_eq!(issues[0].issue_type, ConsistencyIssueType::SchemaViolation);
    }

    #[test]
    fn test_circular_dependency_detector_no_cycle() {
        let mut metadata = HashMap::new();
        let mut projects = Vec::new();

        let mut project1 = serde_json::Map::new();
        project1.insert("name".to_string(), serde_json::json!("project-a"));
        project1.insert("dependencies".to_string(), serde_json::json!(["project-b"]));
        projects.push(serde_json::json!(project1));

        let mut project2 = serde_json::Map::new();
        project2.insert("name".to_string(), serde_json::json!("project-b"));
        project2.insert("dependencies".to_string(), serde_json::json!([]));
        projects.push(serde_json::json!(project2));

        metadata.insert("projects".to_string(), serde_json::json!(projects));

        let issues = CircularDependencyDetector::detect_circular_dependencies(&metadata);
        assert!(issues.is_empty());
    }

    #[test]
    fn test_metadata_consistency_monitor() {
        let mut metadata = HashMap::new();
        metadata.insert("workspace_id".to_string(), serde_json::json!("test-ws"));
        metadata.insert("workspace_type".to_string(), serde_json::json!("personal"));
        metadata.insert("version".to_string(), serde_json::json!("1.0.0"));

        let result = MetadataConsistencyMonitor::check_consistency(&metadata);
        assert_eq!(result.total_issues, 0);
        assert!(result.passed);
    }

    #[test]
    fn test_issue_severity_ordering() {
        assert!(IssueSeverity::Low < IssueSeverity::Medium);
        assert!(IssueSeverity::Medium < IssueSeverity::High);
        assert!(IssueSeverity::High < IssueSeverity::Critical);
    }

    #[test]
    fn test_consistency_issue_type_display() {
        assert_eq!(
            ConsistencyIssueType::OrphanedReference.to_string(),
            "Orphaned Reference"
        );
        assert_eq!(
            ConsistencyIssueType::CircularDependency.to_string(),
            "Circular Dependency"
        );
    }
}

