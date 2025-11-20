//! Compliance Reporting Coordinator
//!
//! This module coordinates all compliance reporting components (Report Generator, Trend Analyzer,
//! Project Ranker, Export Engine, and Audit Logger) and integrates them with the Standards
//! Validator and Enforcer.

use crate::governance::compliance_reporting::*;
use crate::governance::compliance_storage::*;
use crate::governance::report_generator::*;
use crate::governance::trend_analyzer::*;
use crate::governance::project_ranker::*;
use crate::governance::export_engine::*;
use crate::governance::audit_logger::*;
use crate::governance::{
    project_ranker, trend_analyzer, audit_logger, export_engine, report_generator,
};
use chrono::Utc;
use std::sync::Arc;

/// Error type for compliance coordination
#[derive(Debug, Clone)]
pub enum ComplianceCoordinationError {
    /// Report generation error
    ReportGenerationError(String),
    /// Trend analysis error
    TrendAnalysisError(String),
    /// Project ranking error
    ProjectRankingError(String),
    /// Export error
    ExportError(String),
    /// Audit logging error
    AuditLoggingError(String),
    /// Storage error
    StorageError(String),
    /// Invalid state
    InvalidState(String),
    /// Internal error
    Internal(String),
}

impl std::fmt::Display for ComplianceCoordinationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ComplianceCoordinationError::ReportGenerationError(msg) => {
                write!(f, "Report generation error: {}", msg)
            }
            ComplianceCoordinationError::TrendAnalysisError(msg) => {
                write!(f, "Trend analysis error: {}", msg)
            }
            ComplianceCoordinationError::ProjectRankingError(msg) => {
                write!(f, "Project ranking error: {}", msg)
            }
            ComplianceCoordinationError::ExportError(msg) => write!(f, "Export error: {}", msg),
            ComplianceCoordinationError::AuditLoggingError(msg) => {
                write!(f, "Audit logging error: {}", msg)
            }
            ComplianceCoordinationError::StorageError(msg) => write!(f, "Storage error: {}", msg),
            ComplianceCoordinationError::InvalidState(msg) => write!(f, "Invalid state: {}", msg),
            ComplianceCoordinationError::Internal(msg) => write!(f, "Internal error: {}", msg),
        }
    }
}

impl std::error::Error for ComplianceCoordinationError {}

pub type ComplianceCoordinationResult<T> = Result<T, ComplianceCoordinationError>;

/// Compliance Reporting Coordinator
///
/// Coordinates all compliance reporting components and provides a unified interface
/// for generating reports, analyzing trends, ranking projects, exporting data, and
/// maintaining audit trails.
pub struct ComplianceReportingCoordinator {
    report_generator: Arc<dyn ReportGenerator>,
    trend_analyzer: Arc<dyn TrendAnalyzer>,
    project_ranker: Arc<dyn ProjectRanker>,
    export_engine: Arc<dyn ExportEngine>,
    audit_logger: Arc<dyn ComplianceAuditLogger>,
    storage_manager: Arc<dyn ComplianceStorageManager>,
    current_user: String,
}

impl ComplianceReportingCoordinator {
    /// Create a new compliance reporting coordinator
    pub fn new(
        report_generator: Arc<dyn ReportGenerator>,
        trend_analyzer: Arc<dyn TrendAnalyzer>,
        project_ranker: Arc<dyn ProjectRanker>,
        export_engine: Arc<dyn ExportEngine>,
        audit_logger: Arc<dyn ComplianceAuditLogger>,
        storage_manager: Arc<dyn ComplianceStorageManager>,
        current_user: String,
    ) -> Self {
        ComplianceReportingCoordinator {
            report_generator,
            trend_analyzer,
            project_ranker,
            export_engine,
            audit_logger,
            storage_manager,
            current_user,
        }
    }

    /// Generate a compliance report and log the action
    pub async fn generate_and_log_report(
        &self,
        violations: Vec<Violation>,
        filters: ReportFilters,
    ) -> ComplianceCoordinationResult<ComplianceReport> {
        // Generate the report
        let report = self
            .report_generator
            .generate_report(violations.clone(), filters.clone())
            .await
            .map_err(|e| ComplianceCoordinationError::ReportGenerationError(e.to_string()))?;

        // Log the report generation event
        let report_event = ReportGenerationEvent {
            timestamp: Utc::now(),
            user: self.current_user.clone(),
            report_id: report.id.clone(),
            filters: format!("{:?}", filters),
            projects_included: report.projects.len(),
            violations_found: report.total_violations(),
        };

        self.audit_logger
            .log_report_generation(report_event)
            .await
            .map_err(|e| ComplianceCoordinationError::AuditLoggingError(e.to_string()))?;

        // Save the report to storage
        let report_repo = self.storage_manager.report_repository();
        report_repo
            .save(&report)
            .await
            .map_err(|e| ComplianceCoordinationError::StorageError(e.to_string()))?;

        Ok(report)
    }

    /// Record a compliance snapshot for trend analysis
    pub async fn record_compliance_snapshot(
        &self,
        snapshot: ComplianceSnapshot,
    ) -> ComplianceCoordinationResult<()> {
        self.trend_analyzer
            .record_snapshot(&snapshot)
            .await
            .map_err(|e| ComplianceCoordinationError::TrendAnalysisError(e.to_string()))?;

        // Save to storage
        let snapshot_repo = self.storage_manager.snapshot_repository();
        snapshot_repo
            .save(&snapshot)
            .await
            .map_err(|e| ComplianceCoordinationError::StorageError(e.to_string()))?;

        Ok(())
    }

    /// Get compliance trends for a project
    pub async fn get_project_trends(
        &self,
        project_id: &str,
        start: chrono::DateTime<chrono::Utc>,
        end: chrono::DateTime<chrono::Utc>,
        granularity: TimeGranularity,
    ) -> ComplianceCoordinationResult<ComplianceTrends> {
        self.trend_analyzer
            .get_trends(project_id, start, end, granularity)
            .await
            .map_err(|e| ComplianceCoordinationError::TrendAnalysisError(e.to_string()))
    }

    /// Rank projects by compliance status
    pub async fn rank_projects(
        &self,
        projects: Vec<ProjectCompliance>,
        sort_by: RankingCriteria,
    ) -> ComplianceCoordinationResult<Vec<RankedProject>> {
        self.project_ranker
            .rank_projects(projects, sort_by)
            .await
            .map_err(|e| ComplianceCoordinationError::ProjectRankingError(e.to_string()))
    }

    /// Get violations for a project with filtering
    pub async fn get_project_violations(
        &self,
        project_id: &str,
        violations: Vec<Violation>,
        filters: ViolationFilters,
    ) -> ComplianceCoordinationResult<Vec<ViolationDetail>> {
        self.project_ranker
            .get_project_violations(project_id, violations, filters)
            .await
            .map_err(|e| ComplianceCoordinationError::ProjectRankingError(e.to_string()))
    }

    /// Get remediation guidance for a violation
    pub async fn get_remediation_guidance(
        &self,
        violation: &Violation,
    ) -> ComplianceCoordinationResult<RemediationGuidance> {
        self.project_ranker
            .get_remediation_guidance(violation)
            .await
            .map_err(|e| ComplianceCoordinationError::ProjectRankingError(e.to_string()))
    }

    /// Export a compliance report
    pub async fn export_report(
        &self,
        report: &ComplianceReport,
        format: ExportFormat,
        filters: ExportFilters,
    ) -> ComplianceCoordinationResult<String> {
        self.export_engine
            .export_report(report, format, filters)
            .await
            .map_err(|e| ComplianceCoordinationError::ExportError(e.to_string()))
    }

    /// Export a compliance report with audit trail
    pub async fn export_report_with_audit(
        &self,
        report: &ComplianceReport,
        format: ExportFormat,
        filters: ExportFilters,
    ) -> ComplianceCoordinationResult<String> {
        // Get audit events related to this report
        let audit_filters = AuditFilters {
            date_range: Some(DateRange {
                start: report.generated_at - chrono::Duration::hours(1),
                end: Utc::now(),
            }),
            ..Default::default()
        };

        let audit_repo = self.storage_manager.audit_event_repository();
        let audit_events = audit_repo
            .query(&audit_filters)
            .await
            .map_err(|e| ComplianceCoordinationError::StorageError(e.to_string()))?;

        self.export_engine
            .export_report_with_audit(report, format, filters, audit_events)
            .await
            .map_err(|e| ComplianceCoordinationError::ExportError(e.to_string()))
    }

    /// Log an enforcement action
    pub async fn log_enforcement_action(
        &self,
        project_id: &str,
        standard_id: &str,
        violations: Vec<Violation>,
        action: EnforcementAction,
        result: EnforcementResult,
    ) -> ComplianceCoordinationResult<String> {
        let event = EnforcementAuditEvent {
            timestamp: Utc::now(),
            user: self.current_user.clone(),
            project: project_id.to_string(),
            standard_id: standard_id.to_string(),
            violations,
            action_taken: action,
            result,
        };

        self.audit_logger
            .log_enforcement(event)
            .await
            .map_err(|e| ComplianceCoordinationError::AuditLoggingError(e.to_string()))
    }

    /// Query audit logs
    pub async fn query_audit_logs(
        &self,
        filters: &AuditFilters,
    ) -> ComplianceCoordinationResult<Vec<AuditEvent>> {
        self.audit_logger
            .query_logs(filters)
            .await
            .map_err(|e| ComplianceCoordinationError::AuditLoggingError(e.to_string()))
    }

    /// Verify audit trail integrity
    pub async fn verify_audit_integrity(&self) -> ComplianceCoordinationResult<bool> {
        self.audit_logger
            .verify_integrity()
            .await
            .map_err(|e| ComplianceCoordinationError::AuditLoggingError(e.to_string()))
    }

    /// Enforce retention policies
    pub async fn enforce_retention_policies(
        &self,
        policy: &RetentionPolicy,
    ) -> ComplianceCoordinationResult<usize> {
        self.audit_logger
            .enforce_retention_policy(policy)
            .await
            .map_err(|e| ComplianceCoordinationError::AuditLoggingError(e.to_string()))
    }

    /// Get storage statistics
    pub async fn get_storage_statistics(
        &self,
    ) -> ComplianceCoordinationResult<StorageStatistics> {
        self.storage_manager
            .get_statistics()
            .await
            .map_err(|e| ComplianceCoordinationError::StorageError(e.to_string()))
    }

    /// Verify storage integrity
    pub async fn verify_storage_integrity(&self) -> ComplianceCoordinationResult<bool> {
        self.storage_manager
            .verify_integrity()
            .await
            .map_err(|e| ComplianceCoordinationError::StorageError(e.to_string()))
    }

    /// Get the current user
    pub fn current_user(&self) -> &str {
        &self.current_user
    }

    /// Set the current user
    pub fn set_current_user(&mut self, user: String) {
        self.current_user = user;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;

    // Mock implementations for testing
    struct MockReportGenerator;

    #[async_trait]
    impl ReportGenerator for MockReportGenerator {
        async fn generate_report(
            &self,
            _violations: Vec<Violation>,
            _filters: ReportFilters,
        ) -> Result<ComplianceReport, report_generator::ReportGenerationError> {
            Ok(ComplianceReport::new("report-1".to_string(), "admin".to_string()))
        }

        fn aggregate_by_project(
            &self,
            violations: Vec<Violation>,
        ) -> std::collections::HashMap<String, Vec<Violation>> {
            let mut map = std::collections::HashMap::new();
            map.insert("default-project".to_string(), violations);
            map
        }

        fn calculate_compliance_percentage(&self, _total: usize, _possible: usize) -> f32 {
            100.0
        }

        fn group_by_standard(
            &self,
            _violations: &[Violation],
        ) -> std::collections::HashMap<String, usize> {
            std::collections::HashMap::new()
        }

        fn group_by_severity(
            &self,
            _violations: &[Violation],
        ) -> std::collections::HashMap<String, usize> {
            std::collections::HashMap::new()
        }
    }

    struct MockTrendAnalyzer;

    #[async_trait]
    impl TrendAnalyzer for MockTrendAnalyzer {
        async fn record_snapshot(
            &self,
            _snapshot: &ComplianceSnapshot,
        ) -> Result<(), trend_analyzer::TrendAnalysisError> {
            Ok(())
        }

        async fn get_trends(
            &self,
            project_id: &str,
            _start: chrono::DateTime<chrono::Utc>,
            _end: chrono::DateTime<chrono::Utc>,
            _granularity: TimeGranularity,
        ) -> Result<ComplianceTrends, trend_analyzer::TrendAnalysisError> {
            Ok(ComplianceTrends {
                project_id: project_id.to_string(),
                data_points: vec![],
                trend_direction: TrendDirection::Stable,
                improvement_rate: 0.0,
                time_granularity: TimeGranularity::Daily,
            })
        }

        async fn identify_trends(
            &self,
        ) -> Result<Vec<ProjectTrend>, trend_analyzer::TrendAnalysisError> {
            Ok(vec![])
        }

        async fn get_latest_snapshot(
            &self,
            _project_id: &str,
        ) -> Result<Option<ComplianceSnapshot>, trend_analyzer::TrendAnalysisError> {
            Ok(None)
        }

        async fn get_project_snapshots(
            &self,
            _project_id: &str,
        ) -> Result<Vec<ComplianceSnapshot>, trend_analyzer::TrendAnalysisError> {
            Ok(vec![])
        }
    }

    struct MockProjectRanker;

    #[async_trait]
    impl ProjectRanker for MockProjectRanker {
        async fn rank_projects(
            &self,
            projects: Vec<ProjectCompliance>,
            _sort_by: RankingCriteria,
        ) -> Result<Vec<RankedProject>, project_ranker::ProjectRankingError> {
            Ok(projects
                .into_iter()
                .enumerate()
                .map(|(idx, p)| RankedProject {
                    project_id: p.project_id,
                    project_name: p.project_name,
                    compliance_percentage: p.compliance_percentage,
                    violation_count: p.violation_count,
                    violations_by_severity: p.violations_by_severity,
                    last_updated: p.last_updated,
                    rank: idx + 1,
                })
                .collect())
        }

        async fn get_project_violations(
            &self,
            _project_id: &str,
            _violations: Vec<Violation>,
            _filters: ViolationFilters,
        ) -> Result<Vec<ViolationDetail>, project_ranker::ProjectRankingError> {
            Ok(vec![])
        }

        async fn get_remediation_guidance(
            &self,
            _violation: &Violation,
        ) -> Result<RemediationGuidance, project_ranker::ProjectRankingError> {
            Ok(RemediationGuidance {
                steps: vec![],
                estimated_effort: "10 minutes".to_string(),
                related_standards: vec![],
                examples: vec![],
            })
        }
    }

    struct MockExportEngine;

    #[async_trait]
    impl ExportEngine for MockExportEngine {
        async fn export_report(
            &self,
            _report: &ComplianceReport,
            _format: ExportFormat,
            _filters: ExportFilters,
        ) -> Result<String, Box<dyn std::error::Error>> {
            Ok("exported data".to_string())
        }

        async fn export_report_with_audit(
            &self,
            _report: &ComplianceReport,
            _format: ExportFormat,
            _filters: ExportFilters,
            _audit_events: Vec<AuditEvent>,
        ) -> Result<String, Box<dyn std::error::Error>> {
            Ok("exported data with audit".to_string())
        }
    }

    struct MockAuditLogger;

    #[async_trait]
    impl ComplianceAuditLogger for MockAuditLogger {
        async fn log_enforcement(
            &self,
            _event: EnforcementAuditEvent,
        ) -> Result<String, audit_logger::AuditLoggingError> {
            Ok("event-1".to_string())
        }

        async fn log_report_generation(
            &self,
            _event: ReportGenerationEvent,
        ) -> Result<String, audit_logger::AuditLoggingError> {
            Ok("event-2".to_string())
        }

        async fn query_logs(
            &self,
            _filters: &AuditFilters,
        ) -> Result<Vec<AuditEvent>, audit_logger::AuditLoggingError> {
            Ok(vec![])
        }

        async fn verify_integrity(&self) -> Result<bool, audit_logger::AuditLoggingError> {
            Ok(true)
        }

        async fn enforce_retention_policy(
            &self,
            _policy: &RetentionPolicy,
        ) -> Result<usize, audit_logger::AuditLoggingError> {
            Ok(0)
        }

        async fn get_project_logs(
            &self,
            _project_id: &str,
        ) -> Result<Vec<AuditEvent>, audit_logger::AuditLoggingError> {
            Ok(vec![])
        }

        async fn get_user_logs(
            &self,
            _user: &str,
        ) -> Result<Vec<AuditEvent>, audit_logger::AuditLoggingError> {
            Ok(vec![])
        }

        async fn get_standard_logs(
            &self,
            _standard_id: &str,
        ) -> Result<Vec<AuditEvent>, audit_logger::AuditLoggingError> {
            Ok(vec![])
        }

        async fn count_logs(
            &self,
            _filters: &AuditFilters,
        ) -> Result<usize, audit_logger::AuditLoggingError> {
            Ok(0)
        }

        async fn verify_hash_chain(&self) -> Result<bool, audit_logger::AuditLoggingError> {
            Ok(true)
        }

        async fn get_hash_chain(
            &self,
            _event_id: &str,
        ) -> Result<Vec<String>, audit_logger::AuditLoggingError> {
            Ok(vec![])
        }

        async fn archive_logs(
            &self,
            _before_date: chrono::DateTime<chrono::Utc>,
        ) -> Result<usize, audit_logger::AuditLoggingError> {
            Ok(0)
        }
    }

    struct MockStorageManager;

    #[async_trait]
    impl ComplianceStorageManager for MockStorageManager {
        async fn init(&self) -> StorageResult<()> {
            Ok(())
        }

        fn report_repository(&self) -> Box<dyn ComplianceReportRepository> {
            Box::new(InMemoryComplianceStorage::new())
        }

        fn snapshot_repository(&self) -> Box<dyn ComplianceSnapshotRepository> {
            Box::new(InMemoryComplianceStorage::new())
        }

        fn audit_event_repository(&self) -> Box<dyn AuditEventRepository> {
            Box::new(InMemoryComplianceStorage::new())
        }

        fn enforcement_audit_event_repository(
            &self,
        ) -> Box<dyn EnforcementAuditEventRepository> {
            // This would need a proper mock implementation
            unimplemented!()
        }

        fn report_generation_event_repository(
            &self,
        ) -> Box<dyn ReportGenerationEventRepository> {
            // This would need a proper mock implementation
            unimplemented!()
        }

        async fn begin_transaction(&self) -> StorageResult<Box<dyn ComplianceTransaction>> {
            unimplemented!()
        }

        async fn get_statistics(&self) -> StorageResult<StorageStatistics> {
            Ok(StorageStatistics {
                total_reports: 0,
                total_snapshots: 0,
                total_audit_events: 0,
                total_enforcement_events: 0,
                total_report_generation_events: 0,
                storage_size_bytes: None,
            })
        }

        async fn verify_integrity(&self) -> StorageResult<bool> {
            Ok(true)
        }

        async fn cleanup_old_data(&self, _retention_days: u32) -> StorageResult<CleanupResult> {
            Ok(CleanupResult {
                reports_deleted: 0,
                snapshots_deleted: 0,
                audit_events_deleted: 0,
                bytes_freed: 0,
            })
        }
    }

    #[tokio::test]
    async fn test_coordinator_creation() {
        let coordinator = ComplianceReportingCoordinator::new(
            Arc::new(MockReportGenerator),
            Arc::new(MockTrendAnalyzer),
            Arc::new(MockProjectRanker),
            Arc::new(MockExportEngine),
            Arc::new(MockAuditLogger),
            Arc::new(MockStorageManager),
            "admin".to_string(),
        );

        assert_eq!(coordinator.current_user(), "admin");
    }

    #[tokio::test]
    async fn test_coordinator_set_user() {
        let mut coordinator = ComplianceReportingCoordinator::new(
            Arc::new(MockReportGenerator),
            Arc::new(MockTrendAnalyzer),
            Arc::new(MockProjectRanker),
            Arc::new(MockExportEngine),
            Arc::new(MockAuditLogger),
            Arc::new(MockStorageManager),
            "admin".to_string(),
        );

        coordinator.set_current_user("user1".to_string());
        assert_eq!(coordinator.current_user(), "user1");
    }

    #[tokio::test]
    async fn test_coordinator_export_report() {
        let coordinator = ComplianceReportingCoordinator::new(
            Arc::new(MockReportGenerator),
            Arc::new(MockTrendAnalyzer),
            Arc::new(MockProjectRanker),
            Arc::new(MockExportEngine),
            Arc::new(MockAuditLogger),
            Arc::new(MockStorageManager),
            "admin".to_string(),
        );

        let report = ComplianceReport::new("report-1".to_string(), "admin".to_string());
        let result = coordinator
            .export_report(&report, ExportFormat::JSON, ExportFilters::default())
            .await;

        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "exported data");
    }
}
