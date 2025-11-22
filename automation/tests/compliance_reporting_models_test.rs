//! Unit tests for compliance reporting data models
//!
//! Tests model creation, validation, serialization/deserialization, and data integrity.

use chrono::{Duration, Utc};
use std::collections::HashMap;
use workspace_tools::governance::compliance_reporting::*;

#[test]
fn test_severity_creation() {
    assert_eq!(Severity::Critical.level(), 5);
    assert_eq!(Severity::High.level(), 4);
    assert_eq!(Severity::Medium.level(), 3);
    assert_eq!(Severity::Low.level(), 2);
    assert_eq!(Severity::Info.level(), 1);
}

#[test]
fn test_severity_ordering() {
    assert!(Severity::Critical > Severity::High);
    assert!(Severity::High > Severity::Medium);
    assert!(Severity::Medium > Severity::Low);
    assert!(Severity::Low > Severity::Info);
    assert!(Severity::Critical >= Severity::Critical);
}

#[test]
fn test_remediation_status_type_creation() {
    let resolved = RemediationStatusType::Resolved;
    let pending = RemediationStatusType::Pending;
    let blocked = RemediationStatusType::Blocked;

    assert_eq!(resolved, RemediationStatusType::Resolved);
    assert_eq!(pending, RemediationStatusType::Pending);
    assert_eq!(blocked, RemediationStatusType::Blocked);
}

#[test]
fn test_code_location_creation() {
    let location = CodeLocation {
        file: "src/main.rs".to_string(),
        line: Some(42),
        column: Some(10),
    };

    assert_eq!(location.file, "src/main.rs");
    assert_eq!(location.line, Some(42));
    assert_eq!(location.column, Some(10));
}

#[test]
fn test_violation_creation() {
    let violation = Violation {
        id: "viol-001".to_string(),
        standard_id: "std-001".to_string(),
        rule_id: "rule-001".to_string(),
        severity: Severity::High,
        location: CodeLocation {
            file: "src/api.rs".to_string(),
            line: Some(100),
            column: None,
        },
        message: "Missing authentication".to_string(),
        suggestion: Some("Add @Auth decorator".to_string()),
    };

    assert_eq!(violation.id, "viol-001");
    assert_eq!(violation.severity, Severity::High);
    assert_eq!(violation.message, "Missing authentication");
    assert!(violation.suggestion.is_some());
}

#[test]
fn test_remediation_status_creation() {
    let status = RemediationStatus::new();
    assert_eq!(status.resolved, 0);
    assert_eq!(status.pending, 0);
    assert_eq!(status.blocked, 0);
    assert_eq!(status.total(), 0);
}

#[test]
fn test_remediation_status_total() {
    let status = RemediationStatus {
        resolved: 5,
        pending: 3,
        blocked: 2,
    };
    assert_eq!(status.total(), 10);
}

#[test]
fn test_remediation_status_default() {
    let status = RemediationStatus::default();
    assert_eq!(status.total(), 0);
}

#[test]
fn test_project_compliance_creation() {
    let compliance = ProjectCompliance {
        project_id: "proj-001".to_string(),
        project_name: "My Project".to_string(),
        compliance_percentage: 85.5,
        violation_count: 15,
        violations_by_severity: HashMap::new(),
        violations_by_standard: HashMap::new(),
        remediation_status: RemediationStatus::new(),
        last_updated: Utc::now(),
    };

    assert_eq!(compliance.project_id, "proj-001");
    assert_eq!(compliance.project_name, "My Project");
    assert_eq!(compliance.compliance_percentage, 85.5);
    assert_eq!(compliance.violation_count, 15);
}

#[test]
fn test_remediation_summary_creation() {
    let summary = RemediationSummary::new();
    assert_eq!(summary.total_resolved, 0);
    assert_eq!(summary.total_pending, 0);
    assert_eq!(summary.total_blocked, 0);
    assert_eq!(summary.total(), 0);
}

#[test]
fn test_remediation_summary_total() {
    let summary = RemediationSummary {
        total_resolved: 10,
        total_pending: 5,
        total_blocked: 2,
    };
    assert_eq!(summary.total(), 17);
}

#[test]
fn test_remediation_summary_default() {
    let summary = RemediationSummary::default();
    assert_eq!(summary.total(), 0);
}

#[test]
fn test_compliance_report_creation() {
    let report = ComplianceReport::new("report-001".to_string(), "admin".to_string());

    assert_eq!(report.id, "report-001");
    assert_eq!(report.generated_by, "admin");
    assert_eq!(report.projects.len(), 0);
    assert_eq!(report.total_violations(), 0);
    assert_eq!(report.overall_compliance, 100.0);
}

#[test]
fn test_compliance_report_total_violations() {
    let mut report = ComplianceReport::new("report-001".to_string(), "admin".to_string());

    let proj1 = ProjectCompliance {
        project_id: "proj-001".to_string(),
        project_name: "Project 1".to_string(),
        compliance_percentage: 90.0,
        violation_count: 5,
        violations_by_severity: HashMap::new(),
        violations_by_standard: HashMap::new(),
        remediation_status: RemediationStatus::new(),
        last_updated: Utc::now(),
    };

    let proj2 = ProjectCompliance {
        project_id: "proj-002".to_string(),
        project_name: "Project 2".to_string(),
        compliance_percentage: 80.0,
        violation_count: 10,
        violations_by_severity: HashMap::new(),
        violations_by_standard: HashMap::new(),
        remediation_status: RemediationStatus::new(),
        last_updated: Utc::now(),
    };

    report.projects.push(proj1);
    report.projects.push(proj2);

    assert_eq!(report.total_violations(), 15);
}

#[test]
fn test_report_filters_creation() {
    let filters = ReportFilters {
        projects: Some(vec!["proj-001".to_string()]),
        standards: Some(vec!["std-001".to_string()]),
        date_range: None,
    };

    assert!(filters.projects.is_some());
    assert!(filters.standards.is_some());
    assert!(filters.date_range.is_none());
}

#[test]
fn test_report_filters_default() {
    let filters = ReportFilters::default();
    assert!(filters.projects.is_none());
    assert!(filters.standards.is_none());
    assert!(filters.date_range.is_none());
}

#[test]
fn test_date_range_creation() {
    let now = Utc::now();
    let start = now - Duration::days(7);
    let end = now;

    let range = DateRange::new(start, end);
    assert_eq!(range.start, start);
    assert_eq!(range.end, end);
}

#[test]
fn test_date_range_contains() {
    let now = Utc::now();
    let start = now - Duration::days(1);
    let end = now + Duration::days(1);
    let range = DateRange::new(start, end);

    assert!(range.contains(now));
    assert!(range.contains(start));
    assert!(range.contains(end));
    assert!(!range.contains(start - Duration::days(1)));
    assert!(!range.contains(end + Duration::days(1)));
}

#[test]
fn test_compliance_snapshot_creation() {
    let snapshot = ComplianceSnapshot::new("proj-001".to_string());

    assert_eq!(snapshot.project_id, "proj-001");
    assert_eq!(snapshot.compliance_percentage, 100.0);
    assert_eq!(snapshot.violation_count, 0);
    assert!(!snapshot.id.is_empty());
}

#[test]
fn test_trend_direction_creation() {
    let improving = TrendDirection::Improving;
    let declining = TrendDirection::Declining;
    let stable = TrendDirection::Stable;

    assert_eq!(improving, TrendDirection::Improving);
    assert_eq!(declining, TrendDirection::Declining);
    assert_eq!(stable, TrendDirection::Stable);
}

#[test]
fn test_time_granularity_duration() {
    assert_eq!(TimeGranularity::Daily.duration(), Duration::days(1));
    assert_eq!(TimeGranularity::Weekly.duration(), Duration::weeks(1));
    assert_eq!(TimeGranularity::Monthly.duration(), Duration::days(30));
}

#[test]
fn test_compliance_data_point_creation() {
    let point = ComplianceDataPoint {
        timestamp: Utc::now(),
        compliance_percentage: 85.0,
        violation_count: 10,
        new_violations: 2,
        resolved_violations: 1,
    };

    assert_eq!(point.compliance_percentage, 85.0);
    assert_eq!(point.violation_count, 10);
    assert_eq!(point.new_violations, 2);
    assert_eq!(point.resolved_violations, 1);
}

#[test]
fn test_compliance_trends_creation() {
    let trends = ComplianceTrends {
        project_id: "proj-001".to_string(),
        data_points: vec![],
        trend_direction: TrendDirection::Improving,
        improvement_rate: 2.5,
        time_granularity: TimeGranularity::Daily,
    };

    assert_eq!(trends.project_id, "proj-001");
    assert_eq!(trends.trend_direction, TrendDirection::Improving);
    assert_eq!(trends.improvement_rate, 2.5);
}

#[test]
fn test_project_trend_creation() {
    let trend = ProjectTrend {
        project_id: "proj-001".to_string(),
        direction: TrendDirection::Improving,
        improvement_rate: 1.5,
        recent_change: 5.0,
    };

    assert_eq!(trend.project_id, "proj-001");
    assert_eq!(trend.direction, TrendDirection::Improving);
    assert_eq!(trend.improvement_rate, 1.5);
    assert_eq!(trend.recent_change, 5.0);
}

#[test]
fn test_ranked_project_creation() {
    let ranked = RankedProject {
        project_id: "proj-001".to_string(),
        project_name: "My Project".to_string(),
        compliance_percentage: 90.0,
        violation_count: 5,
        violations_by_severity: HashMap::new(),
        last_updated: Utc::now(),
        rank: 1,
    };

    assert_eq!(ranked.project_id, "proj-001");
    assert_eq!(ranked.rank, 1);
    assert_eq!(ranked.compliance_percentage, 90.0);
}

#[test]
fn test_ranking_criteria_creation() {
    let criteria = vec![
        RankingCriteria::ViolationCount,
        RankingCriteria::Severity,
        RankingCriteria::CompliancePercentage,
        RankingCriteria::LastUpdated,
    ];

    assert_eq!(criteria.len(), 4);
}

#[test]
fn test_violation_filters_creation() {
    let filters = ViolationFilters {
        standards: Some(vec!["std-001".to_string()]),
        severities: Some(vec![Severity::High, Severity::Critical]),
        violation_types: Some(vec!["missing_auth".to_string()]),
    };

    assert!(filters.standards.is_some());
    assert!(filters.severities.is_some());
    assert!(filters.violation_types.is_some());
}

#[test]
fn test_violation_filters_default() {
    let filters = ViolationFilters::default();
    assert!(filters.standards.is_none());
    assert!(filters.severities.is_none());
    assert!(filters.violation_types.is_none());
}

#[test]
fn test_violation_detail_creation() {
    let detail = ViolationDetail {
        violation_id: "viol-001".to_string(),
        standard_id: "std-001".to_string(),
        rule_id: "rule-001".to_string(),
        severity: Severity::High,
        location: CodeLocation {
            file: "src/api.rs".to_string(),
            line: Some(42),
            column: None,
        },
        message: "Missing authentication".to_string(),
        suggestion: Some("Add @Auth".to_string()),
        remediation_status: RemediationStatusType::Pending,
    };

    assert_eq!(detail.violation_id, "viol-001");
    assert_eq!(detail.severity, Severity::High);
    assert_eq!(detail.remediation_status, RemediationStatusType::Pending);
}

#[test]
fn test_remediation_guidance_creation() {
    let guidance = RemediationGuidance {
        steps: vec!["Step 1".to_string(), "Step 2".to_string()],
        estimated_effort: "30 minutes".to_string(),
        related_standards: vec!["std-001".to_string()],
        examples: vec!["Example 1".to_string()],
    };

    assert_eq!(guidance.steps.len(), 2);
    assert_eq!(guidance.estimated_effort, "30 minutes");
}

#[test]
fn test_export_filters_creation() {
    let filters = ExportFilters {
        date_range: None,
        projects: Some(vec!["proj-001".to_string()]),
        standards: Some(vec!["std-001".to_string()]),
    };

    assert!(filters.projects.is_some());
    assert!(filters.standards.is_some());
}

#[test]
fn test_export_filters_default() {
    let filters = ExportFilters::default();
    assert!(filters.date_range.is_none());
    assert!(filters.projects.is_none());
    assert!(filters.standards.is_none());
}

#[test]
fn test_export_format_creation() {
    let formats = vec![ExportFormat::CSV, ExportFormat::JSON, ExportFormat::PDF];
    assert_eq!(formats.len(), 3);
}

#[test]
fn test_export_metadata_creation() {
    let metadata = ExportMetadata {
        timestamp: Utc::now(),
        generated_by: "admin".to_string(),
        standards_version: "1.0.0".to_string(),
        format: "JSON".to_string(),
        filters_applied: "{}".to_string(),
    };

    assert_eq!(metadata.generated_by, "admin");
    assert_eq!(metadata.standards_version, "1.0.0");
}

#[test]
fn test_enforcement_action_creation() {
    let actions = vec![
        EnforcementAction::Blocked,
        EnforcementAction::Allowed,
        EnforcementAction::AllowedWithWarning,
    ];
    assert_eq!(actions.len(), 3);
}

#[test]
fn test_enforcement_result_creation() {
    let success = EnforcementResult::Success;
    let failed = EnforcementResult::Failed;

    assert_eq!(success, EnforcementResult::Success);
    assert_eq!(failed, EnforcementResult::Failed);
}

#[test]
fn test_enforcement_audit_event_creation() {
    let event = EnforcementAuditEvent {
        timestamp: Utc::now(),
        user: "admin".to_string(),
        project: "proj-001".to_string(),
        standard_id: "std-001".to_string(),
        violations: vec![],
        action_taken: EnforcementAction::Blocked,
        result: EnforcementResult::Success,
    };

    assert_eq!(event.user, "admin");
    assert_eq!(event.project, "proj-001");
    assert_eq!(event.action_taken, EnforcementAction::Blocked);
}

#[test]
fn test_report_generation_event_creation() {
    let event = ReportGenerationEvent {
        timestamp: Utc::now(),
        user: "admin".to_string(),
        report_id: "report-001".to_string(),
        filters: "{}".to_string(),
        projects_included: 5,
        violations_found: 15,
    };

    assert_eq!(event.user, "admin");
    assert_eq!(event.projects_included, 5);
    assert_eq!(event.violations_found, 15);
}

#[test]
fn test_audit_filters_creation() {
    let filters = AuditFilters {
        date_range: None,
        users: Some(vec!["admin".to_string()]),
        projects: Some(vec!["proj-001".to_string()]),
        standards: Some(vec!["std-001".to_string()]),
        action_types: Some(vec!["enforcement".to_string()]),
    };

    assert!(filters.users.is_some());
    assert!(filters.projects.is_some());
}

#[test]
fn test_audit_filters_default() {
    let filters = AuditFilters::default();
    assert!(filters.date_range.is_none());
    assert!(filters.users.is_none());
}

#[test]
fn test_audit_event_creation() {
    let details = serde_json::json!({
        "project": "test-project",
        "violations": 5
    });

    let event = AuditEvent::new("user1".to_string(), "enforcement".to_string(), details);

    assert_eq!(event.user, "user1");
    assert_eq!(event.action, "enforcement");
    assert!(event.hash.is_empty()); // Not calculated yet
    assert_eq!(event.previous_hash, None);
}

#[test]
fn test_audit_event_hash_calculation() {
    let details = serde_json::json!({
        "project": "test-project"
    });

    let mut event = AuditEvent::new("user1".to_string(), "enforcement".to_string(), details);
    event.calculate_hash();

    assert!(!event.hash.is_empty());
    assert_eq!(event.hash.len(), 64); // SHA256 hex is 64 characters
}

#[test]
fn test_audit_event_hash_chain() {
    let details1 = serde_json::json!({ "project": "test1" });
    let mut event1 = AuditEvent::new("user1".to_string(), "enforcement".to_string(), details1);
    event1.calculate_hash();

    let details2 = serde_json::json!({ "project": "test2" });
    let mut event2 = AuditEvent::new("user1".to_string(), "enforcement".to_string(), details2);
    event2.previous_hash = Some(event1.hash.clone());
    event2.calculate_hash();

    assert_ne!(event1.hash, event2.hash);
    assert_eq!(event2.previous_hash, Some(event1.hash));
}

#[test]
fn test_retention_policy_creation() {
    let policy = RetentionPolicy::new(90);
    assert_eq!(policy.retention_days, 90);
    assert!(!policy.archive_enabled);
}

#[test]
fn test_retention_policy_should_delete() {
    let policy = RetentionPolicy::new(30);
    let old_timestamp = Utc::now() - Duration::days(60);
    let recent_timestamp = Utc::now() - Duration::days(10);

    assert!(policy.should_delete(old_timestamp));
    assert!(!policy.should_delete(recent_timestamp));
}

#[test]
fn test_retention_policy_should_archive() {
    let mut policy = RetentionPolicy::new(30);
    policy.archive_enabled = true;

    let old_timestamp = Utc::now() - Duration::days(60);
    let recent_timestamp = Utc::now() - Duration::days(10);

    assert!(policy.should_archive(old_timestamp));
    assert!(!policy.should_archive(recent_timestamp));
}

#[test]
fn test_retention_policy_archive_disabled() {
    let policy = RetentionPolicy::new(30);
    let old_timestamp = Utc::now() - Duration::days(60);

    assert!(!policy.should_archive(old_timestamp)); // Archive disabled
    assert!(policy.should_delete(old_timestamp)); // But delete still works
}

#[test]
fn test_serialization_compliance_report() {
    let report = ComplianceReport::new("report-001".to_string(), "admin".to_string());
    let json = serde_json::to_string(&report).unwrap();
    let deserialized: ComplianceReport = serde_json::from_str(&json).unwrap();

    assert_eq!(deserialized.id, report.id);
    assert_eq!(deserialized.generated_by, report.generated_by);
}

#[test]
fn test_serialization_compliance_snapshot() {
    let snapshot = ComplianceSnapshot::new("proj-001".to_string());
    let json = serde_json::to_string(&snapshot).unwrap();
    let deserialized: ComplianceSnapshot = serde_json::from_str(&json).unwrap();

    assert_eq!(deserialized.project_id, snapshot.project_id);
    assert_eq!(
        deserialized.compliance_percentage,
        snapshot.compliance_percentage
    );
}

#[test]
fn test_serialization_audit_event() {
    let details = serde_json::json!({ "test": "data" });
    let event = AuditEvent::new("user1".to_string(), "action".to_string(), details);
    let json = serde_json::to_string(&event).unwrap();
    let deserialized: AuditEvent = serde_json::from_str(&json).unwrap();

    assert_eq!(deserialized.user, event.user);
    assert_eq!(deserialized.action, event.action);
}

#[test]
fn test_data_integrity_violation_with_location() {
    let violation = Violation {
        id: "viol-001".to_string(),
        standard_id: "std-001".to_string(),
        rule_id: "rule-001".to_string(),
        severity: Severity::Critical,
        location: CodeLocation {
            file: "src/main.rs".to_string(),
            line: Some(42),
            column: Some(10),
        },
        message: "Critical issue".to_string(),
        suggestion: None,
    };

    assert_eq!(violation.severity, Severity::Critical);
    assert_eq!(violation.location.line, Some(42));
    assert_eq!(violation.location.column, Some(10));
}

#[test]
fn test_data_integrity_project_compliance_metrics() {
    let mut violations_by_severity = HashMap::new();
    violations_by_severity.insert("Critical".to_string(), 2);
    violations_by_severity.insert("High".to_string(), 3);

    let compliance = ProjectCompliance {
        project_id: "proj-001".to_string(),
        project_name: "Test Project".to_string(),
        compliance_percentage: 75.0,
        violation_count: 5,
        violations_by_severity,
        violations_by_standard: HashMap::new(),
        remediation_status: RemediationStatus {
            resolved: 2,
            pending: 2,
            blocked: 1,
        },
        last_updated: Utc::now(),
    };

    assert_eq!(compliance.violation_count, 5);
    assert_eq!(compliance.remediation_status.total(), 5);
}
