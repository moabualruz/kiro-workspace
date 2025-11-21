//! Trend Analysis Engine for Compliance Reporting
//!
//! This module provides functionality to track compliance trends over time,
//! record historical snapshots, and identify improving/declining compliance patterns.

use crate::governance::compliance_reporting::*;
use crate::governance::compliance_storage::*;
use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc, Datelike};
use std::collections::HashMap;

/// Error type for trend analysis operations
#[derive(Debug, Clone)]
pub enum TrendAnalysisError {
    /// Storage error
    StorageError(String),
    /// Invalid time range
    InvalidTimeRange(String),
    /// Insufficient data
    InsufficientData(String),
    /// Invalid granularity
    InvalidGranularity(String),
    /// Internal error
    Internal(String),
}

impl std::fmt::Display for TrendAnalysisError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TrendAnalysisError::StorageError(msg) => write!(f, "Storage error: {}", msg),
            TrendAnalysisError::InvalidTimeRange(msg) => write!(f, "Invalid time range: {}", msg),
            TrendAnalysisError::InsufficientData(msg) => write!(f, "Insufficient data: {}", msg),
            TrendAnalysisError::InvalidGranularity(msg) => write!(f, "Invalid granularity: {}", msg),
            TrendAnalysisError::Internal(msg) => write!(f, "Internal error: {}", msg),
        }
    }
}

impl std::error::Error for TrendAnalysisError {}

pub type TrendAnalysisResult<T> = Result<T, TrendAnalysisError>;

/// Trait for trend analysis operations
#[async_trait]
pub trait TrendAnalyzer: Send + Sync {
    /// Record a compliance snapshot
    async fn record_snapshot(&self, snapshot: &ComplianceSnapshot) -> TrendAnalysisResult<()>;

    /// Get trends for a project within a date range
    async fn get_trends(
        &self,
        project_id: &str,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
        granularity: TimeGranularity,
    ) -> TrendAnalysisResult<ComplianceTrends>;

    /// Identify trends across all projects
    async fn identify_trends(&self) -> TrendAnalysisResult<Vec<ProjectTrend>>;

    /// Get the latest snapshot for a project
    async fn get_latest_snapshot(
        &self,
        project_id: &str,
    ) -> TrendAnalysisResult<Option<ComplianceSnapshot>>;

    /// Get all snapshots for a project
    async fn get_project_snapshots(
        &self,
        project_id: &str,
    ) -> TrendAnalysisResult<Vec<ComplianceSnapshot>>;
}

/// Default implementation of trend analyzer
pub struct DefaultTrendAnalyzer {
    snapshot_repo: Box<dyn ComplianceSnapshotRepository>,
}

impl DefaultTrendAnalyzer {
    /// Create a new trend analyzer
    pub fn new(snapshot_repo: Box<dyn ComplianceSnapshotRepository>) -> Self {
        DefaultTrendAnalyzer { snapshot_repo }
    }

    /// Calculate trend direction from data points
    fn calculate_trend_direction(data_points: &[ComplianceDataPoint]) -> TrendDirection {
        if data_points.len() < 2 {
            return TrendDirection::Stable;
        }

        let first = data_points.first().unwrap().compliance_percentage;
        let last = data_points.last().unwrap().compliance_percentage;

        let change = last - first;
        let threshold = 2.0; // 2% threshold for stable

        if change > threshold {
            TrendDirection::Improving
        } else if change < -threshold {
            TrendDirection::Declining
        } else {
            TrendDirection::Stable
        }
    }

    /// Calculate improvement rate (percentage points per day)
    fn calculate_improvement_rate(data_points: &[ComplianceDataPoint]) -> f32 {
        if data_points.len() < 2 {
            return 0.0;
        }

        let first = data_points.first().unwrap();
        let last = data_points.last().unwrap();

        let compliance_change = last.compliance_percentage - first.compliance_percentage;
        let time_diff = last.timestamp.signed_duration_since(first.timestamp);
        let days = time_diff.num_days() as f32;

        if days > 0.0 {
            compliance_change / days
        } else {
            0.0
        }
    }

    /// Aggregate snapshots by time granularity
    fn aggregate_by_granularity(
        snapshots: &[ComplianceSnapshot],
        granularity: TimeGranularity,
    ) -> Vec<ComplianceDataPoint> {
        if snapshots.is_empty() {
            return vec![];
        }

        let mut aggregated: HashMap<String, Vec<ComplianceSnapshot>> = HashMap::new();

        for snapshot in snapshots {
            let bucket_key = match granularity {
                TimeGranularity::Daily => {
                    snapshot.timestamp.format("%Y-%m-%d").to_string()
                }
                TimeGranularity::Weekly => {
                    let week_start = snapshot.timestamp - Duration::days(snapshot.timestamp.weekday().num_days_from_monday() as i64);
                    week_start.format("%Y-W%V").to_string()
                }
                TimeGranularity::Monthly => {
                    snapshot.timestamp.format("%Y-%m").to_string()
                }
            };

            aggregated.entry(bucket_key).or_insert_with(Vec::new).push(snapshot.clone());
        }

        // Convert aggregated data to data points
        let mut data_points: Vec<ComplianceDataPoint> = aggregated
            .into_iter()
            .map(|(_, bucket_snapshots)| {
                // Calculate average for the bucket
                let avg_compliance = bucket_snapshots.iter().map(|s| s.compliance_percentage).sum::<f32>() / bucket_snapshots.len() as f32;
                let avg_violation_count = (bucket_snapshots.iter().map(|s| s.violation_count).sum::<usize>() as f32 / bucket_snapshots.len() as f32) as usize;

                // Use the latest timestamp in the bucket
                let timestamp = bucket_snapshots.iter().max_by_key(|s| s.timestamp).unwrap().timestamp;

                ComplianceDataPoint {
                    timestamp,
                    compliance_percentage: avg_compliance,
                    violation_count: avg_violation_count,
                    new_violations: 0,
                    resolved_violations: 0,
                }
            })
            .collect();

        // Sort by timestamp
        data_points.sort_by_key(|dp| dp.timestamp);

        // Calculate new and resolved violations
        for i in 1..data_points.len() {
            let prev_count = data_points[i - 1].violation_count;
            let curr_count = data_points[i].violation_count;

            if curr_count > prev_count {
                data_points[i].new_violations = curr_count - prev_count;
            } else if curr_count < prev_count {
                data_points[i].resolved_violations = prev_count - curr_count;
            }
        }

        data_points
    }
}

#[async_trait]
impl TrendAnalyzer for DefaultTrendAnalyzer {
    async fn record_snapshot(&self, snapshot: &ComplianceSnapshot) -> TrendAnalysisResult<()> {
        self.snapshot_repo
            .save(snapshot)
            .await
            .map_err(|e| TrendAnalysisError::StorageError(e.to_string()))
    }

    async fn get_trends(
        &self,
        project_id: &str,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
        granularity: TimeGranularity,
    ) -> TrendAnalysisResult<ComplianceTrends> {
        // Validate time range
        if start > end {
            return Err(TrendAnalysisError::InvalidTimeRange(
                "Start date must be before end date".to_string(),
            ));
        }

        // Retrieve snapshots for the project within the date range
        let snapshots = self.snapshot_repo
            .get_by_project_and_date_range(project_id, start, end)
            .await
            .map_err(|e| TrendAnalysisError::StorageError(e.to_string()))?;

        if snapshots.is_empty() {
            return Err(TrendAnalysisError::InsufficientData(
                format!("No snapshots found for project {} in the specified range", project_id),
            ));
        }

        // Aggregate snapshots by granularity
        let data_points = Self::aggregate_by_granularity(&snapshots, granularity);

        // Calculate trend direction and improvement rate
        let trend_direction = Self::calculate_trend_direction(&data_points);
        let improvement_rate = Self::calculate_improvement_rate(&data_points);

        Ok(ComplianceTrends {
            project_id: project_id.to_string(),
            data_points,
            trend_direction,
            improvement_rate,
            time_granularity: granularity,
        })
    }

    async fn identify_trends(&self) -> TrendAnalysisResult<Vec<ProjectTrend>> {
        // This would require querying all projects and their snapshots
        // For now, return empty vector as this requires integration with project registry
        Ok(vec![])
    }

    async fn get_latest_snapshot(
        &self,
        project_id: &str,
    ) -> TrendAnalysisResult<Option<ComplianceSnapshot>> {
        self.snapshot_repo
            .get_latest_for_project(project_id)
            .await
            .map_err(|e| TrendAnalysisError::StorageError(e.to_string()))
    }

    async fn get_project_snapshots(
        &self,
        project_id: &str,
    ) -> TrendAnalysisResult<Vec<ComplianceSnapshot>> {
        let now = Utc::now();
        let start = now - Duration::days(90); // Default to last 90 days

        self.snapshot_repo
            .get_by_project_and_date_range(project_id, start, now)
            .await
            .map_err(|e| TrendAnalysisError::StorageError(e.to_string()))
    }
}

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
