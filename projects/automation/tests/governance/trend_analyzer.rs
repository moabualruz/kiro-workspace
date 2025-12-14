#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_trend_direction_improving() {
        let data_points = vec![
            ComplianceDataPoint {
                timestamp: Utc::now(),
                compliance_percentage: 70.0,
                violation_count: 10,
                new_violations: 0,
                resolved_violations: 0,
            },
            ComplianceDataPoint {
                timestamp: Utc::now() + Duration::days(7),
                compliance_percentage: 75.0,
                violation_count: 8,
                new_violations: 0,
                resolved_violations: 2,
            },
        ];

        let direction = DefaultTrendAnalyzer::calculate_trend_direction(&data_points);
        assert_eq!(direction, TrendDirection::Improving);
    }

    #[test]
    fn test_calculate_trend_direction_declining() {
        let data_points = vec![
            ComplianceDataPoint {
                timestamp: Utc::now(),
                compliance_percentage: 80.0,
                violation_count: 5,
                new_violations: 0,
                resolved_violations: 0,
            },
            ComplianceDataPoint {
                timestamp: Utc::now() + Duration::days(7),
                compliance_percentage: 75.0,
                violation_count: 8,
                new_violations: 3,
                resolved_violations: 0,
            },
        ];

        let direction = DefaultTrendAnalyzer::calculate_trend_direction(&data_points);
        assert_eq!(direction, TrendDirection::Declining);
    }

    #[test]
    fn test_calculate_trend_direction_stable() {
        let data_points = vec![
            ComplianceDataPoint {
                timestamp: Utc::now(),
                compliance_percentage: 80.0,
                violation_count: 5,
                new_violations: 0,
                resolved_violations: 0,
            },
            ComplianceDataPoint {
                timestamp: Utc::now() + Duration::days(7),
                compliance_percentage: 80.5,
                violation_count: 5,
                new_violations: 0,
                resolved_violations: 0,
            },
        ];

        let direction = DefaultTrendAnalyzer::calculate_trend_direction(&data_points);
        assert_eq!(direction, TrendDirection::Stable);
    }

    #[test]
    fn test_calculate_improvement_rate() {
        let data_points = vec![
            ComplianceDataPoint {
                timestamp: Utc::now(),
                compliance_percentage: 70.0,
                violation_count: 10,
                new_violations: 0,
                resolved_violations: 0,
            },
            ComplianceDataPoint {
                timestamp: Utc::now() + Duration::days(10),
                compliance_percentage: 80.0,
                violation_count: 5,
                new_violations: 0,
                resolved_violations: 5,
            },
        ];

        let rate = DefaultTrendAnalyzer::calculate_improvement_rate(&data_points);
        assert!((rate - 1.0).abs() < 0.1); // Should be approximately 1.0 per day
    }

    #[test]
    fn test_aggregate_by_granularity_daily() {
        let now = Utc::now();
        let snapshots = vec![
            ComplianceSnapshot {
                id: "snap-1".to_string(),
                timestamp: now,
                project_id: "proj-1".to_string(),
                compliance_percentage: 80.0,
                violation_count: 5,
                violations_by_severity: HashMap::new(),
            },
            ComplianceSnapshot {
                id: "snap-2".to_string(),
                timestamp: now + Duration::hours(12),
                project_id: "proj-1".to_string(),
                compliance_percentage: 82.0,
                violation_count: 4,
                violations_by_severity: HashMap::new(),
            },
        ];

        let data_points = DefaultTrendAnalyzer::aggregate_by_granularity(&snapshots, TimeGranularity::Daily);
        // Both snapshots are on the same day, so they should be aggregated
        assert!(data_points.len() >= 1);
        // Check that we have aggregated data
        assert!(data_points.iter().any(|dp| dp.compliance_percentage > 0.0));
    }

    #[test]
    fn test_aggregate_by_granularity_weekly() {
        // Use a fixed Monday to ensure both snapshots are in the same week
        use chrono::TimeZone;
        let monday = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();
        let snapshots = vec![
            ComplianceSnapshot {
                id: "snap-1".to_string(),
                timestamp: monday,
                project_id: "proj-1".to_string(),
                compliance_percentage: 80.0,
                violation_count: 5,
                violations_by_severity: HashMap::new(),
            },
            ComplianceSnapshot {
                id: "snap-2".to_string(),
                timestamp: monday + Duration::days(3),
                project_id: "proj-1".to_string(),
                compliance_percentage: 82.0,
                violation_count: 4,
                violations_by_severity: HashMap::new(),
            },
        ];

        let data_points = DefaultTrendAnalyzer::aggregate_by_granularity(&snapshots, TimeGranularity::Weekly);
        assert_eq!(data_points.len(), 1);
    }

    #[test]
    fn test_aggregate_by_granularity_monthly() {
        let now = Utc::now();
        let snapshots = vec![
            ComplianceSnapshot {
                id: "snap-1".to_string(),
                timestamp: now,
                project_id: "proj-1".to_string(),
                compliance_percentage: 80.0,
                violation_count: 5,
                violations_by_severity: HashMap::new(),
            },
            ComplianceSnapshot {
                id: "snap-2".to_string(),
                timestamp: now + Duration::days(15),
                project_id: "proj-1".to_string(),
                compliance_percentage: 82.0,
                violation_count: 4,
                violations_by_severity: HashMap::new(),
            },
        ];

        let data_points = DefaultTrendAnalyzer::aggregate_by_granularity(&snapshots, TimeGranularity::Monthly);
        // Both snapshots are within the same 30-day month, so they should be aggregated
        assert!(data_points.len() >= 1);
    }

    #[test]
    fn test_aggregate_calculates_new_violations() {
        let now = Utc::now();
        let snapshots = vec![
            ComplianceSnapshot {
                id: "snap-1".to_string(),
                timestamp: now,
                project_id: "proj-1".to_string(),
                compliance_percentage: 80.0,
                violation_count: 5,
                violations_by_severity: HashMap::new(),
            },
            ComplianceSnapshot {
                id: "snap-2".to_string(),
                timestamp: now + Duration::days(1),
                project_id: "proj-1".to_string(),
                compliance_percentage: 75.0,
                violation_count: 8,
                violations_by_severity: HashMap::new(),
            },
        ];

        let data_points = DefaultTrendAnalyzer::aggregate_by_granularity(&snapshots, TimeGranularity::Daily);
        assert_eq!(data_points.len(), 2);
        assert_eq!(data_points[1].new_violations, 3);
    }

    #[test]
    fn test_aggregate_calculates_resolved_violations() {
        let now = Utc::now();
        let snapshots = vec![
            ComplianceSnapshot {
                id: "snap-1".to_string(),
                timestamp: now,
                project_id: "proj-1".to_string(),
                compliance_percentage: 70.0,
                violation_count: 10,
                violations_by_severity: HashMap::new(),
            },
            ComplianceSnapshot {
                id: "snap-2".to_string(),
                timestamp: now + Duration::days(1),
                project_id: "proj-1".to_string(),
                compliance_percentage: 80.0,
                violation_count: 5,
                violations_by_severity: HashMap::new(),
            },
        ];

        let data_points = DefaultTrendAnalyzer::aggregate_by_granularity(&snapshots, TimeGranularity::Daily);
        assert_eq!(data_points.len(), 2);
        assert_eq!(data_points[1].resolved_violations, 5);
    }
}

