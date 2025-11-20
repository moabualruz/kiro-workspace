use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

use super::errors::ExceptionManagementResult;
use super::{ApprovedExceptionRecord, ExceptionRegistry};

/// Report query parameters
#[derive(Debug, Clone)]
pub struct ReportQuery {
    pub workspace_id: String,
    pub start_date: DateTime<Utc>,
    pub end_date: DateTime<Utc>,
    pub standard_id: Option<String>,
    pub project_id: Option<String>,
    pub developer_id: Option<String>,
}

/// Exception usage report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExceptionUsageReport {
    pub period_start: DateTime<Utc>,
    pub period_end: DateTime<Utc>,
    pub total_requests: usize,
    pub approved_count: usize,
    pub rejected_count: usize,
    pub approval_rate: f64,
    pub by_standard: Vec<StandardExceptionStats>,
    pub by_developer: Vec<DeveloperExceptionStats>,
    pub by_project: Vec<ProjectExceptionStats>,
}

/// Statistics for a standard
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StandardExceptionStats {
    pub standard_id: String,
    pub standard_name: String,
    pub exception_count: usize,
    pub approval_rate: f64,
    pub average_duration_days: f64,
}

/// Statistics for a developer
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DeveloperExceptionStats {
    pub developer_id: String,
    pub exception_count: usize,
    pub approval_rate: f64,
    pub most_common_standard: Option<String>,
}

/// Statistics for a project
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProjectExceptionStats {
    pub project_id: String,
    pub exception_count: usize,
    pub approval_rate: f64,
}

/// Approval metrics
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ApprovalMetrics {
    pub total_requests: usize,
    pub approved: usize,
    pub rejected: usize,
    pub pending: usize,
    pub approval_rate: f64,
    pub average_approval_time_hours: f64,
}

/// Trait for generating exception reports
#[async_trait::async_trait]
pub trait ExceptionReporter: Send + Sync {
    /// Generate a usage report
    async fn generate_usage_report(&self, query: ReportQuery) -> ExceptionManagementResult<ExceptionUsageReport>;

    /// Get frequently excepted standards
    async fn get_frequently_excepted_standards(
        &self,
        workspace_id: &str,
        limit: usize,
    ) -> ExceptionManagementResult<Vec<StandardExceptionStats>>;

    /// Get approval metrics
    async fn get_approval_metrics(
        &self,
        workspace_id: &str,
        start_date: DateTime<Utc>,
        end_date: DateTime<Utc>,
    ) -> ExceptionManagementResult<ApprovalMetrics>;

    /// Get developer exception statistics
    async fn get_developer_exception_stats(
        &self,
        workspace_id: &str,
    ) -> ExceptionManagementResult<Vec<DeveloperExceptionStats>>;
}

/// Default implementation of ExceptionReporter
pub struct DefaultExceptionReporter {
    registry: Arc<dyn ExceptionRegistry>,
}

impl DefaultExceptionReporter {
    /// Create a new reporter
    pub fn new(registry: Arc<dyn ExceptionRegistry>) -> Self {
        Self { registry }
    }

    /// Extract project ID from file path
    pub fn extract_project_id(file_path: &str) -> String {
        // Extract the first component of the path as project ID
        file_path
            .split('/')
            .next()
            .unwrap_or("unknown")
            .to_string()
    }

    /// Calculate average duration in days
    fn calculate_average_duration(exceptions: &[ApprovedExceptionRecord]) -> f64 {
        if exceptions.is_empty() {
            return 0.0;
        }

        let total_duration: i64 = exceptions
            .iter()
            .map(|e| {
                match &e.duration {
                    super::ExceptionDuration::Permanent => {
                        // For permanent exceptions, use days since approval
                        (Utc::now() - e.approval_timestamp).num_days()
                    }
                    super::ExceptionDuration::TimeLimited { expires_at } => {
                        (*expires_at - e.approval_timestamp).num_days()
                    }
                }
            })
            .sum();

        (total_duration as f64) / (exceptions.len() as f64)
    }
}

#[async_trait::async_trait]
impl ExceptionReporter for DefaultExceptionReporter {
    async fn generate_usage_report(&self, query: ReportQuery) -> ExceptionManagementResult<ExceptionUsageReport> {
        // Get all exceptions for the workspace
        let all_exceptions = self.registry.get_active_exceptions(&query.workspace_id)?;

        // Filter by date range and other criteria
        let filtered_exceptions: Vec<ApprovedExceptionRecord> = all_exceptions
            .into_iter()
            .filter(|e| {
                // Filter by date range
                if e.approval_timestamp < query.start_date || e.approval_timestamp > query.end_date {
                    return false;
                }

                // Filter by standard_id if specified
                if let Some(ref std_id) = query.standard_id {
                    if e.standard_id != *std_id {
                        return false;
                    }
                }

                // Filter by project_id if specified
                if let Some(ref proj_id) = query.project_id {
                    if !e.violation_location.file.contains(proj_id) {
                        return false;
                    }
                }

                // Filter by developer_id if specified
                if let Some(ref dev_id) = query.developer_id {
                    if e.developer_id != *dev_id {
                        return false;
                    }
                }

                true
            })
            .collect();

        // Calculate statistics by standard
        let mut by_standard_map: HashMap<String, Vec<ApprovedExceptionRecord>> = HashMap::new();
        for exception in &filtered_exceptions {
            by_standard_map
                .entry(exception.standard_id.clone())
                .or_insert_with(Vec::new)
                .push(exception.clone());
        }

        let by_standard: Vec<StandardExceptionStats> = by_standard_map
            .into_iter()
            .map(|(standard_id, exceptions)| {
                let standard_name = exceptions
                    .first()
                    .map(|e| e.standard_name.clone())
                    .unwrap_or_else(|| standard_id.clone());

                let exception_count = exceptions.len();
                let average_duration_days = Self::calculate_average_duration(&exceptions);

                StandardExceptionStats {
                    standard_id,
                    standard_name,
                    exception_count,
                    approval_rate: 1.0, // All are approved since we're querying active exceptions
                    average_duration_days,
                }
            })
            .collect();

        // Calculate statistics by developer
        let mut by_developer_map: HashMap<String, Vec<ApprovedExceptionRecord>> = HashMap::new();
        for exception in &filtered_exceptions {
            by_developer_map
                .entry(exception.developer_id.clone())
                .or_insert_with(Vec::new)
                .push(exception.clone());
        }

        let by_developer: Vec<DeveloperExceptionStats> = by_developer_map
            .into_iter()
            .map(|(developer_id, exceptions)| {
                let exception_count = exceptions.len();

                // Find most common standard
                let mut standard_counts: HashMap<String, usize> = HashMap::new();
                for exception in &exceptions {
                    *standard_counts.entry(exception.standard_id.clone()).or_insert(0) += 1;
                }

                let most_common_standard = standard_counts
                    .into_iter()
                    .max_by_key(|(_, count)| *count)
                    .map(|(std_id, _)| std_id);

                DeveloperExceptionStats {
                    developer_id,
                    exception_count,
                    approval_rate: 1.0, // All are approved
                    most_common_standard,
                }
            })
            .collect();

        // Calculate statistics by project
        let mut by_project_map: HashMap<String, Vec<ApprovedExceptionRecord>> = HashMap::new();
        for exception in &filtered_exceptions {
            let project_id = Self::extract_project_id(&exception.violation_location.file);
            by_project_map
                .entry(project_id)
                .or_insert_with(Vec::new)
                .push(exception.clone());
        }

        let by_project: Vec<ProjectExceptionStats> = by_project_map
            .into_iter()
            .map(|(project_id, exceptions)| {
                let exception_count = exceptions.len();

                ProjectExceptionStats {
                    project_id,
                    exception_count,
                    approval_rate: 1.0, // All are approved
                }
            })
            .collect();

        let total_requests = filtered_exceptions.len();

        Ok(ExceptionUsageReport {
            period_start: query.start_date,
            period_end: query.end_date,
            total_requests,
            approved_count: total_requests,
            rejected_count: 0,
            approval_rate: if total_requests > 0 { 1.0 } else { 0.0 },
            by_standard,
            by_developer,
            by_project,
        })
    }

    async fn get_frequently_excepted_standards(
        &self,
        workspace_id: &str,
        limit: usize,
    ) -> ExceptionManagementResult<Vec<StandardExceptionStats>> {
        let all_exceptions = self.registry.get_active_exceptions(workspace_id)?;

        // Group by standard
        let mut standard_map: HashMap<String, Vec<ApprovedExceptionRecord>> = HashMap::new();
        for exception in all_exceptions {
            standard_map
                .entry(exception.standard_id.clone())
                .or_insert_with(Vec::new)
                .push(exception);
        }

        // Convert to stats and sort by exception count
        let mut stats: Vec<StandardExceptionStats> = standard_map
            .into_iter()
            .map(|(standard_id, exceptions)| {
                let standard_name = exceptions
                    .first()
                    .map(|e| e.standard_name.clone())
                    .unwrap_or_else(|| standard_id.clone());

                let exception_count = exceptions.len();
                let average_duration_days = Self::calculate_average_duration(&exceptions);

                StandardExceptionStats {
                    standard_id,
                    standard_name,
                    exception_count,
                    approval_rate: 1.0,
                    average_duration_days,
                }
            })
            .collect();

        // Sort by exception count (descending)
        stats.sort_by(|a, b| b.exception_count.cmp(&a.exception_count));

        // Limit results
        stats.truncate(limit);

        Ok(stats)
    }

    async fn get_approval_metrics(
        &self,
        workspace_id: &str,
        start_date: DateTime<Utc>,
        end_date: DateTime<Utc>,
    ) -> ExceptionManagementResult<ApprovalMetrics> {
        let all_exceptions = self.registry.get_active_exceptions(workspace_id)?;

        // Filter by date range
        let filtered_exceptions: Vec<ApprovedExceptionRecord> = all_exceptions
            .into_iter()
            .filter(|e| e.approval_timestamp >= start_date && e.approval_timestamp <= end_date)
            .collect();

        let total_requests = filtered_exceptions.len();
        let approved = total_requests; // All active exceptions are approved
        let rejected = 0; // We don't track rejected in active exceptions
        let pending = 0; // We don't track pending in active exceptions

        let approval_rate = if total_requests > 0 {
            (approved as f64) / (total_requests as f64)
        } else {
            0.0
        };

        // Calculate average approval time
        let average_approval_time_hours = if !filtered_exceptions.is_empty() {
            let total_time: i64 = filtered_exceptions
                .iter()
                .map(|e| (Utc::now() - e.approval_timestamp).num_hours())
                .sum();
            (total_time as f64) / (filtered_exceptions.len() as f64)
        } else {
            0.0
        };

        Ok(ApprovalMetrics {
            total_requests,
            approved,
            rejected,
            pending,
            approval_rate,
            average_approval_time_hours,
        })
    }

    async fn get_developer_exception_stats(
        &self,
        workspace_id: &str,
    ) -> ExceptionManagementResult<Vec<DeveloperExceptionStats>> {
        let all_exceptions = self.registry.get_active_exceptions(workspace_id)?;

        // Group by developer
        let mut developer_map: HashMap<String, Vec<ApprovedExceptionRecord>> = HashMap::new();
        for exception in all_exceptions {
            developer_map
                .entry(exception.developer_id.clone())
                .or_insert_with(Vec::new)
                .push(exception);
        }

        // Convert to stats
        let stats: Vec<DeveloperExceptionStats> = developer_map
            .into_iter()
            .map(|(developer_id, exceptions)| {
                let exception_count = exceptions.len();

                // Find most common standard
                let mut standard_counts: HashMap<String, usize> = HashMap::new();
                for exception in &exceptions {
                    *standard_counts.entry(exception.standard_id.clone()).or_insert(0) += 1;
                }

                let most_common_standard = standard_counts
                    .into_iter()
                    .max_by_key(|(_, count)| *count)
                    .map(|(std_id, _)| std_id);

                DeveloperExceptionStats {
                    developer_id,
                    exception_count,
                    approval_rate: 1.0,
                    most_common_standard,
                }
            })
            .collect();

        Ok(stats)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::exception_management::{
        ExceptionDuration, ExceptionScope, InMemoryExceptionRegistry,
    };
    use crate::standards::enforcement_types::CodeLocation;

    fn create_test_exception(
        id: &str,
        developer_id: &str,
        workspace_id: &str,
        standard_id: &str,
        standard_name: &str,
        file_path: &str,
    ) -> ApprovedExceptionRecord {
        ApprovedExceptionRecord::new(
            id.to_string(),
            format!("req-{}", id),
            developer_id.to_string(),
            workspace_id.to_string(),
            standard_id.to_string(),
            standard_name.to_string(),
            CodeLocation::new(file_path.to_string(), 10, 5, "context".to_string()),
            "This is a valid rationale for the exception".to_string(),
            ExceptionScope::SingleFile(file_path.to_string()),
            ExceptionDuration::Permanent,
            "admin-1".to_string(),
            None,
        )
    }

    #[tokio::test]
    async fn test_generate_usage_report() {
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let reporter = DefaultExceptionReporter::new(registry.clone());

        let exc1 = create_test_exception("exc-1", "dev-1", "ws-1", "std-1", "Standard 1", "project-1/src/main.rs");
        let exc2 = create_test_exception("exc-2", "dev-2", "ws-1", "std-2", "Standard 2", "project-1/src/lib.rs");
        let exc3 = create_test_exception("exc-3", "dev-1", "ws-1", "std-1", "Standard 1", "project-2/src/main.rs");

        assert!(registry.register_exception(&exc1).is_ok());
        assert!(registry.register_exception(&exc2).is_ok());
        assert!(registry.register_exception(&exc3).is_ok());

        let query = ReportQuery {
            workspace_id: "ws-1".to_string(),
            start_date: Utc::now() - chrono::Duration::days(1),
            end_date: Utc::now() + chrono::Duration::days(1),
            standard_id: None,
            project_id: None,
            developer_id: None,
        };

        let report = reporter.generate_usage_report(query).await.unwrap();
        assert_eq!(report.total_requests, 3);
        assert_eq!(report.approved_count, 3);
        assert_eq!(report.approval_rate, 1.0);
        assert_eq!(report.by_standard.len(), 2);
        assert_eq!(report.by_developer.len(), 2);
    }

    #[tokio::test]
    async fn test_generate_usage_report_with_standard_filter() {
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let reporter = DefaultExceptionReporter::new(registry.clone());

        let exc1 = create_test_exception("exc-1", "dev-1", "ws-1", "std-1", "Standard 1", "project-1/src/main.rs");
        let exc2 = create_test_exception("exc-2", "dev-2", "ws-1", "std-2", "Standard 2", "project-1/src/lib.rs");

        assert!(registry.register_exception(&exc1).is_ok());
        assert!(registry.register_exception(&exc2).is_ok());

        let query = ReportQuery {
            workspace_id: "ws-1".to_string(),
            start_date: Utc::now() - chrono::Duration::days(1),
            end_date: Utc::now() + chrono::Duration::days(1),
            standard_id: Some("std-1".to_string()),
            project_id: None,
            developer_id: None,
        };

        let report = reporter.generate_usage_report(query).await.unwrap();
        assert_eq!(report.total_requests, 1);
        assert_eq!(report.by_standard.len(), 1);
        assert_eq!(report.by_standard[0].standard_id, "std-1");
    }

    #[tokio::test]
    async fn test_get_frequently_excepted_standards() {
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let reporter = DefaultExceptionReporter::new(registry.clone());

        let exc1 = create_test_exception("exc-1", "dev-1", "ws-1", "std-1", "Standard 1", "project-1/src/main.rs");
        let exc2 = create_test_exception("exc-2", "dev-1", "ws-1", "std-1", "Standard 1", "project-1/src/lib.rs");
        let exc3 = create_test_exception("exc-3", "dev-2", "ws-1", "std-2", "Standard 2", "project-1/src/other.rs");

        assert!(registry.register_exception(&exc1).is_ok());
        assert!(registry.register_exception(&exc2).is_ok());
        assert!(registry.register_exception(&exc3).is_ok());

        let standards = reporter.get_frequently_excepted_standards("ws-1", 10).await.unwrap();
        assert_eq!(standards.len(), 2);
        assert_eq!(standards[0].standard_id, "std-1");
        assert_eq!(standards[0].exception_count, 2);
        assert_eq!(standards[1].standard_id, "std-2");
        assert_eq!(standards[1].exception_count, 1);
    }

    #[tokio::test]
    async fn test_get_frequently_excepted_standards_with_limit() {
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let reporter = DefaultExceptionReporter::new(registry.clone());

        let exc1 = create_test_exception("exc-1", "dev-1", "ws-1", "std-1", "Standard 1", "project-1/src/main.rs");
        let exc2 = create_test_exception("exc-2", "dev-1", "ws-1", "std-2", "Standard 2", "project-1/src/lib.rs");
        let exc3 = create_test_exception("exc-3", "dev-2", "ws-1", "std-3", "Standard 3", "project-1/src/other.rs");

        assert!(registry.register_exception(&exc1).is_ok());
        assert!(registry.register_exception(&exc2).is_ok());
        assert!(registry.register_exception(&exc3).is_ok());

        let standards = reporter.get_frequently_excepted_standards("ws-1", 2).await.unwrap();
        assert_eq!(standards.len(), 2);
    }

    #[tokio::test]
    async fn test_get_approval_metrics() {
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let reporter = DefaultExceptionReporter::new(registry.clone());

        let exc1 = create_test_exception("exc-1", "dev-1", "ws-1", "std-1", "Standard 1", "project-1/src/main.rs");
        let exc2 = create_test_exception("exc-2", "dev-2", "ws-1", "std-2", "Standard 2", "project-1/src/lib.rs");

        assert!(registry.register_exception(&exc1).is_ok());
        assert!(registry.register_exception(&exc2).is_ok());

        let metrics = reporter
            .get_approval_metrics(
                "ws-1",
                Utc::now() - chrono::Duration::days(1),
                Utc::now() + chrono::Duration::days(1),
            )
            .await
            .unwrap();

        assert_eq!(metrics.total_requests, 2);
        assert_eq!(metrics.approved, 2);
        assert_eq!(metrics.rejected, 0);
        assert_eq!(metrics.approval_rate, 1.0);
    }

    #[tokio::test]
    async fn test_get_developer_exception_stats() {
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let reporter = DefaultExceptionReporter::new(registry.clone());

        let exc1 = create_test_exception("exc-1", "dev-1", "ws-1", "std-1", "Standard 1", "project-1/src/main.rs");
        let exc2 = create_test_exception("exc-2", "dev-1", "ws-1", "std-1", "Standard 1", "project-1/src/lib.rs");
        let exc3 = create_test_exception("exc-3", "dev-2", "ws-1", "std-2", "Standard 2", "project-1/src/other.rs");

        assert!(registry.register_exception(&exc1).is_ok());
        assert!(registry.register_exception(&exc2).is_ok());
        assert!(registry.register_exception(&exc3).is_ok());

        let stats = reporter.get_developer_exception_stats("ws-1").await.unwrap();
        assert_eq!(stats.len(), 2);

        let dev1_stats = stats.iter().find(|s| s.developer_id == "dev-1").unwrap();
        assert_eq!(dev1_stats.exception_count, 2);
        assert_eq!(dev1_stats.most_common_standard, Some("std-1".to_string()));

        let dev2_stats = stats.iter().find(|s| s.developer_id == "dev-2").unwrap();
        assert_eq!(dev2_stats.exception_count, 1);
        assert_eq!(dev2_stats.most_common_standard, Some("std-2".to_string()));
    }

    #[test]
    fn test_extract_project_id() {
        assert_eq!(
            DefaultExceptionReporter::extract_project_id("project-1/src/main.rs"),
            "project-1"
        );
        assert_eq!(
            DefaultExceptionReporter::extract_project_id("project-2/src/lib.rs"),
            "project-2"
        );
        assert_eq!(
            DefaultExceptionReporter::extract_project_id("src/main.rs"),
            "src"
        );
    }
}
