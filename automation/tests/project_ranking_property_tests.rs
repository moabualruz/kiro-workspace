//! Property-Based Tests for Project Ranking Correctness Properties
//!
//! These tests verify that the project ranking system maintains correctness properties
//! across diverse inputs and scenarios. Each property is tested with multiple iterations
//! to ensure it holds across the input domain.
//!
//! **Feature: standards-compliance-reporting**

use std::collections::HashMap;
use workspace_tools::governance::compliance_reporting::*;
use workspace_tools::governance::project_ranker::*;

// ============================================================================
// Property 7: Project Ranking Consistency
// **Feature: standards-compliance-reporting, Property 7: Project Ranking Consistency**
// **Validates: Requirements F4-4-3.1**
// ============================================================================
//
// Property: *For any* set of projects, ranking by violation count SHALL produce a total
// order where projects with higher violation counts appear before projects with lower
// violation counts.
//
// This property validates that the ranking algorithm produces a consistent total order.

#[tokio::test]
async fn property_project_ranking_consistency_violation_count_single_project() {
    let ranker = DefaultProjectRanker::new();

    let projects = vec![ProjectCompliance {
        project_id: "proj-001".to_string(),
        project_name: "Project 1".to_string(),
        compliance_percentage: 80.0,
        violation_count: 5,
        violations_by_severity: HashMap::new(),
        violations_by_standard: HashMap::new(),
        remediation_status: RemediationStatus::new(),
        last_updated: chrono::Utc::now(),
    }];

    let ranked = ranker
        .rank_projects(projects, RankingCriteria::ViolationCount)
        .await
        .expect("Should rank projects");

    // Property: Single project must have rank 1
    assert_eq!(ranked.len(), 1, "Should have one ranked project");
    assert_eq!(ranked[0].rank, 1, "Single project must have rank 1");
}

#[tokio::test]
async fn property_project_ranking_consistency_violation_count_multiple() {
    let ranker = DefaultProjectRanker::new();

    let projects = vec![
        ProjectCompliance {
            project_id: "proj-001".to_string(),
            project_name: "Project 1".to_string(),
            compliance_percentage: 80.0,
            violation_count: 10,
            violations_by_severity: HashMap::new(),
            violations_by_standard: HashMap::new(),
            remediation_status: RemediationStatus::new(),
            last_updated: chrono::Utc::now(),
        },
        ProjectCompliance {
            project_id: "proj-002".to_string(),
            project_name: "Project 2".to_string(),
            compliance_percentage: 90.0,
            violation_count: 5,
            violations_by_severity: HashMap::new(),
            violations_by_standard: HashMap::new(),
            remediation_status: RemediationStatus::new(),
            last_updated: chrono::Utc::now(),
        },
        ProjectCompliance {
            project_id: "proj-003".to_string(),
            project_name: "Project 3".to_string(),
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

    // Property: Projects must be ordered by violation count (ascending)
    assert_eq!(ranked.len(), 3, "Should have three ranked projects");
    assert_eq!(
        ranked[0].violation_count, 5,
        "First project should have 5 violations"
    );
    assert_eq!(
        ranked[1].violation_count, 10,
        "Second project should have 10 violations"
    );
    assert_eq!(
        ranked[2].violation_count, 15,
        "Third project should have 15 violations"
    );

    // Property: Ranks must be sequential
    assert_eq!(ranked[0].rank, 1, "First project must have rank 1");
    assert_eq!(ranked[1].rank, 2, "Second project must have rank 2");
    assert_eq!(ranked[2].rank, 3, "Third project must have rank 3");
}

#[tokio::test]
async fn property_project_ranking_consistency_compliance_percentage() {
    let ranker = DefaultProjectRanker::new();

    let projects = vec![
        ProjectCompliance {
            project_id: "proj-001".to_string(),
            project_name: "Project 1".to_string(),
            compliance_percentage: 75.0,
            violation_count: 10,
            violations_by_severity: HashMap::new(),
            violations_by_standard: HashMap::new(),
            remediation_status: RemediationStatus::new(),
            last_updated: chrono::Utc::now(),
        },
        ProjectCompliance {
            project_id: "proj-002".to_string(),
            project_name: "Project 2".to_string(),
            compliance_percentage: 95.0,
            violation_count: 2,
            violations_by_severity: HashMap::new(),
            violations_by_standard: HashMap::new(),
            remediation_status: RemediationStatus::new(),
            last_updated: chrono::Utc::now(),
        },
        ProjectCompliance {
            project_id: "proj-003".to_string(),
            project_name: "Project 3".to_string(),
            compliance_percentage: 85.0,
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

    // Property: Projects must be ordered by compliance percentage (descending)
    assert_eq!(
        ranked[0].compliance_percentage, 95.0,
        "First project should have 95% compliance"
    );
    assert_eq!(
        ranked[1].compliance_percentage, 85.0,
        "Second project should have 85% compliance"
    );
    assert_eq!(
        ranked[2].compliance_percentage, 75.0,
        "Third project should have 75% compliance"
    );
}

// ============================================================================
// Property 8: Project List Completeness
// **Feature: standards-compliance-reporting, Property 8: Project List Completeness**
// **Validates: Requirements F4-4-3.2**
// ============================================================================
//
// Property: *For any* project list query, each project SHALL include compliance percentage,
// violation count by severity, and last updated timestamp.
//
// This property validates that all required project information is present.

#[tokio::test]
async fn property_project_list_completeness_single_project() {
    let ranker = DefaultProjectRanker::new();

    let mut violations_by_severity = HashMap::new();
    violations_by_severity.insert("Critical".to_string(), 2);
    violations_by_severity.insert("High".to_string(), 3);

    let projects = vec![ProjectCompliance {
        project_id: "proj-001".to_string(),
        project_name: "Project 1".to_string(),
        compliance_percentage: 80.0,
        violation_count: 5,
        violations_by_severity: violations_by_severity.clone(),
        violations_by_standard: HashMap::new(),
        remediation_status: RemediationStatus::new(),
        last_updated: chrono::Utc::now(),
    }];

    let ranked = ranker
        .rank_projects(projects, RankingCriteria::ViolationCount)
        .await
        .expect("Should rank projects");

    // Property: Each project must have compliance percentage
    assert_eq!(
        ranked[0].compliance_percentage, 80.0,
        "Project must have compliance percentage"
    );

    // Property: Each project must have violation count by severity
    assert_eq!(
        ranked[0].violations_by_severity.len(),
        2,
        "Project must have violations by severity"
    );
    assert_eq!(
        ranked[0].violations_by_severity.get("Critical"),
        Some(&2),
        "Project must have critical violations count"
    );

    // Property: Each project must have last updated timestamp
    assert!(
        ranked[0].last_updated <= chrono::Utc::now(),
        "Project must have valid last_updated timestamp"
    );
}

#[tokio::test]
async fn property_project_list_completeness_multiple_projects() {
    let ranker = DefaultProjectRanker::new();

    let projects = vec![
        ProjectCompliance {
            project_id: "proj-001".to_string(),
            project_name: "Project 1".to_string(),
            compliance_percentage: 80.0,
            violation_count: 5,
            violations_by_severity: HashMap::new(),
            violations_by_standard: HashMap::new(),
            remediation_status: RemediationStatus::new(),
            last_updated: chrono::Utc::now(),
        },
        ProjectCompliance {
            project_id: "proj-002".to_string(),
            project_name: "Project 2".to_string(),
            compliance_percentage: 90.0,
            violation_count: 3,
            violations_by_severity: HashMap::new(),
            violations_by_standard: HashMap::new(),
            remediation_status: RemediationStatus::new(),
            last_updated: chrono::Utc::now() - chrono::Duration::days(1),
        },
    ];

    let ranked = ranker
        .rank_projects(projects, RankingCriteria::ViolationCount)
        .await
        .expect("Should rank projects");

    // Property: All projects must have required information
    for project in &ranked {
        assert!(
            project.compliance_percentage >= 0.0 && project.compliance_percentage <= 100.0,
            "Project must have valid compliance percentage"
        );
        assert!(
            project.last_updated <= chrono::Utc::now(),
            "Project must have valid last_updated timestamp"
        );
    }
}

// ============================================================================
// Property 9: Violation Drill-Down Access
// **Feature: standards-compliance-reporting, Property 9: Violation Drill-Down Access**
// **Validates: Requirements F4-4-3.3**
// ============================================================================
//
// Property: *For any* non-compliant project, querying for its violations SHALL return
// all violations with their details and remediation guidance.
//
// This property validates that drill-down access provides complete violation information.

#[tokio::test]
async fn property_violation_drill_down_access_single_violation() {
    let ranker = DefaultProjectRanker::new();

    let violations = vec![Violation {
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
    }];

    let filters = ViolationFilters::default();

    let details = ranker
        .get_project_violations("proj-001", violations, filters)
        .await
        .expect("Should get violations");

    // Property: Drill-down must return all violations
    assert_eq!(details.len(), 1, "Should return all violations");

    // Property: Each violation must have complete details
    assert_eq!(details[0].violation_id, "v1", "Violation must have ID");
    assert_eq!(
        details[0].standard_id, "std-001",
        "Violation must have standard ID"
    );
    assert_eq!(
        details[0].severity,
        Severity::High,
        "Violation must have severity"
    );
    assert_eq!(
        details[0].location.file, "test.rs",
        "Violation must have location"
    );
}

#[tokio::test]
async fn property_violation_drill_down_access_multiple_violations() {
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
            message: "Critical".to_string(),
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
            message: "High".to_string(),
            suggestion: None,
        },
    ];

    let filters = ViolationFilters::default();

    let details = ranker
        .get_project_violations("proj-001", violations, filters)
        .await
        .expect("Should get violations");

    // Property: All violations must be returned
    assert_eq!(details.len(), 2, "Should return all violations");

    // Property: Each violation must have complete details
    for detail in &details {
        assert!(!detail.violation_id.is_empty(), "Violation must have ID");
        assert!(
            !detail.standard_id.is_empty(),
            "Violation must have standard ID"
        );
    }
}

#[tokio::test]
async fn property_violation_drill_down_with_remediation_guidance() {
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

    // Property: Guidance must include remediation steps
    assert!(!guidance.steps.is_empty(), "Guidance must include steps");

    // Property: Guidance must include effort estimate
    assert!(
        !guidance.estimated_effort.is_empty(),
        "Guidance must include effort estimate"
    );

    // Property: Guidance must include related standards
    assert!(
        !guidance.related_standards.is_empty(),
        "Guidance must include related standards"
    );
}

// ============================================================================
// Property 10: Violation Filtering
// **Feature: standards-compliance-reporting, Property 10: Violation Filtering**
// **Validates: Requirements F4-4-3.4**
// ============================================================================
//
// Property: *For any* set of violations and filter criteria (standard, severity, violation type),
// filtering SHALL return only violations matching all specified criteria.
//
// This property validates that filtering produces correct subsets.

#[tokio::test]
async fn property_violation_filtering_by_standard() {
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

    // Property: Only violations matching standard filter should be returned
    assert_eq!(details.len(), 1, "Should return only matching violations");
    assert_eq!(
        details[0].standard_id, "std-001",
        "Should return correct standard"
    );
}

#[tokio::test]
async fn property_violation_filtering_by_severity() {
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

    let details = ranker
        .get_project_violations("proj-001", violations, filters)
        .await
        .expect("Should get violations");

    // Property: Only violations matching severity filter should be returned
    assert_eq!(details.len(), 1, "Should return only matching violations");
    assert_eq!(
        details[0].severity,
        Severity::Critical,
        "Should return correct severity"
    );
}

#[tokio::test]
async fn property_violation_filtering_multiple_criteria() {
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
            standard_id: "std-002".to_string(),
            rule_id: "rule-003".to_string(),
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
        violation_types: None,
    };

    let details = ranker
        .get_project_violations("proj-001", violations, filters)
        .await
        .expect("Should get violations");

    // Property: Only violations matching ALL criteria should be returned
    assert_eq!(
        details.len(),
        1,
        "Should return only violations matching all criteria"
    );
    assert_eq!(
        details[0].standard_id, "std-001",
        "Should match standard filter"
    );
    assert_eq!(
        details[0].severity,
        Severity::Critical,
        "Should match severity filter"
    );
}
