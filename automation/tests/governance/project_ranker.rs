#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn create_test_projects() -> Vec<ProjectCompliance> {
        let mut violations_by_severity_1 = HashMap::new();
        violations_by_severity_1.insert("Critical".to_string(), 2);
        violations_by_severity_1.insert("High".to_string(), 3);

        let mut violations_by_standard_1 = HashMap::new();
        violations_by_standard_1.insert("std-001".to_string(), 5);

        let mut violations_by_severity_2 = HashMap::new();
        violations_by_severity_2.insert("High".to_string(), 1);
        violations_by_severity_2.insert("Medium".to_string(), 2);

        let mut violations_by_standard_2 = HashMap::new();
        violations_by_standard_2.insert("std-002".to_string(), 3);

        vec![
            ProjectCompliance {
                project_id: "proj-001".to_string(),
                project_name: "Project 1".to_string(),
                compliance_percentage: 80.0,
                violation_count: 5,
                violations_by_severity: violations_by_severity_1,
                violations_by_standard: violations_by_standard_1,
                remediation_status: RemediationStatus::new(),
                last_updated: chrono::Utc::now(),
            },
            ProjectCompliance {
                project_id: "proj-002".to_string(),
                project_name: "Project 2".to_string(),
                compliance_percentage: 90.0,
                violation_count: 3,
                violations_by_severity: violations_by_severity_2,
                violations_by_standard: violations_by_standard_2,
                remediation_status: RemediationStatus::new(),
                last_updated: chrono::Utc::now() - chrono::Duration::days(1),
            },
        ]
    }

    #[tokio::test]
    async fn test_rank_projects_by_violation_count() {
        let ranker = DefaultProjectRanker::new();
        let projects = create_test_projects();

        let ranked = ranker
            .rank_projects(projects, RankingCriteria::ViolationCount)
            .await
            .expect("Should rank projects");

        assert_eq!(ranked.len(), 2);
        assert_eq!(ranked[0].project_id, "proj-002"); // 3 violations
        assert_eq!(ranked[0].rank, 1);
        assert_eq!(ranked[1].project_id, "proj-001"); // 5 violations
        assert_eq!(ranked[1].rank, 2);
    }

    #[tokio::test]
    async fn test_rank_projects_by_compliance_percentage() {
        let ranker = DefaultProjectRanker::new();
        let projects = create_test_projects();

        let ranked = ranker
            .rank_projects(projects, RankingCriteria::CompliancePercentage)
            .await
            .expect("Should rank projects");

        assert_eq!(ranked.len(), 2);
        assert_eq!(ranked[0].project_id, "proj-002"); // 90%
        assert_eq!(ranked[0].rank, 1);
        assert_eq!(ranked[1].project_id, "proj-001"); // 80%
        assert_eq!(ranked[1].rank, 2);
    }

    #[tokio::test]
    async fn test_rank_projects_by_severity() {
        let ranker = DefaultProjectRanker::new();
        let projects = create_test_projects();

        let ranked = ranker
            .rank_projects(projects, RankingCriteria::Severity)
            .await
            .expect("Should rank projects");

        assert_eq!(ranked.len(), 2);
        // proj-001 has 2 critical violations, proj-002 has 0
        assert_eq!(ranked[0].project_id, "proj-001");
        assert_eq!(ranked[0].rank, 1);
        assert_eq!(ranked[1].project_id, "proj-002");
        assert_eq!(ranked[1].rank, 2);
    }

    #[tokio::test]
    async fn test_rank_projects_by_last_updated() {
        let ranker = DefaultProjectRanker::new();
        let projects = create_test_projects();

        let ranked = ranker
            .rank_projects(projects, RankingCriteria::LastUpdated)
            .await
            .expect("Should rank projects");

        assert_eq!(ranked.len(), 2);
        // proj-001 was updated more recently
        assert_eq!(ranked[0].project_id, "proj-001");
        assert_eq!(ranked[0].rank, 1);
        assert_eq!(ranked[1].project_id, "proj-002");
        assert_eq!(ranked[1].rank, 2);
    }

    #[tokio::test]
    async fn test_rank_projects_empty() {
        let ranker = DefaultProjectRanker::new();

        let result = ranker
            .rank_projects(vec![], RankingCriteria::ViolationCount)
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_get_project_violations() {
        let ranker = DefaultProjectRanker::new();

        let violations = vec![
            Violation {
                id: "v1".to_string(),
                standard_id: "std-001".to_string(),
                rule_id: "rule-001".to_string(),
                severity: Severity::High,
                location: CodeLocation {
                    file: "test.rs".to_string(),
                    line: None,
                    column: None,
                },
                message: "Test violation".to_string(),
                suggestion: Some("Fix this".to_string()),
            },
        ];

        let filters = ViolationFilters::default();

        let details = ranker
            .get_project_violations("proj-001", violations, filters)
            .await
            .expect("Should get violations");

        assert_eq!(details.len(), 1);
        assert_eq!(details[0].violation_id, "v1");
        assert_eq!(details[0].severity, Severity::High);
    }

    #[tokio::test]
    async fn test_get_project_violations_with_filters() {
        let ranker = DefaultProjectRanker::new();

        let violations = vec![
            Violation {
                id: "v1".to_string(),
                standard_id: "std-001".to_string(),
                rule_id: "rule-001".to_string(),
                severity: Severity::High,
                location: CodeLocation {
                    file: "test.rs".to_string(),
                    line: None,
                    column: None,
                },
                message: "Test violation".to_string(),
                suggestion: None,
            },
            Violation {
                id: "v2".to_string(),
                standard_id: "std-002".to_string(),
                rule_id: "rule-002".to_string(),
                severity: Severity::Low,
                location: CodeLocation {
                    file: "test.rs".to_string(),
                    line: None,
                    column: None,
                },
                message: "Test violation".to_string(),
                suggestion: None,
            },
        ];

        let filters = ViolationFilters {
            standards: Some(vec!["std-001".to_string()]),
            severities: None,
            violation_types: None,
        };

        let details = ranker
            .get_project_violations("proj-001", violations, filters)
            .await
            .expect("Should get violations");

        assert_eq!(details.len(), 1);
        assert_eq!(details[0].standard_id, "std-001");
    }

    #[tokio::test]
    async fn test_get_remediation_guidance() {
        let ranker = DefaultProjectRanker::new();

        let violation = Violation {
            id: "v1".to_string(),
            standard_id: "std-001".to_string(),
            rule_id: "naming-convention".to_string(),
            severity: Severity::High,
            location: CodeLocation {
                file: "test.rs".to_string(),
                line: None,
                column: None,
            },
            message: "Naming convention violation".to_string(),
            suggestion: Some("Use snake_case for variable names".to_string()),
        };

        let guidance = ranker
            .get_remediation_guidance(&violation)
            .await
            .expect("Should get guidance");

        assert!(!guidance.steps.is_empty());
        assert!(!guidance.estimated_effort.is_empty());
        assert!(!guidance.related_standards.is_empty());
    }

    #[test]
    fn test_violation_to_detail() {
        let violation = Violation {
            id: "v1".to_string(),
            standard_id: "std-001".to_string(),
            rule_id: "rule-001".to_string(),
            severity: Severity::High,
            location: CodeLocation {
                file: "test.rs".to_string(),
                line: Some(10),
                column: Some(5),
            },
            message: "Test violation".to_string(),
            suggestion: Some("Fix this".to_string()),
        };

        let detail = DefaultProjectRanker::violation_to_detail(&violation);

        assert_eq!(detail.violation_id, "v1");
        assert_eq!(detail.standard_id, "std-001");
        assert_eq!(detail.severity, Severity::High);
        assert_eq!(detail.remediation_status, RemediationStatusType::Pending);
    }

    #[test]
    fn test_apply_violation_filters_by_standard() {
        let violations = vec![
            Violation {
                id: "v1".to_string(),
                standard_id: "std-001".to_string(),
                rule_id: "rule-001".to_string(),
                severity: Severity::High,
                location: CodeLocation {
                    file: "test.rs".to_string(),
                    line: None,
                    column: None,
                },
                message: "Test".to_string(),
                suggestion: None,
            },
            Violation {
                id: "v2".to_string(),
                standard_id: "std-002".to_string(),
                rule_id: "rule-002".to_string(),
                severity: Severity::Low,
                location: CodeLocation {
                    file: "test.rs".to_string(),
                    line: None,
                    column: None,
                },
                message: "Test".to_string(),
                suggestion: None,
            },
        ];

        let filters = ViolationFilters {
            standards: Some(vec!["std-001".to_string()]),
            severities: None,
            violation_types: None,
        };

        let filtered = DefaultProjectRanker::apply_violation_filters(violations, &filters);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].standard_id, "std-001");
    }

    #[test]
    fn test_apply_violation_filters_by_severity() {
        let violations = vec![
            Violation {
                id: "v1".to_string(),
                standard_id: "std-001".to_string(),
                rule_id: "rule-001".to_string(),
                severity: Severity::Critical,
                location: CodeLocation {
                    file: "test.rs".to_string(),
                    line: None,
                    column: None,
                },
                message: "Test".to_string(),
                suggestion: None,
            },
            Violation {
                id: "v2".to_string(),
                standard_id: "std-001".to_string(),
                rule_id: "rule-002".to_string(),
                severity: Severity::Low,
                location: CodeLocation {
                    file: "test.rs".to_string(),
                    line: None,
                    column: None,
                },
                message: "Test".to_string(),
                suggestion: None,
            },
        ];

        let filters = ViolationFilters {
            standards: None,
            severities: Some(vec![Severity::Critical]),
            violation_types: None,
        };

        let filtered = DefaultProjectRanker::apply_violation_filters(violations, &filters);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].severity, Severity::Critical);
    }
}

