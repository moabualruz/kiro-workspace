//! Unit Tests for Project Ranking
//!
//! These tests verify the correctness of the project ranking algorithm,
//! drill-down functionality, and filtering logic.

use std::collections::HashMap;
use workspace_tools::governance::compliance_reporting::*;
use workspace_tools::governance::project_ranker::*;

// ============================================================================
// Unit Tests for Project Ranking Algorithm
// ============================================================================

#[tokio::test]
async fn test_rank_projects_by_violation_count_ascending() {
    let ranker = DefaultProjectRanker::new();

    let projects = vec![
        ProjectCompliance {
            project_id: "proj-a".to_string(),
            project_name: "Project A".to_string(),
            compliance_percentage: 80.0,
            violation_count: 10,
            violations_by_severity: HashMap::new(),
            violations_by_standard: HashMap::new(),
            remediation_status: RemediationStatus::new(),
            last_updated: chrono::Utc::now(),
        },
        ProjectCompliance {
            project_id: "proj-b".to_string(),
            project_name: "Project B".to_string(),
            compliance_percentage: 90.0,
            violation_count: 5,
            violations_by_severity: HashMap::new(),
            violations_by_standard: HashMap::new(),
            remediation_status: RemediationStatus::new(),
            last_updated: chrono::Utc::now(),
        },
        ProjectCompliance {
            project_id: "proj-c".to_string(),
            project_name: "Project C".to_string(),
            compliance_percentage: 70.0,
            violation_count: 15,
            violations_by_severity: HashMap::new(),
            violations_by_standard: HashMap::new(),
            remediation_status: RemediationStatus::new(),
            last_updated: chrono::Utc::now(),
        },
    ];

    let ranked = ranker
        .rank_projects(projects, RankingCriteria::ViolationCount)
        .await
        .expect("Should rank projects");

    assert_eq!(ranked[0].project_id, "proj-b");
    assert_eq!(ranked[0].rank, 1);
    assert_eq!(ranked[1].project_id, "proj-a");
    assert_eq!(ranked[1].rank, 2);
    assert_eq!(ranked[2].project_id, "proj-c");
    assert_eq!(ranked[2].rank, 3);
}

#[tokio::test]
async fn test_rank_projects_by_compliance_percentage_descending() {
    let ranker = DefaultProjectRanker::new();

    let projects = vec![
        ProjectCompliance {
            project_id: "proj-a".to_string(),
            project_name: "Project A".to_string(),
            compliance_percentage: 60.0,
            violation_count: 10,
            violations_by_severity: HashMap::new(),
            violations_by_standard: HashMap::new(),
            remediation_status: RemediationStatus::new(),
            last_updated: chrono::Utc::now(),
        },
        ProjectCompliance {
            project_id: "proj-b".to_string(),
            project_name: "Project B".to_string(),
            compliance_percentage: 95.0,
            violation_count: 2,
            violations_by_severity: HashMap::new(),
            violations_by_standard: HashMap::new(),
            remediation_status: RemediationStatus::new(),
            last_updated: chrono::Utc::now(),
        },
        ProjectCompliance {
            project_id: "proj-c".to_string(),
            project_name: "Project C".to_string(),
            compliance_percentage: 80.0,
            violation_count: 5,
            violations_by_severity: HashMap::new(),
            violations_by_standard: HashMap::new(),
            remediation_status: RemediationStatus::new(),
            last_updated: chrono::Utc::now(),
        },
    ];

    let ranked = ranker
        .rank_projects(projects, RankingCriteria::CompliancePercentage)
        .await
        .expect("Should rank projects");

    assert_eq!(ranked[0].project_id, "proj-b");
    assert_eq!(ranked[0].compliance_percentage, 95.0);
    assert_eq!(ranked[1].project_id, "proj-c");
    assert_eq!(ranked[1].compliance_percentage, 80.0);
    assert_eq!(ranked[2].project_id, "proj-a");
    assert_eq!(ranked[2].compliance_percentage, 60.0);
}

#[tokio::test]
async fn test_rank_projects_by_severity() {
    let ranker = DefaultProjectRanker::new();

    let mut violations_by_severity_1 = HashMap::new();
    violations_by_severity_1.insert("Critical".to_string(), 3);
    violations_by_severity_1.insert("High".to_string(), 2);

    let mut violations_by_severity_2 = HashMap::new();
    violations_by_severity_2.insert("High".to_string(), 5);

    let projects = vec![
        ProjectCompliance {
            project_id: "proj-a".to_string(),
            project_name: "Project A".to_string(),
            compliance_percentage: 80.0,
            violation_count: 5,
            violations_by_severity: violations_by_severity_1,
            violations_by_standard: HashMap::new(),
            remediation_status: RemediationStatus::new(),
            last_updated: chrono::Utc::now(),
        },
        ProjectCompliance {
            project_id: "proj-b".to_string(),
            project_name: "Project B".to_string(),
            compliance_percentage: 90.0,
            violation_count: 5,
            violations_by_severity: violations_by_severity_2,
            violations_by_standard: HashMap::new(),
            remediation_status: RemediationStatus::new(),
            last_updated: chrono::Utc::now(),
        },
    ];

    let ranked = ranker
        .rank_projects(projects, RankingCriteria::Severity)
        .await
        .expect("Should rank projects");

    // Project with critical violations should rank first
    assert_eq!(ranked[0].project_id, "proj-a");
    assert_eq!(ranked[0].rank, 1);
    assert_eq!(ranked[1].project_id, "proj-b");
    assert_eq!(ranked[1].rank, 2);
}

#[tokio::test]
async fn test_rank_projects_by_last_updated() {
    let ranker = DefaultProjectRanker::new();

    let now = chrono::Utc::now();

    let projects = vec![
        ProjectCompliance {
            project_id: "proj-a".to_string(),
            project_name: "Project A".to_string(),
            compliance_percentage: 80.0,
            violation_count: 5,
            violations_by_severity: HashMap::new(),
            violations_by_standard: HashMap::new(),
            remediation_status: RemediationStatus::new(),
            last_updated: now - chrono::Duration::days(2),
        },
        ProjectCompliance {
            project_id: "proj-b".to_string(),
            project_name: "Project B".to_string(),
            compliance_percentage: 90.0,
            violation_count: 3,
            violations_by_severity: HashMap::new(),
            violations_by_standard: HashMap::new(),
            remediation_status: RemediationStatus::new(),
            last_updated: now,
        },
    ];

    let ranked = ranker
        .rank_projects(projects, RankingCriteria::LastUpdated)
        .await
        .expect("Should rank projects");

    // Most recently updated should rank first
    assert_eq!(ranked[0].project_id, "proj-b");
    assert_eq!(ranked[0].rank, 1);
    assert_eq!(ranked[1].project_id, "proj-a");
    assert_eq!(ranked[1].rank, 2);
}

#[tokio::test]
async fn test_rank_projects_empty_list() {
    let ranker = DefaultProjectRanker::new();

    let result = ranker
        .rank_projects(vec![], RankingCriteria::ViolationCount)
        .await;

    assert!(result.is_err());
}

// ============================================================================
// Unit Tests for Violation Drill-Down
// ============================================================================

#[tokio::test]
async fn test_get_project_violations_returns_all() {
    let ranker = DefaultProjectRanker::new();

    let violations = vec![
        Violation {
            id: "v1".to_string(),
            standard_id: "std-001".to_string(),
            rule_id: "rule-001".to_string(),
            severity: Severity::High,
            location: CodeLocation {
                file: "file1.rs".to_string(),
                line: Some(10),
                column: Some(5),
            },
            message: "Violation 1".to_string(),
            suggestion: Some("Fix 1".to_string()),
        },
        Violation {
            id: "v2".to_string(),
            standard_id: "std-002".to_string(),
            rule_id: "rule-002".to_string(),
            severity: Severity::Medium,
            location: CodeLocation {
                file: "file2.rs".to_string(),
                line: Some(20),
                column: Some(15),
            },
            message: "Violation 2".to_string(),
            suggestion: None,
        },
    ];

    let filters = ViolationFilters::default();

    let details = ranker
        .get_project_violations("proj-001", violations, filters)
        .await
        .expect("Should get violations");

    assert_eq!(details.len(), 2);
    assert_eq!(details[0].violation_id, "v1");
    assert_eq!(details[1].violation_id, "v2");
}

#[tokio::test]
async fn test_get_project_violations_includes_details() {
    let ranker = DefaultProjectRanker::new();

    let violations = vec![Violation {
        id: "v1".to_string(),
        standard_id: "std-001".to_string(),
        rule_id: "rule-001".to_string(),
        severity: Severity::Critical,
        location: CodeLocation {
            file: "test.rs".to_string(),
            line: Some(42),
            column: Some(10),
        },
        message: "Critical issue".to_string(),
        suggestion: Some("Fix immediately".to_string()),
    }];

    let filters = ViolationFilters::default();

    let details = ranker
        .get_project_violations("proj-001", violations, filters)
        .await
        .expect("Should get violations");

    assert_eq!(details.len(), 1);
    let detail = &details[0];
    assert_eq!(detail.violation_id, "v1");
    assert_eq!(detail.standard_id, "std-001");
    assert_eq!(detail.rule_id, "rule-001");
    assert_eq!(detail.severity, Severity::Critical);
    assert_eq!(detail.location.file, "test.rs");
    assert_eq!(detail.location.line, Some(42));
    assert_eq!(detail.location.column, Some(10));
    assert_eq!(detail.message, "Critical issue");
    assert_eq!(detail.suggestion, Some("Fix immediately".to_string()));
}

#[tokio::test]
async fn test_get_project_violations_empty() {
    let ranker = DefaultProjectRanker::new();

    let violations = vec![];
    let filters = ViolationFilters::default();

    let result = ranker
        .get_project_violations("proj-001", violations, filters)
        .await;

    assert!(result.is_err());
}

// ============================================================================
// Unit Tests for Violation Filtering
// ============================================================================

#[tokio::test]
async fn test_filter_violations_by_standard() {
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
            message: "Test".to_string(),
            suggestion: None,
        },
        Violation {
            id: "v2".to_string(),
            standard_id: "std-002".to_string(),
            rule_id: "rule-002".to_string(),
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
            id: "v3".to_string(),
            standard_id: "std-001".to_string(),
            rule_id: "rule-003".to_string(),
            severity: Severity::Medium,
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

    let details = ranker
        .get_project_violations("proj-001", violations, filters)
        .await
        .expect("Should get violations");

    assert_eq!(details.len(), 2);
    assert!(details.iter().all(|d| d.standard_id == "std-001"));
}

#[tokio::test]
async fn test_filter_violations_by_severity() {
    let ranker = DefaultProjectRanker::new();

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
            id: "v3".to_string(),
            standard_id: "std-001".to_string(),
            rule_id: "rule-003".to_string(),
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
        severities: Some(vec![Severity::Critical, Severity::High]),
        violation_types: None,
    };

    let details = ranker
        .get_project_violations("proj-001", violations, filters)
        .await
        .expect("Should get violations");

    assert_eq!(details.len(), 2);
    assert!(details
        .iter()
        .all(|d| d.severity == Severity::Critical || d.severity == Severity::High));
}

#[tokio::test]
async fn test_filter_violations_by_type() {
    let ranker = DefaultProjectRanker::new();

    let violations = vec![
        Violation {
            id: "v1".to_string(),
            standard_id: "std-001".to_string(),
            rule_id: "naming-convention".to_string(),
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
            standard_id: "std-001".to_string(),
            rule_id: "unused-variable".to_string(),
            severity: Severity::High,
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
        severities: None,
        violation_types: Some(vec!["naming-convention".to_string()]),
    };

    let details = ranker
        .get_project_violations("proj-001", violations, filters)
        .await
        .expect("Should get violations");

    assert_eq!(details.len(), 1);
    assert_eq!(details[0].rule_id, "naming-convention");
}

#[tokio::test]
async fn test_filter_violations_multiple_criteria() {
    let ranker = DefaultProjectRanker::new();

    let violations = vec![
        Violation {
            id: "v1".to_string(),
            standard_id: "std-001".to_string(),
            rule_id: "naming-convention".to_string(),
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
            rule_id: "naming-convention".to_string(),
            severity: Severity::Low,
            location: CodeLocation {
                file: "test.rs".to_string(),
                line: None,
                column: None,
            },
            message: "Test".to_string(),
            suggestion: None,
        },
        Violation {
            id: "v3".to_string(),
            standard_id: "std-002".to_string(),
            rule_id: "naming-convention".to_string(),
            severity: Severity::Critical,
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
        severities: Some(vec![Severity::Critical]),
        violation_types: Some(vec!["naming-convention".to_string()]),
    };

    let details = ranker
        .get_project_violations("proj-001", violations, filters)
        .await
        .expect("Should get violations");

    assert_eq!(details.len(), 1);
    assert_eq!(details[0].violation_id, "v1");
}

// ============================================================================
// Unit Tests for Remediation Guidance
// ============================================================================

#[tokio::test]
async fn test_get_remediation_guidance_naming_convention() {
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
        suggestion: Some("Use snake_case".to_string()),
    };

    let guidance = ranker
        .get_remediation_guidance(&violation)
        .await
        .expect("Should get guidance");

    assert!(!guidance.steps.is_empty());
    assert_eq!(guidance.steps.len(), 3);
    assert_eq!(guidance.estimated_effort, "20 minutes");
    assert_eq!(guidance.related_standards.len(), 1);
}

#[tokio::test]
async fn test_get_remediation_guidance_unused_variable() {
    let ranker = DefaultProjectRanker::new();

    let violation = Violation {
        id: "v1".to_string(),
        standard_id: "std-001".to_string(),
        rule_id: "unused-variable".to_string(),
        severity: Severity::Low,
        location: CodeLocation {
            file: "test.rs".to_string(),
            line: None,
            column: None,
        },
        message: "Unused variable".to_string(),
        suggestion: None,
    };

    let guidance = ranker
        .get_remediation_guidance(&violation)
        .await
        .expect("Should get guidance");

    assert!(!guidance.steps.is_empty());
    assert_eq!(guidance.estimated_effort, "5 minutes");
}

#[tokio::test]
async fn test_get_remediation_guidance_critical_severity() {
    let ranker = DefaultProjectRanker::new();

    let violation = Violation {
        id: "v1".to_string(),
        standard_id: "std-001".to_string(),
        rule_id: "unknown-rule".to_string(),
        severity: Severity::Critical,
        location: CodeLocation {
            file: "test.rs".to_string(),
            line: None,
            column: None,
        },
        message: "Critical issue".to_string(),
        suggestion: None,
    };

    let guidance = ranker
        .get_remediation_guidance(&violation)
        .await
        .expect("Should get guidance");

    assert_eq!(guidance.estimated_effort, "30 minutes");
}
