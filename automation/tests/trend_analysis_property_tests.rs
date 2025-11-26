//! Property-Based Tests for Trend Analysis Correctness Properties
//!
//! These tests verify that the trend analysis system maintains correctness properties
//! across diverse inputs and scenarios.
//!
//! **Feature: standards-compliance-reporting**

use chrono::{Duration, Utc};
use std::collections::HashMap;
use workspace_tools::governance::compliance_reporting::*;
use workspace_tools::governance::compliance_storage::*;
use workspace_tools::governance::trend_analyzer::*;

// ============================================================================
// Property 3: Historical Data Persistence
// **Feature: standards-compliance-reporting, Property 3: Historical Data Persistence**
// **Validates: Requirements F4-4-2.1**
// ============================================================================
//
// Property: *For any* compliance snapshot recorded, subsequent queries for that
// project's historical data SHALL return the snapshot with identical values.

#[tokio::test]
async fn property_historical_data_persistence_single_snapshot() {
    let storage = InMemoryComplianceStorage::new();
    let analyzer = DefaultTrendAnalyzer::new(Box::new(storage.clone()));

    let snapshot = ComplianceSnapshot {
        id: "snap-001".to_string(),
        timestamp: Utc::now(),
        project_id: "proj-001".to_string(),
        compliance_percentage: 85.5,
        violation_count: 7,
        violations_by_severity: HashMap::new(),
    };

    // Record the snapshot
    analyzer
        .record_snapshot(&snapshot)
        .await
        .expect("Should record snapshot");

    // Retrieve the snapshot
    let retrieved = analyzer
        .get_latest_snapshot("proj-001")
        .await
        .expect("Should retrieve snapshot")
        .expect("Snapshot should exist");

    // Property: Retrieved snapshot must have identical values
    assert_eq!(retrieved.id, snapshot.id, "Snapshot ID must match");
    assert_eq!(
        retrieved.project_id, snapshot.project_id,
        "Project ID must match"
    );
    assert_eq!(
        retrieved.compliance_percentage, snapshot.compliance_percentage,
        "Compliance percentage must match"
    );
    assert_eq!(
        retrieved.violation_count, snapshot.violation_count,
        "Violation count must match"
    );
}

#[tokio::test]
async fn property_historical_data_persistence_multiple_snapshots() {
    let storage = InMemoryComplianceStorage::new();
    let analyzer = DefaultTrendAnalyzer::new(Box::new(storage.clone()));

    let now = Utc::now();
    let snapshots = vec![
        ComplianceSnapshot {
            id: "snap-001".to_string(),
            timestamp: now - Duration::days(2),
            project_id: "proj-001".to_string(),
            compliance_percentage: 80.0,
            violation_count: 10,
            violations_by_severity: HashMap::new(),
        },
        ComplianceSnapshot {
            id: "snap-002".to_string(),
            timestamp: now - Duration::days(1),
            project_id: "proj-001".to_string(),
            compliance_percentage: 82.0,
            violation_count: 9,
            violations_by_severity: HashMap::new(),
        },
        ComplianceSnapshot {
            id: "snap-003".to_string(),
            timestamp: now,
            project_id: "proj-001".to_string(),
            compliance_percentage: 85.0,
            violation_count: 7,
            violations_by_severity: HashMap::new(),
        },
    ];

    // Record all snapshots
    for snapshot in &snapshots {
        analyzer
            .record_snapshot(snapshot)
            .await
            .expect("Should record snapshot");
    }

    // Retrieve all snapshots
    let retrieved = analyzer
        .get_project_snapshots("proj-001")
        .await
        .expect("Should retrieve snapshots");

    // Property: All snapshots must be retrieved
    assert_eq!(
        retrieved.len(),
        snapshots.len(),
        "All snapshots must be retrieved"
    );

    // Property: Retrieved snapshots must have identical values
    // Sort both lists by ID to ensure consistent ordering
    let mut original_sorted = snapshots.clone();
    let mut retrieved_sorted = retrieved.clone();
    original_sorted.sort_by(|a, b| a.id.cmp(&b.id));
    retrieved_sorted.sort_by(|a, b| a.id.cmp(&b.id));

    for (original, retrieved_snap) in original_sorted.iter().zip(retrieved_sorted.iter()) {
        assert_eq!(retrieved_snap.id, original.id, "Snapshot ID must match");
        assert_eq!(
            retrieved_snap.compliance_percentage, original.compliance_percentage,
            "Compliance percentage must match"
        );
        assert_eq!(
            retrieved_snap.violation_count, original.violation_count,
            "Violation count must match"
        );
    }
}

#[tokio::test]
async fn property_historical_data_persistence_across_projects() {
    let storage = InMemoryComplianceStorage::new();
    let analyzer = DefaultTrendAnalyzer::new(Box::new(storage.clone()));

    let now = Utc::now();
    let snapshots = vec![
        ComplianceSnapshot {
            id: "snap-001".to_string(),
            timestamp: now,
            project_id: "proj-001".to_string(),
            compliance_percentage: 80.0,
            violation_count: 10,
            violations_by_severity: HashMap::new(),
        },
        ComplianceSnapshot {
            id: "snap-002".to_string(),
            timestamp: now,
            project_id: "proj-002".to_string(),
            compliance_percentage: 90.0,
            violation_count: 5,
            violations_by_severity: HashMap::new(),
        },
    ];

    // Record snapshots for different projects
    for snapshot in &snapshots {
        analyzer
            .record_snapshot(snapshot)
            .await
            .expect("Should record snapshot");
    }

    // Retrieve snapshots for each project
    let proj1_snapshots = analyzer
        .get_project_snapshots("proj-001")
        .await
        .expect("Should retrieve proj-001 snapshots");

    let proj2_snapshots = analyzer
        .get_project_snapshots("proj-002")
        .await
        .expect("Should retrieve proj-002 snapshots");

    // Property: Each project must have its own snapshots
    assert_eq!(proj1_snapshots.len(), 1, "Project 1 must have 1 snapshot");
    assert_eq!(proj2_snapshots.len(), 1, "Project 2 must have 1 snapshot");

    // Property: Snapshots must be isolated by project
    assert_eq!(
        proj1_snapshots[0].project_id, "proj-001",
        "Project 1 snapshot must belong to project 1"
    );
    assert_eq!(
        proj2_snapshots[0].project_id, "proj-002",
        "Project 2 snapshot must belong to project 2"
    );

    // Property: Snapshots must have correct values
    assert_eq!(
        proj1_snapshots[0].compliance_percentage, 80.0,
        "Project 1 compliance must be 80%"
    );
    assert_eq!(
        proj2_snapshots[0].compliance_percentage, 90.0,
        "Project 2 compliance must be 90%"
    );
}

#[tokio::test]
async fn property_historical_data_persistence_timestamp_preservation() {
    let storage = InMemoryComplianceStorage::new();
    let analyzer = DefaultTrendAnalyzer::new(Box::new(storage.clone()));

    let now = Utc::now();
    let snapshot = ComplianceSnapshot {
        id: "snap-001".to_string(),
        timestamp: now,
        project_id: "proj-001".to_string(),
        compliance_percentage: 85.0,
        violation_count: 7,
        violations_by_severity: HashMap::new(),
    };

    // Record the snapshot
    analyzer
        .record_snapshot(&snapshot)
        .await
        .expect("Should record snapshot");

    // Retrieve the snapshot
    let retrieved = analyzer
        .get_latest_snapshot("proj-001")
        .await
        .expect("Should retrieve snapshot")
        .expect("Snapshot should exist");

    // Property: Timestamp must be preserved exactly
    assert_eq!(
        retrieved.timestamp, snapshot.timestamp,
        "Timestamp must be preserved exactly"
    );
}

#[tokio::test]
async fn property_historical_data_persistence_violation_severity_data() {
    let storage = InMemoryComplianceStorage::new();
    let analyzer = DefaultTrendAnalyzer::new(Box::new(storage.clone()));

    let mut violations_by_severity = HashMap::new();
    violations_by_severity.insert("Critical".to_string(), 2);
    violations_by_severity.insert("High".to_string(), 3);
    violations_by_severity.insert("Medium".to_string(), 2);

    let snapshot = ComplianceSnapshot {
        id: "snap-001".to_string(),
        timestamp: Utc::now(),
        project_id: "proj-001".to_string(),
        compliance_percentage: 85.0,
        violation_count: 7,
        violations_by_severity,
    };

    // Record the snapshot
    analyzer
        .record_snapshot(&snapshot)
        .await
        .expect("Should record snapshot");

    // Retrieve the snapshot
    let retrieved = analyzer
        .get_latest_snapshot("proj-001")
        .await
        .expect("Should retrieve snapshot")
        .expect("Snapshot should exist");

    // Property: Violation severity data must be preserved
    assert_eq!(
        retrieved.violations_by_severity.get("Critical"),
        Some(&2),
        "Critical violations must be preserved"
    );
    assert_eq!(
        retrieved.violations_by_severity.get("High"),
        Some(&3),
        "High violations must be preserved"
    );
    assert_eq!(
        retrieved.violations_by_severity.get("Medium"),
        Some(&2),
        "Medium violations must be preserved"
    );
}

#[tokio::test]
async fn property_historical_data_persistence_date_range_query() {
    let storage = InMemoryComplianceStorage::new();
    let analyzer = DefaultTrendAnalyzer::new(Box::new(storage.clone()));

    let now = Utc::now();
    let snapshots = vec![
        ComplianceSnapshot {
            id: "snap-001".to_string(),
            timestamp: now - Duration::days(5),
            project_id: "proj-001".to_string(),
            compliance_percentage: 75.0,
            violation_count: 15,
            violations_by_severity: HashMap::new(),
        },
        ComplianceSnapshot {
            id: "snap-002".to_string(),
            timestamp: now - Duration::days(3),
            project_id: "proj-001".to_string(),
            compliance_percentage: 80.0,
            violation_count: 10,
            violations_by_severity: HashMap::new(),
        },
        ComplianceSnapshot {
            id: "snap-003".to_string(),
            timestamp: now - Duration::days(1),
            project_id: "proj-001".to_string(),
            compliance_percentage: 85.0,
            violation_count: 7,
            violations_by_severity: HashMap::new(),
        },
    ];

    // Record all snapshots
    for snapshot in &snapshots {
        analyzer
            .record_snapshot(snapshot)
            .await
            .expect("Should record snapshot");
    }

    // Query within a specific date range
    let start = now - Duration::days(4);
    let end = now - Duration::days(2);

    let trends = analyzer
        .get_trends("proj-001", start, end, TimeGranularity::Daily)
        .await
        .expect("Should get trends");

    // Property: Only snapshots within the date range should be included
    assert!(
        !trends.data_points.is_empty(),
        "Should have data points in the range"
    );

    for data_point in &trends.data_points {
        assert!(
            data_point.timestamp >= start && data_point.timestamp <= end,
            "Data point must be within the specified range"
        );
    }
}

// ============================================================================
// Property 4: Trend Analysis Completeness
// **Feature: standards-compliance-reporting, Property 4: Trend Analysis Completeness**
// **Validates: Requirements F4-4-2.2**
// ============================================================================
//
// Property: *For any* time range and project, trend analysis SHALL include
// violation count changes, compliance percentage changes, and identification
// of new/resolved violations.

#[tokio::test]
async fn property_trend_analysis_completeness_includes_all_metrics() {
    let storage = InMemoryComplianceStorage::new();
    let analyzer = DefaultTrendAnalyzer::new(Box::new(storage.clone()));

    let now = Utc::now();
    let snapshots = vec![
        ComplianceSnapshot {
            id: "snap-001".to_string(),
            timestamp: now - Duration::days(7),
            project_id: "proj-001".to_string(),
            compliance_percentage: 70.0,
            violation_count: 15,
            violations_by_severity: HashMap::new(),
        },
        ComplianceSnapshot {
            id: "snap-002".to_string(),
            timestamp: now,
            project_id: "proj-001".to_string(),
            compliance_percentage: 85.0,
            violation_count: 7,
            violations_by_severity: HashMap::new(),
        },
    ];

    for snapshot in &snapshots {
        analyzer
            .record_snapshot(snapshot)
            .await
            .expect("Should record snapshot");
    }

    let trends = analyzer
        .get_trends(
            "proj-001",
            now - Duration::days(7),
            now,
            TimeGranularity::Daily,
        )
        .await
        .expect("Should get trends");

    // Property: Trends must include data points
    assert!(
        !trends.data_points.is_empty(),
        "Trends must include data points"
    );

    // Property: Trends must include violation count changes
    let has_violation_changes = trends
        .data_points
        .iter()
        .any(|dp| dp.new_violations > 0 || dp.resolved_violations > 0);
    assert!(
        has_violation_changes || trends.data_points.len() > 1,
        "Trends must track violation changes"
    );

    // Property: Trends must include compliance percentage changes
    let compliance_values: Vec<f32> = trends
        .data_points
        .iter()
        .map(|dp| dp.compliance_percentage)
        .collect();
    assert!(
        !compliance_values.is_empty(),
        "Trends must include compliance percentages"
    );

    // Property: Trends must include trend direction
    assert!(
        matches!(
            trends.trend_direction,
            TrendDirection::Improving | TrendDirection::Declining | TrendDirection::Stable
        ),
        "Trends must identify trend direction"
    );

    // Property: Trends must include improvement rate
    assert!(
        trends.improvement_rate.is_finite(),
        "Trends must include improvement rate"
    );
}

#[tokio::test]
async fn property_trend_analysis_completeness_identifies_new_violations() {
    let storage = InMemoryComplianceStorage::new();
    let analyzer = DefaultTrendAnalyzer::new(Box::new(storage.clone()));

    let now = Utc::now();
    let snapshots = vec![
        ComplianceSnapshot {
            id: "snap-001".to_string(),
            timestamp: now - Duration::days(1),
            project_id: "proj-001".to_string(),
            compliance_percentage: 80.0,
            violation_count: 5,
            violations_by_severity: HashMap::new(),
        },
        ComplianceSnapshot {
            id: "snap-002".to_string(),
            timestamp: now,
            project_id: "proj-001".to_string(),
            compliance_percentage: 75.0,
            violation_count: 8,
            violations_by_severity: HashMap::new(),
        },
    ];

    for snapshot in &snapshots {
        analyzer
            .record_snapshot(snapshot)
            .await
            .expect("Should record snapshot");
    }

    let trends = analyzer
        .get_trends(
            "proj-001",
            now - Duration::days(1),
            now,
            TimeGranularity::Daily,
        )
        .await
        .expect("Should get trends");

    // Property: Trends must identify new violations
    let has_new_violations = trends.data_points.iter().any(|dp| dp.new_violations > 0);
    assert!(
        has_new_violations,
        "Trends must identify new violations when violation count increases"
    );
}

#[tokio::test]
async fn property_trend_analysis_completeness_identifies_resolved_violations() {
    let storage = InMemoryComplianceStorage::new();
    let analyzer = DefaultTrendAnalyzer::new(Box::new(storage.clone()));

    let now = Utc::now();
    let snapshots = vec![
        ComplianceSnapshot {
            id: "snap-001".to_string(),
            timestamp: now - Duration::days(1),
            project_id: "proj-001".to_string(),
            compliance_percentage: 70.0,
            violation_count: 10,
            violations_by_severity: HashMap::new(),
        },
        ComplianceSnapshot {
            id: "snap-002".to_string(),
            timestamp: now,
            project_id: "proj-001".to_string(),
            compliance_percentage: 85.0,
            violation_count: 5,
            violations_by_severity: HashMap::new(),
        },
    ];

    for snapshot in &snapshots {
        analyzer
            .record_snapshot(snapshot)
            .await
            .expect("Should record snapshot");
    }

    let trends = analyzer
        .get_trends(
            "proj-001",
            now - Duration::days(1),
            now,
            TimeGranularity::Daily,
        )
        .await
        .expect("Should get trends");

    // Property: Trends must identify resolved violations
    let has_resolved_violations = trends
        .data_points
        .iter()
        .any(|dp| dp.resolved_violations > 0);
    assert!(
        has_resolved_violations,
        "Trends must identify resolved violations when violation count decreases"
    );
}

// ============================================================================
// Property 5: Time Range Filtering
// **Feature: standards-compliance-reporting, Property 5: Time Range Filtering**
// **Validates: Requirements F4-4-2.3**
// ============================================================================
//
// Property: *For any* compliance trend query with a specified time granularity
// (daily, weekly, monthly, custom), the returned data points SHALL fall within
// the requested range and respect the granularity.

#[tokio::test]
async fn property_time_range_filtering_respects_date_boundaries() {
    let storage = InMemoryComplianceStorage::new();
    let analyzer = DefaultTrendAnalyzer::new(Box::new(storage.clone()));

    let now = Utc::now();
    let snapshots = vec![
        ComplianceSnapshot {
            id: "snap-001".to_string(),
            timestamp: now - Duration::days(10),
            project_id: "proj-001".to_string(),
            compliance_percentage: 70.0,
            violation_count: 10,
            violations_by_severity: HashMap::new(),
        },
        ComplianceSnapshot {
            id: "snap-002".to_string(),
            timestamp: now - Duration::days(5),
            project_id: "proj-001".to_string(),
            compliance_percentage: 75.0,
            violation_count: 8,
            violations_by_severity: HashMap::new(),
        },
        ComplianceSnapshot {
            id: "snap-003".to_string(),
            timestamp: now,
            project_id: "proj-001".to_string(),
            compliance_percentage: 85.0,
            violation_count: 5,
            violations_by_severity: HashMap::new(),
        },
    ];

    for snapshot in &snapshots {
        analyzer
            .record_snapshot(snapshot)
            .await
            .expect("Should record snapshot");
    }

    let start = now - Duration::days(7);
    let end = now - Duration::days(2);

    let trends = analyzer
        .get_trends("proj-001", start, end, TimeGranularity::Daily)
        .await
        .expect("Should get trends");

    // Property: All data points must be within the specified range
    for data_point in &trends.data_points {
        assert!(
            data_point.timestamp >= start && data_point.timestamp <= end,
            "Data point timestamp must be within the specified range"
        );
    }
}

#[tokio::test]
async fn property_time_range_filtering_daily_granularity() {
    let storage = InMemoryComplianceStorage::new();
    let analyzer = DefaultTrendAnalyzer::new(Box::new(storage.clone()));

    let now = Utc::now();
    let snapshots = vec![
        ComplianceSnapshot {
            id: "snap-001".to_string(),
            timestamp: now - Duration::days(2),
            project_id: "proj-001".to_string(),
            compliance_percentage: 70.0,
            violation_count: 10,
            violations_by_severity: HashMap::new(),
        },
        ComplianceSnapshot {
            id: "snap-002".to_string(),
            timestamp: now - Duration::days(1),
            project_id: "proj-001".to_string(),
            compliance_percentage: 75.0,
            violation_count: 8,
            violations_by_severity: HashMap::new(),
        },
        ComplianceSnapshot {
            id: "snap-003".to_string(),
            timestamp: now,
            project_id: "proj-001".to_string(),
            compliance_percentage: 85.0,
            violation_count: 5,
            violations_by_severity: HashMap::new(),
        },
    ];

    for snapshot in &snapshots {
        analyzer
            .record_snapshot(snapshot)
            .await
            .expect("Should record snapshot");
    }

    let start = now - Duration::days(2);
    let end = now;

    let trends = analyzer
        .get_trends("proj-001", start, end, TimeGranularity::Daily)
        .await
        .expect("Should get trends");

    // Property: Daily granularity should produce one data point per day
    assert!(
        trends.data_points.len() <= 3,
        "Daily granularity should aggregate to at most 3 data points"
    );

    // Property: Time granularity must be set correctly
    assert_eq!(
        trends.time_granularity,
        TimeGranularity::Daily,
        "Time granularity must be Daily"
    );
}

#[tokio::test]
async fn property_time_range_filtering_weekly_granularity() {
    let storage = InMemoryComplianceStorage::new();
    let analyzer = DefaultTrendAnalyzer::new(Box::new(storage.clone()));

    let now = Utc::now();
    let snapshots = vec![
        ComplianceSnapshot {
            id: "snap-001".to_string(),
            timestamp: now - Duration::days(14),
            project_id: "proj-001".to_string(),
            compliance_percentage: 70.0,
            violation_count: 10,
            violations_by_severity: HashMap::new(),
        },
        ComplianceSnapshot {
            id: "snap-002".to_string(),
            timestamp: now - Duration::days(7),
            project_id: "proj-001".to_string(),
            compliance_percentage: 75.0,
            violation_count: 8,
            violations_by_severity: HashMap::new(),
        },
        ComplianceSnapshot {
            id: "snap-003".to_string(),
            timestamp: now,
            project_id: "proj-001".to_string(),
            compliance_percentage: 85.0,
            violation_count: 5,
            violations_by_severity: HashMap::new(),
        },
    ];

    for snapshot in &snapshots {
        analyzer
            .record_snapshot(snapshot)
            .await
            .expect("Should record snapshot");
    }

    let start = now - Duration::days(14);
    let end = now;

    let trends = analyzer
        .get_trends("proj-001", start, end, TimeGranularity::Weekly)
        .await
        .expect("Should get trends");

    // Property: Weekly granularity should aggregate data
    assert!(
        trends.data_points.len() <= 3,
        "Weekly granularity should aggregate to at most 3 data points"
    );

    // Property: Time granularity must be set correctly
    assert_eq!(
        trends.time_granularity,
        TimeGranularity::Weekly,
        "Time granularity must be Weekly"
    );
}

// ============================================================================
// Property 6: Trend Direction Identification
// **Feature: standards-compliance-reporting, Property 6: Trend Direction Identification**
// **Validates: Requirements F4-4-2.4**
// ============================================================================
//
// Property: *For any* project with compliance data over time, the system SHALL
// correctly identify whether the project's compliance is improving, declining,
// or stable based on the trend direction.

#[tokio::test]
async fn property_trend_direction_identification_improving() {
    let storage = InMemoryComplianceStorage::new();
    let analyzer = DefaultTrendAnalyzer::new(Box::new(storage.clone()));

    let now = Utc::now();
    let snapshots = vec![
        ComplianceSnapshot {
            id: "snap-001".to_string(),
            timestamp: now - Duration::days(7),
            project_id: "proj-001".to_string(),
            compliance_percentage: 60.0,
            violation_count: 20,
            violations_by_severity: HashMap::new(),
        },
        ComplianceSnapshot {
            id: "snap-002".to_string(),
            timestamp: now - Duration::days(3),
            project_id: "proj-001".to_string(),
            compliance_percentage: 75.0,
            violation_count: 10,
            violations_by_severity: HashMap::new(),
        },
        ComplianceSnapshot {
            id: "snap-003".to_string(),
            timestamp: now,
            project_id: "proj-001".to_string(),
            compliance_percentage: 90.0,
            violation_count: 5,
            violations_by_severity: HashMap::new(),
        },
    ];

    for snapshot in &snapshots {
        analyzer
            .record_snapshot(snapshot)
            .await
            .expect("Should record snapshot");
    }

    let trends = analyzer
        .get_trends(
            "proj-001",
            now - Duration::days(7),
            now,
            TimeGranularity::Daily,
        )
        .await
        .expect("Should get trends");

    // Property: Improving compliance must be identified as Improving
    assert_eq!(
        trends.trend_direction,
        TrendDirection::Improving,
        "Increasing compliance must be identified as Improving"
    );

    // Property: Improvement rate must be positive
    assert!(
        trends.improvement_rate > 0.0,
        "Improvement rate must be positive for improving trends"
    );
}

#[tokio::test]
async fn property_trend_direction_identification_declining() {
    let storage = InMemoryComplianceStorage::new();
    let analyzer = DefaultTrendAnalyzer::new(Box::new(storage.clone()));

    let now = Utc::now();
    let snapshots = vec![
        ComplianceSnapshot {
            id: "snap-001".to_string(),
            timestamp: now - Duration::days(7),
            project_id: "proj-001".to_string(),
            compliance_percentage: 90.0,
            violation_count: 5,
            violations_by_severity: HashMap::new(),
        },
        ComplianceSnapshot {
            id: "snap-002".to_string(),
            timestamp: now - Duration::days(3),
            project_id: "proj-001".to_string(),
            compliance_percentage: 75.0,
            violation_count: 10,
            violations_by_severity: HashMap::new(),
        },
        ComplianceSnapshot {
            id: "snap-003".to_string(),
            timestamp: now,
            project_id: "proj-001".to_string(),
            compliance_percentage: 60.0,
            violation_count: 20,
            violations_by_severity: HashMap::new(),
        },
    ];

    for snapshot in &snapshots {
        analyzer
            .record_snapshot(snapshot)
            .await
            .expect("Should record snapshot");
    }

    let trends = analyzer
        .get_trends(
            "proj-001",
            now - Duration::days(7),
            now,
            TimeGranularity::Daily,
        )
        .await
        .expect("Should get trends");

    // Property: Declining compliance must be identified as Declining
    assert_eq!(
        trends.trend_direction,
        TrendDirection::Declining,
        "Decreasing compliance must be identified as Declining"
    );

    // Property: Improvement rate must be negative
    assert!(
        trends.improvement_rate < 0.0,
        "Improvement rate must be negative for declining trends"
    );
}

#[tokio::test]
async fn property_trend_direction_identification_stable() {
    let storage = InMemoryComplianceStorage::new();
    let analyzer = DefaultTrendAnalyzer::new(Box::new(storage.clone()));

    let now = Utc::now();
    let snapshots = vec![
        ComplianceSnapshot {
            id: "snap-001".to_string(),
            timestamp: now - Duration::days(7),
            project_id: "proj-001".to_string(),
            compliance_percentage: 80.0,
            violation_count: 10,
            violations_by_severity: HashMap::new(),
        },
        ComplianceSnapshot {
            id: "snap-002".to_string(),
            timestamp: now - Duration::days(3),
            project_id: "proj-001".to_string(),
            compliance_percentage: 80.5,
            violation_count: 10,
            violations_by_severity: HashMap::new(),
        },
        ComplianceSnapshot {
            id: "snap-003".to_string(),
            timestamp: now,
            project_id: "proj-001".to_string(),
            compliance_percentage: 80.0,
            violation_count: 10,
            violations_by_severity: HashMap::new(),
        },
    ];

    for snapshot in &snapshots {
        analyzer
            .record_snapshot(snapshot)
            .await
            .expect("Should record snapshot");
    }

    let trends = analyzer
        .get_trends(
            "proj-001",
            now - Duration::days(7),
            now,
            TimeGranularity::Daily,
        )
        .await
        .expect("Should get trends");

    // Property: Stable compliance must be identified as Stable
    assert_eq!(
        trends.trend_direction,
        TrendDirection::Stable,
        "Stable compliance must be identified as Stable"
    );
}
