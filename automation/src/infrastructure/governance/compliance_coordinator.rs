//! Compliance Reporting Coordinator
//!
//! This module coordinates all compliance reporting components (Report Generator, Trend Analyzer,
//! Project Ranker, Export Engine, and Audit Logger) and integrates them with the Standards
//! Validator and Enforcer.

use crate::infrastructure::governance::compliance_reporting::*;
use crate::infrastructure::governance::compliance_storage::*;
use crate::infrastructure::governance::{
    ReportGenerator, TrendAnalyzer, ProjectRanker, ExportEngine, ComplianceAuditLogger,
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

