// Analytics reporting system

use crate::telemetry::error::TelemetryResult;
use crate::telemetry::metrics::AggregatedMetric;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Analytics report types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ReportType {
    RealTime,
    Daily,
    Weekly,
    Monthly,
    Custom,
}

/// Real-time dashboard metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardMetrics {
    pub generation_queue_depth: u64,
    pub active_operations: u64,
    pub current_memory_usage_mb: f64,
    pub recent_error_rate: f64,
    pub avg_generation_time_ms: f64,
}

/// Trend analysis report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrendReport {
    pub metric_name: String,
    pub current_value: f64,
    pub previous_value: f64,
    pub trend_percentage: f64,
    pub direction: TrendDirection,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TrendDirection {
    Improving,
    Degrading,
    Stable,
}

/// Executive summary report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutiveSummary {
    pub period: String,
    pub total_projects_created: u64,
    pub total_generations: u64,
    pub avg_generation_time_ms: f64,
    pub success_rate_percentage: f64,
    pub top_templates: Vec<(String, u64)>,
    pub error_summary: HashMap<String, u64>,
}

/// Anomaly alert
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnomalyAlert {
    pub metric_name: String,
    pub current_value: f64,
    pub expected_range: (f64, f64),
    pub severity: AlertSeverity,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AlertSeverity {
    Info,
    Warning,
    Critical,
}

/// Analytics reporter
pub struct AnalyticsReporter;

impl AnalyticsReporter {
    /// Generate real-time dashboard metrics
    pub fn generate_dashboard(
        aggregated: &[AggregatedMetric],
    ) -> TelemetryResult<DashboardMetrics> {
        let mut generation_queue_depth = 0u64;
        let mut active_operations = 0u64;
        let mut current_memory_usage_mb = 0.0;
        let mut recent_error_rate = 0.0;
        let mut avg_generation_time_ms = 0.0;

        for agg in aggregated {
            match agg.name.as_str() {
                "generation_queue_depth" => generation_queue_depth = agg.mean as u64,
                "active_operations" => active_operations = agg.mean as u64,
                "memory_usage_mb" => current_memory_usage_mb = agg.mean,
                "error_rate" => recent_error_rate = agg.mean,
                "generation_duration_ms" => avg_generation_time_ms = agg.mean,
                _ => {}
            }
        }

        Ok(DashboardMetrics {
            generation_queue_depth,
            active_operations,
            current_memory_usage_mb,
            recent_error_rate,
            avg_generation_time_ms,
        })
    }

    /// Generate trend analysis
    pub fn generate_trends(
        current: &[AggregatedMetric],
        previous: &[AggregatedMetric],
    ) -> TelemetryResult<Vec<TrendReport>> {
        let mut trends = Vec::new();

        for curr in current {
            if let Some(prev) = previous.iter().find(|p| p.name == curr.name) {
                let trend_percentage = if prev.mean == 0.0 {
                    0.0
                } else {
                    ((curr.mean - prev.mean) / prev.mean) * 100.0
                };

                let direction = if trend_percentage > 5.0 {
                    TrendDirection::Degrading
                } else if trend_percentage < -5.0 {
                    TrendDirection::Improving
                } else {
                    TrendDirection::Stable
                };

                trends.push(TrendReport {
                    metric_name: curr.name.clone(),
                    current_value: curr.mean,
                    previous_value: prev.mean,
                    trend_percentage,
                    direction,
                });
            }
        }

        Ok(trends)
    }

    /// Generate executive summary
    pub fn generate_executive_summary(
        aggregated: &[AggregatedMetric],
        period: impl Into<String>,
    ) -> TelemetryResult<ExecutiveSummary> {
        let mut total_projects_created = 0u64;
        let mut total_generations = 0u64;
        let mut avg_generation_time_ms = 0.0;
        let mut success_rate_percentage = 0.0;
        let mut top_templates: HashMap<String, u64> = HashMap::new();
        let mut error_summary: HashMap<String, u64> = HashMap::new();

        for agg in aggregated {
            match agg.name.as_str() {
                "projects_created" => total_projects_created = agg.sum as u64,
                "generations_total" => total_generations = agg.sum as u64,
                "generation_duration_ms" => avg_generation_time_ms = agg.mean,
                "success_rate" => success_rate_percentage = agg.mean,
                "template_usage" => {
                    if let Some(template) = agg.tags.get("template") {
                        *top_templates.entry(template.clone()).or_insert(0) += agg.sum as u64;
                    }
                }
                "errors" => {
                    if let Some(error_type) = agg.tags.get("error_type") {
                        *error_summary.entry(error_type.clone()).or_insert(0) += agg.sum as u64;
                    }
                }
                _ => {}
            }
        }

        // Sort templates by usage
        let mut top_templates_vec: Vec<_> = top_templates.into_iter().collect();
        top_templates_vec.sort_by(|a, b| b.1.cmp(&a.1));
        let top_templates = top_templates_vec.into_iter().take(5).collect();

        Ok(ExecutiveSummary {
            period: period.into(),
            total_projects_created,
            total_generations,
            avg_generation_time_ms,
            success_rate_percentage,
            top_templates,
            error_summary,
        })
    }

    /// Detect anomalies
    pub fn detect_anomalies(
        aggregated: &[AggregatedMetric],
        thresholds: &HashMap<String, (f64, f64)>,
    ) -> TelemetryResult<Vec<AnomalyAlert>> {
        let mut alerts = Vec::new();

        for agg in aggregated {
            if let Some((min, max)) = thresholds.get(&agg.name) {
                if agg.mean < *min || agg.mean > *max {
                    let severity = if agg.mean < *min * 0.5 || agg.mean > *max * 2.0 {
                        AlertSeverity::Critical
                    } else {
                        AlertSeverity::Warning
                    };

                    alerts.push(AnomalyAlert {
                        metric_name: agg.name.clone(),
                        current_value: agg.mean,
                        expected_range: (*min, *max),
                        severity,
                        timestamp: agg.period_end,
                    });
                }
            }
        }

        Ok(alerts)
    }

    /// Format report as JSON
    pub fn format_json<T: Serialize>(data: &T) -> TelemetryResult<String> {
        Ok(serde_json::to_string_pretty(data)?)
    }

    /// Format report as CSV
    pub fn format_csv(aggregated: &[AggregatedMetric]) -> TelemetryResult<String> {
        let mut csv = String::from("name,count,sum,min,max,mean,p50,p95,p99\n");

        for agg in aggregated {
            csv.push_str(&format!(
                "{},{},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2}\n",
                agg.name, agg.count, agg.sum, agg.min, agg.max, agg.mean, agg.p50, agg.p95, agg.p99
            ));
        }

        Ok(csv)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_dashboard() {
        let aggregated = vec![
            AggregatedMetric::from_samples(
                "generation_queue_depth",
                vec![5.0],
                0,
                1000,
                HashMap::new(),
            ),
            AggregatedMetric::from_samples(
                "active_operations",
                vec![3.0],
                0,
                1000,
                HashMap::new(),
            ),
        ];

        let dashboard = AnalyticsReporter::generate_dashboard(&aggregated).unwrap();
        assert_eq!(dashboard.generation_queue_depth, 5);
        assert_eq!(dashboard.active_operations, 3);
    }

    #[test]
    fn test_format_csv() {
        let aggregated = vec![AggregatedMetric::from_samples(
            "test",
            vec![1.0, 2.0, 3.0],
            0,
            1000,
            HashMap::new(),
        )];

        let csv = AnalyticsReporter::format_csv(&aggregated).unwrap();
        assert!(csv.contains("test"));
        assert!(csv.contains("3")); // count
    }
}
