# M4-4: Standards Compliance Reporting — Design Document

## Overview

Standards Compliance Reporting provides comprehensive visibility into standards compliance across all projects. This component generates reports, tracks trends, identifies non-compliant projects, and maintains audit trails for compliance verification and governance.

## Architecture

### Reporting Flow

```
Collect Violations → Aggregate Data → Generate Report → Export/Analyze
        ↓                  ↓                ↓                ↓
   Validation         Compliance %      Dashboard         CSV/JSON/PDF
   Enforcement        Trends            Trends            Audit Trail
   Exceptions         By Standard       By Project        Metrics
```

### Components

1. **Data Collector**: Collect violations from validation and enforcement
2. **Aggregator**: Aggregate violations by project, standard, severity
3. **Report Generator**: Generate compliance reports
4. **Trend Analyzer**: Analyze compliance trends over time
5. **Exporter**: Export reports in various formats
6. **Audit Trail Manager**: Maintain immutable audit logs

## Components and Interfaces

### Report Generation

```rust
pub trait ComplianceReporter {
    async fn generate_report(&self, filters: ReportFilters) -> Result<ComplianceReport>;
    async fn get_project_compliance(&self, project: &str) -> Result<ProjectCompliance>;
    async fn get_trends(&self, project: &str, range: DateRange) -> Result<ComplianceTrends>;
    async fn list_non_compliant_projects(&self) -> Result<Vec<ProjectCompliance>>;
    async fn export_report(&self, report: &ComplianceReport, format: ExportFormat) -> Result<String>;
}

pub struct ReportFilters {
    pub projects: Option<Vec<String>>,
    pub standards: Option<Vec<String>>,
    pub severity: Option<Severity>,
    pub date_range: Option<DateRange>,
}

pub struct ComplianceReport {
    pub id: String,
    pub generated_at: DateTime<Utc>,
    pub generated_by: String,
    pub filters: ReportFilters,
    pub summary: ComplianceSummary,
    pub projects: Vec<ProjectCompliance>,
    pub violations_by_standard: HashMap<String, ViolationStats>,
    pub violations_by_severity: HashMap<Severity, ViolationStats>,
}

pub struct ComplianceSummary {
    pub total_projects: usize,
    pub compliant_projects: usize,
    pub non_compliant_projects: usize,
    pub overall_compliance: f32,
    pub total_violations: usize,
    pub critical_violations: usize,
}

pub struct ProjectCompliance {
    pub project_id: String,
    pub compliance_percentage: f32,
    pub violation_count: usize,
    pub violations_by_severity: HashMap<Severity, usize>,
    pub violations_by_standard: HashMap<String, usize>,
    pub last_updated: DateTime<Utc>,
    pub trend: ComplianceTrend,
}

pub struct ViolationStats {
    pub count: usize,
    pub percentage: f32,
    pub projects_affected: usize,
}
```

### Trend Analysis

```rust
pub struct ComplianceTrends {
    pub project_id: String,
    pub data_points: Vec<ComplianceDataPoint>,
    pub trend_direction: TrendDirection,
    pub improvement_rate: f32,
    pub estimated_compliance_date: Option<DateTime<Utc>>,
}

pub struct ComplianceDataPoint {
    pub timestamp: DateTime<Utc>,
    pub compliance_percentage: f32,
    pub violation_count: usize,
    pub critical_violations: usize,
}

pub enum TrendDirection {
    Improving,
    Declining,
    Stable,
}

pub enum ComplianceTrend {
    Improving,
    Declining,
    Stable,
}
```

### Export Formats

```rust
pub enum ExportFormat {
    CSV,
    JSON,
    PDF,
    HTML,
}

pub struct ExportedReport {
    pub format: ExportFormat,
    pub content: Vec<u8>,
    pub filename: String,
}
```

## Data Models

### Compliance Data Storage

```rust
pub struct ComplianceRecord {
    pub id: String,
    pub project_id: String,
    pub timestamp: DateTime<Utc>,
    pub violations: Vec<ViolationRecord>,
    pub compliance_percentage: f32,
}

pub struct ViolationRecord {
    pub violation_id: String,
    pub standard_id: String,
    pub rule_id: String,
    pub severity: Severity,
    pub file: String,
    pub line: usize,
    pub status: ViolationStatus,
    pub exception_id: Option<String>,
}

pub enum ViolationStatus {
    Active,
    Resolved,
    Excepted,
    Ignored,
}
```

### Audit Trail

```rust
pub struct AuditRecord {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub event_type: AuditEventType,
    pub actor: String,
    pub project: String,
    pub details: serde_json::Value,
    pub hash: String, // For tamper detection
}

pub enum AuditEventType {
    ValidationRun,
    EnforcementAction,
    ExceptionApproved,
    ExceptionRejected,
    ReportGenerated,
    DataExported,
}
```

## Error Handling

### Report Generation Errors

- **No Data**: Report when no violations found in date range
- **Invalid Filters**: Report invalid filter combinations
- **Missing Projects**: Report when specified projects don't exist
- **Database Errors**: Report data retrieval failures

### Export Errors

- **Unsupported Format**: Report unsupported export formats
- **Large Dataset**: Handle large reports with pagination
- **Permission Denied**: Report insufficient permissions
- **File System Errors**: Report file write failures

### Trend Analysis Errors

- **Insufficient Data**: Report when insufficient historical data
- **Invalid Date Range**: Report invalid date ranges
- **Calculation Errors**: Report trend calculation failures

## Testing Strategy

### Unit Tests

- **Report Generation**: Generate reports with various filters
- **Trend Analysis**: Calculate trends from historical data
- **Project Ranking**: Rank projects by compliance
- **Export Formatting**: Export reports in various formats
- **Audit Trail**: Log and query audit events

### Integration Tests

- **End-to-End Reporting**: Generate violations → create report → export
- **Trend Tracking**: Generate violations over time → analyze trends
- **Compliance Verification**: Verify compliance calculations
- **Audit Trail Integrity**: Verify audit logs are immutable

### Property-Based Tests

- **Report Consistency**: Same data always produces same report
- **Trend Monotonicity**: Trends are consistent over time
- **Export Fidelity**: Exported data matches original
- **Audit Immutability**: Audit logs cannot be modified

---

**Last Updated**: November 19, 2025
