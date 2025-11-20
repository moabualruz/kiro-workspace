//! Compliance Reporting System
//!
//! This module provides data models and interfaces for generating compliance reports,
//! tracking compliance trends, ranking projects, exporting compliance data, and maintaining
//! audit trails for standards compliance verification.

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Severity level for violations
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum Severity {
    /// Critical - must be fixed immediately
    Critical,
    /// High - should be fixed soon
    High,
    /// Medium - should be addressed
    Medium,
    /// Low - nice to have
    Low,
    /// Info - informational only
    Info,
}

impl Severity {
    /// Get numeric value for ordering
    pub fn level(&self) -> u8 {
        match self {
            Severity::Critical => 5,
            Severity::High => 4,
            Severity::Medium => 3,
            Severity::Low => 2,
            Severity::Info => 1,
        }
    }
}

impl PartialOrd for Severity {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Severity {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.level().cmp(&other.level())
    }
}

/// Remediation status for a violation
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum RemediationStatusType {
    /// Violation has been resolved
    Resolved,
    /// Violation is pending remediation
    Pending,
    /// Violation is blocked from remediation
    Blocked,
}

/// Code location information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeLocation {
    /// File path
    pub file: String,
    /// Line number (optional)
    pub line: Option<usize>,
    /// Column number (optional)
    pub column: Option<usize>,
}

/// A single violation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Violation {
    /// Unique violation ID
    pub id: String,
    /// Standard ID that was violated
    pub standard_id: String,
    /// Rule ID within the standard
    pub rule_id: String,
    /// Severity of the violation
    pub severity: Severity,
    /// Location of the violation
    pub location: CodeLocation,
    /// Human-readable message
    pub message: String,
    /// Suggested fix (optional)
    pub suggestion: Option<String>,
}

/// Remediation status for violations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemediationStatus {
    /// Number of resolved violations
    pub resolved: usize,
    /// Number of pending violations
    pub pending: usize,
    /// Number of blocked violations
    pub blocked: usize,
}

impl RemediationStatus {
    /// Create a new empty remediation status
    pub fn new() -> Self {
        RemediationStatus {
            resolved: 0,
            pending: 0,
            blocked: 0,
        }
    }

    /// Get total count
    pub fn total(&self) -> usize {
        self.resolved + self.pending + self.blocked
    }
}

impl Default for RemediationStatus {
    fn default() -> Self {
        Self::new()
    }
}

/// Compliance status for a single project
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectCompliance {
    /// Project ID
    pub project_id: String,
    /// Project name
    pub project_name: String,
    /// Compliance percentage (0-100)
    pub compliance_percentage: f32,
    /// Total violation count
    pub violation_count: usize,
    /// Violations grouped by severity
    pub violations_by_severity: HashMap<String, usize>,
    /// Violations grouped by standard
    pub violations_by_standard: HashMap<String, usize>,
    /// Remediation status
    pub remediation_status: RemediationStatus,
    /// Last time this project was updated
    pub last_updated: DateTime<Utc>,
}

/// Summary of remediation across all projects
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemediationSummary {
    /// Total resolved violations
    pub total_resolved: usize,
    /// Total pending violations
    pub total_pending: usize,
    /// Total blocked violations
    pub total_blocked: usize,
}

impl RemediationSummary {
    /// Create a new empty remediation summary
    pub fn new() -> Self {
        RemediationSummary {
            total_resolved: 0,
            total_pending: 0,
            total_blocked: 0,
        }
    }

    /// Get total count
    pub fn total(&self) -> usize {
        self.total_resolved + self.total_pending + self.total_blocked
    }
}

impl Default for RemediationSummary {
    fn default() -> Self {
        Self::new()
    }
}

/// A comprehensive compliance report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceReport {
    /// Unique report ID
    pub id: String,
    /// When the report was generated
    pub generated_at: DateTime<Utc>,
    /// User who generated the report
    pub generated_by: String,
    /// Compliance status per project
    pub projects: Vec<ProjectCompliance>,
    /// Violations grouped by standard
    pub violations_by_standard: HashMap<String, usize>,
    /// Violations grouped by severity
    pub violations_by_severity: HashMap<String, usize>,
    /// Overall compliance percentage
    pub overall_compliance: f32,
    /// Remediation summary
    pub remediation_summary: RemediationSummary,
}

impl ComplianceReport {
    /// Create a new compliance report
    pub fn new(id: String, generated_by: String) -> Self {
        ComplianceReport {
            id,
            generated_at: Utc::now(),
            generated_by,
            projects: Vec::new(),
            violations_by_standard: HashMap::new(),
            violations_by_severity: HashMap::new(),
            overall_compliance: 100.0,
            remediation_summary: RemediationSummary::new(),
        }
    }

    /// Get total violation count
    pub fn total_violations(&self) -> usize {
        self.projects.iter().map(|p| p.violation_count).sum()
    }
}

/// Filters for report generation
#[derive(Debug, Clone, Default)]
pub struct ReportFilters {
    /// Filter by project IDs
    pub projects: Option<Vec<String>>,
    /// Filter by standard IDs
    pub standards: Option<Vec<String>>,
    /// Filter by date range
    pub date_range: Option<DateRange>,
}

/// Date range for filtering
#[derive(Debug, Clone)]
pub struct DateRange {
    /// Start date (inclusive)
    pub start: DateTime<Utc>,
    /// End date (inclusive)
    pub end: DateTime<Utc>,
}

impl DateRange {
    /// Create a new date range
    pub fn new(start: DateTime<Utc>, end: DateTime<Utc>) -> Self {
        DateRange { start, end }
    }

    /// Check if a datetime is within the range
    pub fn contains(&self, dt: DateTime<Utc>) -> bool {
        dt >= self.start && dt <= self.end
    }
}

/// A snapshot of compliance at a point in time
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceSnapshot {
    /// Unique snapshot ID
    pub id: String,
    /// When the snapshot was taken
    pub timestamp: DateTime<Utc>,
    /// Project ID
    pub project_id: String,
    /// Compliance percentage at this time
    pub compliance_percentage: f32,
    /// Violation count at this time
    pub violation_count: usize,
    /// Violations grouped by severity
    pub violations_by_severity: HashMap<String, usize>,
}

impl ComplianceSnapshot {
    /// Create a new compliance snapshot
    pub fn new(project_id: String) -> Self {
        ComplianceSnapshot {
            id: uuid::Uuid::new_v4().to_string(),
            timestamp: Utc::now(),
            project_id,
            compliance_percentage: 100.0,
            violation_count: 0,
            violations_by_severity: HashMap::new(),
        }
    }
}

/// Trend direction for compliance
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum TrendDirection {
    /// Compliance is improving
    Improving,
    /// Compliance is declining
    Declining,
    /// Compliance is stable
    Stable,
}

/// Time granularity for trend analysis
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum TimeGranularity {
    /// Daily granularity
    Daily,
    /// Weekly granularity
    Weekly,
    /// Monthly granularity
    Monthly,
}

impl TimeGranularity {
    /// Get the duration for this granularity
    pub fn duration(&self) -> Duration {
        match self {
            TimeGranularity::Daily => Duration::days(1),
            TimeGranularity::Weekly => Duration::weeks(1),
            TimeGranularity::Monthly => Duration::days(30),
        }
    }
}

/// A single data point in a compliance trend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceDataPoint {
    /// Timestamp of this data point
    pub timestamp: DateTime<Utc>,
    /// Compliance percentage at this time
    pub compliance_percentage: f32,
    /// Violation count at this time
    pub violation_count: usize,
    /// Number of new violations since last point
    pub new_violations: usize,
    /// Number of resolved violations since last point
    pub resolved_violations: usize,
}

/// Compliance trends for a project
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceTrends {
    /// Project ID
    pub project_id: String,
    /// Data points in the trend
    pub data_points: Vec<ComplianceDataPoint>,
    /// Overall trend direction
    pub trend_direction: TrendDirection,
    /// Improvement rate (percentage points per day)
    pub improvement_rate: f32,
    /// Time granularity of the data
    pub time_granularity: TimeGranularity,
}

/// Trend for a single project
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectTrend {
    /// Project ID
    pub project_id: String,
    /// Trend direction
    pub direction: TrendDirection,
    /// Improvement rate
    pub improvement_rate: f32,
    /// Recent change in compliance percentage
    pub recent_change: f32,
}

/// A project ranked by compliance
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RankedProject {
    /// Project ID
    pub project_id: String,
    /// Project name
    pub project_name: String,
    /// Compliance percentage
    pub compliance_percentage: f32,
    /// Total violation count
    pub violation_count: usize,
    /// Violations grouped by severity
    pub violations_by_severity: HashMap<String, usize>,
    /// Last time this project was updated
    pub last_updated: DateTime<Utc>,
    /// Rank (1 = best compliance)
    pub rank: usize,
}

/// Criteria for ranking projects
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RankingCriteria {
    /// Rank by violation count (ascending)
    ViolationCount,
    /// Rank by severity (highest severity first)
    Severity,
    /// Rank by compliance percentage (descending)
    CompliancePercentage,
    /// Rank by last updated (most recent first)
    LastUpdated,
}

/// Filters for violation queries
#[derive(Debug, Clone, Default)]
pub struct ViolationFilters {
    /// Filter by standard IDs
    pub standards: Option<Vec<String>>,
    /// Filter by severity levels
    pub severities: Option<Vec<Severity>>,
    /// Filter by violation types
    pub violation_types: Option<Vec<String>>,
}

/// Detailed violation information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ViolationDetail {
    /// Violation ID
    pub violation_id: String,
    /// Standard ID
    pub standard_id: String,
    /// Rule ID
    pub rule_id: String,
    /// Severity
    pub severity: Severity,
    /// Location
    pub location: CodeLocation,
    /// Message
    pub message: String,
    /// Suggestion
    pub suggestion: Option<String>,
    /// Remediation status
    pub remediation_status: RemediationStatusType,
}

/// Remediation guidance for a violation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemediationGuidance {
    /// Steps to fix the violation
    pub steps: Vec<String>,
    /// Estimated effort (e.g., "15 minutes")
    pub estimated_effort: String,
    /// Related standards
    pub related_standards: Vec<String>,
    /// Code examples
    pub examples: Vec<String>,
}

/// Filters for export operations
#[derive(Debug, Clone, Default)]
pub struct ExportFilters {
    /// Filter by date range
    pub date_range: Option<DateRange>,
    /// Filter by project IDs
    pub projects: Option<Vec<String>>,
    /// Filter by standard IDs
    pub standards: Option<Vec<String>>,
}

/// Export format
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    /// CSV format
    CSV,
    /// JSON format
    JSON,
    /// PDF format
    PDF,
}

/// Metadata for an export
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportMetadata {
    /// When the export was created
    pub timestamp: DateTime<Utc>,
    /// User who created the export
    pub generated_by: String,
    /// Standards version
    pub standards_version: String,
    /// Export format
    pub format: String,
    /// Filters applied
    pub filters_applied: String,
}

/// Enforcement action type
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum EnforcementAction {
    /// Enforcement was blocked
    Blocked,
    /// Enforcement was allowed
    Allowed,
    /// Enforcement was allowed with warning
    AllowedWithWarning,
}

/// Result of enforcement
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum EnforcementResult {
    /// Enforcement succeeded
    Success,
    /// Enforcement failed
    Failed,
}

/// Audit event for enforcement action
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnforcementAuditEvent {
    /// When the enforcement occurred
    pub timestamp: DateTime<Utc>,
    /// User who triggered enforcement
    pub user: String,
    /// Project ID
    pub project: String,
    /// Standard ID
    pub standard_id: String,
    /// Violations found
    pub violations: Vec<Violation>,
    /// Action taken
    pub action_taken: EnforcementAction,
    /// Result of enforcement
    pub result: EnforcementResult,
}

/// Audit event for report generation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportGenerationEvent {
    /// When the report was generated
    pub timestamp: DateTime<Utc>,
    /// User who generated the report
    pub user: String,
    /// Report ID
    pub report_id: String,
    /// Filters used
    pub filters: String,
    /// Number of projects included
    pub projects_included: usize,
    /// Number of violations found
    pub violations_found: usize,
}

/// Filters for audit log queries
#[derive(Debug, Clone, Default)]
pub struct AuditFilters {
    /// Filter by date range
    pub date_range: Option<DateRange>,
    /// Filter by users
    pub users: Option<Vec<String>>,
    /// Filter by projects
    pub projects: Option<Vec<String>>,
    /// Filter by standards
    pub standards: Option<Vec<String>>,
    /// Filter by action types
    pub action_types: Option<Vec<String>>,
}

/// An audit event with hash chain for immutability
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEvent {
    /// Unique event ID
    pub id: String,
    /// When the event occurred
    pub timestamp: DateTime<Utc>,
    /// User who triggered the event
    pub user: String,
    /// Type of action
    pub action: String,
    /// Event details (JSON)
    pub details: serde_json::Value,
    /// SHA256 hash of this event
    pub hash: String,
    /// Hash of previous event (for chain)
    pub previous_hash: Option<String>,
}

impl AuditEvent {
    /// Create a new audit event
    pub fn new(user: String, action: String, details: serde_json::Value) -> Self {
        AuditEvent {
            id: uuid::Uuid::new_v4().to_string(),
            timestamp: Utc::now(),
            user,
            action,
            details,
            hash: String::new(),
            previous_hash: None,
        }
    }

    /// Calculate the hash for this event
    pub fn calculate_hash(&mut self) {
        use sha2::{Digest, Sha256};

        let mut hasher = Sha256::new();
        hasher.update(self.id.as_bytes());
        hasher.update(self.timestamp.to_rfc3339().as_bytes());
        hasher.update(self.user.as_bytes());
        hasher.update(self.action.as_bytes());
        hasher.update(self.details.to_string().as_bytes());

        if let Some(ref prev_hash) = self.previous_hash {
            hasher.update(prev_hash.as_bytes());
        }

        self.hash = format!("{:x}", hasher.finalize());
    }
}

/// Retention policy for audit logs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetentionPolicy {
    /// How long to keep logs (in days)
    pub retention_days: u32,
    /// Whether to archive old logs
    pub archive_enabled: bool,
    /// Archive location (optional)
    pub archive_location: Option<String>,
}

impl RetentionPolicy {
    /// Create a new retention policy
    pub fn new(retention_days: u32) -> Self {
        RetentionPolicy {
            retention_days,
            archive_enabled: false,
            archive_location: None,
        }
    }

    /// Check if an event should be archived
    pub fn should_archive(&self, event_timestamp: DateTime<Utc>) -> bool {
        if !self.archive_enabled {
            return false;
        }

        let cutoff = Utc::now() - Duration::days(self.retention_days as i64);
        event_timestamp < cutoff
    }

    /// Check if an event should be deleted
    pub fn should_delete(&self, event_timestamp: DateTime<Utc>) -> bool {
        let cutoff = Utc::now() - Duration::days(self.retention_days as i64);
        event_timestamp < cutoff
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn test_compliance_report_creation() {
        let report = ComplianceReport::new("report-1".to_string(), "admin".to_string());
        assert_eq!(report.id, "report-1");
        assert_eq!(report.generated_by, "admin");
        assert_eq!(report.total_violations(), 0);
        assert_eq!(report.overall_compliance, 100.0);
    }

    #[test]
    fn test_compliance_snapshot_creation() {
        let snapshot = ComplianceSnapshot::new("project-1".to_string());
        assert_eq!(snapshot.project_id, "project-1");
        assert_eq!(snapshot.compliance_percentage, 100.0);
        assert_eq!(snapshot.violation_count, 0);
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
    fn test_severity_ordering() {
        assert!(Severity::Critical > Severity::High);
        assert!(Severity::High > Severity::Medium);
        assert!(Severity::Medium > Severity::Low);
        assert!(Severity::Low > Severity::Info);
    }

    #[test]
    fn test_time_granularity_duration() {
        assert_eq!(TimeGranularity::Daily.duration(), Duration::days(1));
        assert_eq!(TimeGranularity::Weekly.duration(), Duration::weeks(1));
        assert_eq!(TimeGranularity::Monthly.duration(), Duration::days(30));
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
        assert_eq!(event.hash.len(), 64); // SHA256 hex is 64 chars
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
}
