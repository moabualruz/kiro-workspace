# M4: Standards Enforcement — Compliance Reporting Guide

## Overview

The Compliance Reporting feature provides comprehensive tools for tracking, analyzing, and reporting on standards enforcement across your workspace. This guide covers audit log querying, compliance metrics calculation, and report generation.

## Table of Contents

1. [Audit Log Querying](#audit-log-querying)
2. [Compliance Metrics](#compliance-metrics)
3. [Report Generation](#report-generation)
4. [Dashboards and Visualization](#dashboards-and-visualization)
5. [Compliance Trends](#compliance-trends)
6. [Export and Integration](#export-and-integration)
7. [Best Practices](#best-practices)

---

## Audit Log Querying

### Audit Log Structure

Each audit log entry contains:

```json
{
  "id": "audit-123",
  "timestamp": "2024-11-20T10:30:00Z",
  "event_type": "StandardsEnforced",
  "standard_id": "naming-conventions",
  "standard_name": "Naming Conventions",
  "violation_count": 2,
  "critical_count": 1,
  "warning_count": 1,
  "enforcement_action": "Blocked",
  "user_id": "user-123",
  "workspace_id": "workspace-1",
  "project_id": "project-1",
  "generated_file": "src/services/user.service.ts",
  "violations": [
    {
      "rule_id": "camel-case",
      "severity": "critical",
      "message": "Variables must use camelCase",
      "location": {
        "file": "src/services/user.service.ts",
        "line": 42,
        "column": 5
      },
      "remediation_suggestion": "Rename to use camelCase format"
    }
  ],
  "correlation_id": "corr-123"
}
```

### Query by Standard

Query all enforcement actions for a specific standard:

```bash
# Query by standard ID
wst standards audit query --standard naming-conventions

# Query with date range
wst standards audit query --standard naming-conventions --days 7

# Query with detailed output
wst standards audit query --standard naming-conventions --verbose

# Export results
wst standards audit query --standard naming-conventions --output naming-violations.json
```

**API Usage**:

```rust
use automation::standards::prelude::*;

let auditor = StandardsAuditor::new(config);

// Query by standard
let logs = auditor.query_by_standard(
    "naming-conventions",
    DateRange::last_7_days()
).await?;

for entry in logs {
    println!("Event: {}", entry.event_type);
    println!("Violations: {}", entry.violation_count);
    println!("Action: {}", entry.enforcement_action);
}
```

### Query by Severity

Query violations by severity level:

```bash
# Query critical violations
wst standards audit query --severity critical

# Query warnings
wst standards audit query --severity warning

# Query all violations
wst standards audit query --severity all

# Query with date range
wst standards audit query --severity critical --days 30
```

**API Usage**:

```rust
// Query by severity
let critical_logs = auditor.query_by_severity(
    ViolationSeverity::Critical,
    DateRange::last_30_days()
).await?;

println!("Critical violations: {}", critical_logs.len());

// Query warnings
let warning_logs = auditor.query_by_severity(
    ViolationSeverity::Warning,
    DateRange::last_30_days()
).await?;

println!("Warnings: {}", warning_logs.len());
```

### Query by Project

Query enforcement actions for a specific project:

```bash
# Query by project
wst standards audit query --project my-api

# Query with date range
wst standards audit query --project my-api --days 30

# Query specific standard in project
wst standards audit query --project my-api --standard naming-conventions
```

**API Usage**:

```rust
// Query by project
let project_logs = auditor.query_by_project(
    "my-api",
    DateRange::last_30_days()
).await?;

println!("Project violations: {}", project_logs.len());
```

### Query by Date Range

Query violations within a specific date range:

```bash
# Last 7 days
wst standards audit query --days 7

# Last 30 days
wst standards audit query --days 30

# Specific date range
wst standards audit query --from 2024-11-01 --to 2024-11-30

# Today only
wst standards audit query --days 1
```

**API Usage**:

```rust
// Query by date range
let logs = auditor.query_by_standard(
    "naming-conventions",
    DateRange::custom(
        DateTime::parse_from_rfc3339("2024-11-01T00:00:00Z")?,
        DateTime::parse_from_rfc3339("2024-11-30T23:59:59Z")?
    )
).await?;
```

### Advanced Queries

Combine multiple filters:

```bash
# Query critical violations in specific project for last 7 days
wst standards audit query \
  --project my-api \
  --severity critical \
  --days 7

# Query specific standard violations by user
wst standards audit query \
  --standard naming-conventions \
  --user user-123 \
  --days 30

# Query blocked generations
wst standards audit query \
  --action blocked \
  --days 7
```

---

## Compliance Metrics

### Calculate Compliance Percentage

Get overall compliance metrics:

```bash
# Get metrics for last 30 days
wst standards metrics --days 30

# Get metrics for last 90 days
wst standards metrics --days 90

# Get metrics for specific standard
wst standards metrics --standard naming-conventions --days 30
```

**Output Example**:

```
Compliance Metrics (Last 30 Days)
==================================

Overall Compliance: 94.2%
Total Enforcements: 500
Blocked: 15 (3.0%)
Warned: 14 (2.8%)
Passed: 471 (94.2%)

By Standard:
  naming-conventions: 98.5% (200 enforcements)
  formatting: 92.0% (150 enforcements)
  documentation: 88.5% (150 enforcements)

By Severity:
  Critical: 15 violations
  Warning: 29 violations
  Info: 0 violations

Trend: ↑ 2.3% improvement from previous period
```

**API Usage**:

```rust
// Get compliance metrics
let metrics = auditor.get_compliance_metrics(
    DateRange::last_30_days()
).await?;

println!("Compliance: {:.1}%", metrics.compliance_percentage);
println!("Blocked: {}", metrics.blocked_count);
println!("Warned: {}", metrics.warned_count);

// Violations by standard
for (standard, count) in &metrics.violations_by_standard {
    println!("{}: {} violations", standard, count);
}

// Violations by severity
for (severity, count) in &metrics.violations_by_severity {
    println!("{:?}: {} violations", severity, count);
}
```

### Compliance by Standard

Get compliance metrics for each standard:

```bash
# Get metrics for all standards
wst standards metrics --by-standard

# Get metrics for specific standard
wst standards metrics --standard naming-conventions

# Compare standards
wst standards metrics --compare
```

**Output Example**:

```
Compliance by Standard (Last 30 Days)
=====================================

naming-conventions:
  Compliance: 98.5%
  Enforcements: 200
  Violations: 3
  Trend: ↑ 1.2%

formatting:
  Compliance: 92.0%
  Enforcements: 150
  Violations: 12
  Trend: ↓ 0.5%

documentation:
  Compliance: 88.5%
  Enforcements: 150
  Violations: 17
  Trend: ↑ 2.1%
```

### Compliance by Project

Get compliance metrics for each project:

```bash
# Get metrics for all projects
wst standards metrics --by-project

# Get metrics for specific project
wst standards metrics --project my-api

# Compare projects
wst standards metrics --compare-projects
```

**Output Example**:

```
Compliance by Project (Last 30 Days)
====================================

my-api:
  Compliance: 96.0%
  Enforcements: 250
  Violations: 10
  Trend: ↑ 1.5%

my-web:
  Compliance: 92.0%
  Enforcements: 150
  Violations: 12
  Trend: ↓ 0.3%

my-mobile:
  Compliance: 90.5%
  Enforcements: 100
  Violations: 9
  Trend: ↑ 2.0%
```

---

## Report Generation

### Generate Compliance Report

Generate comprehensive compliance reports:

```bash
# Generate HTML report
wst standards report generate --format html --output compliance-report.html

# Generate PDF report
wst standards report generate --format pdf --output compliance-report.pdf

# Generate JSON report
wst standards report generate --format json --output compliance-report.json

# Generate with specific date range
wst standards report generate --from 2024-11-01 --to 2024-11-30 --output report.html
```

### Report Contents

A comprehensive compliance report includes:

1. **Executive Summary**
   - Overall compliance percentage
   - Trend analysis
   - Key metrics

2. **Detailed Metrics**
   - Compliance by standard
   - Compliance by project
   - Compliance by severity

3. **Violation Analysis**
   - Top violations
   - Violation trends
   - Most common issues

4. **Recommendations**
   - Standards to focus on
   - Improvement opportunities
   - Best practices

5. **Audit Trail**
   - Recent enforcement actions
   - Blocked generations
   - Auto-fixed violations

### Custom Reports

Generate custom reports with specific filters:

```bash
# Report for specific project
wst standards report generate \
  --project my-api \
  --output my-api-report.html

# Report for specific standard
wst standards report generate \
  --standard naming-conventions \
  --output naming-report.html

# Report for specific severity
wst standards report generate \
  --severity critical \
  --output critical-violations.html

# Combined filters
wst standards report generate \
  --project my-api \
  --standard naming-conventions \
  --days 30 \
  --output detailed-report.html
```

**API Usage**:

```rust
// Generate report
let report = auditor.generate_report(
    ReportConfig {
        format: ReportFormat::Html,
        date_range: DateRange::last_30_days(),
        include_metrics: true,
        include_trends: true,
        include_recommendations: true,
    }
).await?;

// Save report
std::fs::write("compliance-report.html", report)?;
```

### Scheduled Reports

Set up automated report generation:

```bash
# Schedule daily report
wst standards report schedule \
  --frequency daily \
  --time 09:00 \
  --format html \
  --output reports/daily-{date}.html

# Schedule weekly report
wst standards report schedule \
  --frequency weekly \
  --day monday \
  --time 09:00 \
  --format html \
  --output reports/weekly-{date}.html

# Schedule monthly report
wst standards report schedule \
  --frequency monthly \
  --day 1 \
  --time 09:00 \
  --format html \
  --output reports/monthly-{date}.html
```

---

## Dashboards and Visualization

### Real-Time Dashboard

View real-time compliance metrics:

```bash
# Start dashboard
wst standards dashboard

# Dashboard with specific project
wst standards dashboard --project my-api

# Dashboard with specific standard
wst standards dashboard --standard naming-conventions
```

**Dashboard Displays**:

- Overall compliance percentage (gauge)
- Violations over time (line chart)
- Violations by standard (bar chart)
- Violations by severity (pie chart)
- Recent violations (table)
- Compliance trend (sparkline)

### Grafana Integration

Export metrics for Grafana visualization:

```bash
# Export Prometheus metrics
wst standards metrics export --format prometheus --output metrics.txt

# Export to Grafana
wst standards metrics export --format grafana --url http://grafana:3000
```

**Prometheus Metrics**:

```
# HELP standards_compliance_percentage Overall compliance percentage
# TYPE standards_compliance_percentage gauge
standards_compliance_percentage{project="my-api"} 96.0

# HELP standards_violations_total Total violations
# TYPE standards_violations_total counter
standards_violations_total{standard="naming-conventions",severity="critical"} 3

# HELP standards_blocked_generations_total Total blocked generations
# TYPE standards_blocked_generations_total counter
standards_blocked_generations_total{project="my-api"} 10
```

---

## Compliance Trends

### Analyze Compliance Trends

Track compliance improvements over time:

```bash
# Get trend analysis
wst standards trends --days 90

# Get trend for specific standard
wst standards trends --standard naming-conventions --days 90

# Get trend for specific project
wst standards trends --project my-api --days 90

# Compare trends
wst standards trends --compare --days 90
```

**Output Example**:

```
Compliance Trends (Last 90 Days)
================================

Overall Trend: ↑ 3.2% improvement

Week 1 (Nov 1-7):   91.0%
Week 2 (Nov 8-14):  91.5%
Week 3 (Nov 15-21): 92.1%
Week 4 (Nov 22-28): 94.2%

Trend Analysis:
  - Consistent improvement week over week
  - Naming conventions compliance improved 5.2%
  - Documentation compliance improved 2.1%
  - Formatting compliance stable at 92%

Recommendations:
  - Continue focus on naming conventions
  - Increase documentation standards enforcement
  - Maintain current formatting standards
```

### Identify Problem Areas

Find standards with declining compliance:

```bash
# Find declining standards
wst standards trends --declining

# Find improving standards
wst standards trends --improving

# Find stagnant standards
wst standards trends --stagnant
```

**Output Example**:

```
Declining Standards:
  - formatting: 94.0% → 92.0% (↓ 2.0%)

Improving Standards:
  - naming-conventions: 96.0% → 98.5% (↑ 2.5%)
  - documentation: 86.0% → 88.5% (↑ 2.5%)

Stagnant Standards:
  - architecture: 95.0% → 95.0% (→ 0.0%)
```

---

## Export and Integration

### Export Audit Logs

Export audit logs in various formats:

```bash
# Export to JSON
wst standards audit export --format json --output audit-logs.json

# Export to CSV
wst standards audit export --format csv --output audit-logs.csv

# Export to Excel
wst standards audit export --format xlsx --output audit-logs.xlsx

# Export with filters
wst standards audit export \
  --format json \
  --standard naming-conventions \
  --days 30 \
  --output naming-violations.json
```

### Export Metrics

Export compliance metrics:

```bash
# Export metrics to JSON
wst standards metrics export --format json --output metrics.json

# Export metrics to CSV
wst standards metrics export --format csv --output metrics.csv

# Export Prometheus metrics
wst standards metrics export --format prometheus --output metrics.txt
```

### Integration with External Systems

#### Slack Integration

Send compliance reports to Slack:

```bash
# Configure Slack webhook
wst standards config set slack-webhook https://hooks.slack.com/services/...

# Send daily report to Slack
wst standards report send-slack --frequency daily --time 09:00

# Send alert on compliance drop
wst standards alerts create \
  --type compliance-drop \
  --threshold 5 \
  --action slack
```

#### Email Integration

Send compliance reports via email:

```bash
# Configure email
wst standards config set email-recipients admin@example.com,team@example.com

# Send daily report
wst standards report send-email --frequency daily --time 09:00

# Send alert on critical violations
wst standards alerts create \
  --type critical-violations \
  --action email
```

#### GitHub Integration

Post compliance status to GitHub:

```bash
# Configure GitHub
wst standards config set github-token ghp_...

# Post compliance status to PR
wst standards report post-github --pr-number 123

# Post compliance status to commit
wst standards report post-github --commit abc123
```

#### Jira Integration

Create Jira issues for violations:

```bash
# Configure Jira
wst standards config set jira-url https://jira.example.com
wst standards config set jira-token ...

# Create issues for critical violations
wst standards jira create-issues --severity critical

# Create issues for specific standard
wst standards jira create-issues --standard naming-conventions
```

---

## Best Practices

### 1. Regular Monitoring

- Review compliance metrics weekly
- Monitor trends for declining standards
- Set up alerts for critical violations
- Track compliance improvements

### 2. Actionable Insights

- Focus on top violations
- Identify root causes
- Implement targeted improvements
- Track improvement progress

### 3. Team Communication

- Share compliance reports with team
- Celebrate improvements
- Discuss declining standards
- Set compliance goals

### 4. Continuous Improvement

- Adjust standards based on feedback
- Gradually increase strictness
- Remove unnecessary standards
- Add new standards as needed

### 5. Compliance Goals

Set and track compliance goals:

```bash
# Set compliance goal
wst standards goals set --target 95 --standard naming-conventions

# Set project goal
wst standards goals set --target 90 --project my-api

# Track progress
wst standards goals status
```

### 6. Audit Trail Maintenance

- Archive old audit logs regularly
- Verify audit log integrity
- Maintain audit log backups
- Review audit logs for anomalies

```bash
# Archive old logs
find .kiro/audit-logs -mtime +90 -exec gzip {} \;

# Verify integrity
wst standards audit verify

# Backup audit logs
cp -r .kiro/audit-logs .kiro/audit-logs.backup
```

### 7. Performance Optimization

- Optimize queries with date ranges
- Archive old audit logs
- Use caching for frequent queries
- Monitor query performance

```bash
# Monitor query performance
wst standards audit query --standard naming-conventions --profile

# Optimize slow queries
wst standards audit optimize
```

---

## Example Compliance Report

### HTML Report Structure

```html
<!DOCTYPE html>
<html>
<head>
    <title>Standards Compliance Report</title>
    <style>/* Styling */</style>
</head>
<body>
    <h1>Standards Compliance Report</h1>
    <p>Generated: 2024-11-20</p>
    <p>Period: Last 30 Days</p>

    <h2>Executive Summary</h2>
    <p>Overall Compliance: 94.2%</p>
    <p>Trend: ↑ 2.3% improvement</p>

    <h2>Compliance by Standard</h2>
    <table>
        <tr>
            <th>Standard</th>
            <th>Compliance</th>
            <th>Violations</th>
            <th>Trend</th>
        </tr>
        <tr>
            <td>naming-conventions</td>
            <td>98.5%</td>
            <td>3</td>
            <td>↑ 1.2%</td>
        </tr>
        <!-- More rows -->
    </table>

    <h2>Compliance by Project</h2>
    <table>
        <tr>
            <th>Project</th>
            <th>Compliance</th>
            <th>Violations</th>
            <th>Trend</th>
        </tr>
        <tr>
            <td>my-api</td>
            <td>96.0%</td>
            <td>10</td>
            <td>↑ 1.5%</td>
        </tr>
        <!-- More rows -->
    </table>

    <h2>Recommendations</h2>
    <ul>
        <li>Continue focus on naming conventions</li>
        <li>Improve documentation standards</li>
        <li>Maintain current formatting standards</li>
    </ul>
</body>
</html>
```

---

## Summary

The Compliance Reporting feature provides:

- **Audit Log Querying**: Query violations by standard, severity, project, or date
- **Compliance Metrics**: Track overall compliance and compliance by standard/project
- **Report Generation**: Generate comprehensive compliance reports
- **Dashboards**: Real-time visualization of compliance metrics
- **Trend Analysis**: Track compliance improvements over time
- **Export and Integration**: Export metrics and integrate with external systems

Use these tools to maintain high code quality and track compliance improvements over time.
