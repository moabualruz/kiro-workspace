# Standards Exception Management — Reporting Guide

## Overview

This guide explains how to generate and interpret exception reports. Reports provide insights into exception usage patterns, helping administrators make informed decisions about standards and governance.

## Report Types

### 1. Usage Report

Shows overall exception usage patterns across the workspace.

**Via CLI**:

```bash
wst exception report usage \
  --start-date 2025-01-01 \
  --end-date 2025-01-31
```

**Via API**:

```bash
curl "http://localhost:3000/api/exceptions/reports/usage?start_date=2025-01-01&end_date=2025-01-31" \
  -H "Authorization: Bearer <admin-token>"
```

**Report Output**:

```
Exception Usage Report
Period: 2025-01-01 to 2025-01-31

Summary:
  Total Requests: 24
  Approved: 18 (75%)
  Rejected: 4 (17%)
  Pending: 2 (8%)
  Approval Rate: 75%

By Standard:
  1. naming-conventions: 8 exceptions (33%)
  2. error-handling: 5 exceptions (21%)
  3. code-complexity: 4 exceptions (17%)
  4. documentation: 3 exceptions (13%)
  5. security: 2 exceptions (8%)
  6. performance: 2 exceptions (8%)

By Developer:
  1. alice@example.com: 6 exceptions
  2. bob@example.com: 5 exceptions
  3. charlie@example.com: 4 exceptions
  4. diana@example.com: 3 exceptions
  5. eve@example.com: 2 exceptions

By Project:
  1. integrations/payment-gateway: 8 exceptions
  2. services/user-management: 5 exceptions
  3. legacy/old-api: 4 exceptions
  4. tools/cli: 3 exceptions
  5. other: 4 exceptions
```

### 2. Frequently Excepted Standards Report

Identifies standards that are frequently excepted, indicating potential policy review opportunities.

**Via CLI**:

```bash
wst exception report frequently-excepted \
  --limit 10 \
  --start-date 2025-01-01 \
  --end-date 2025-01-31
```

**Via API**:

```bash
curl "http://localhost:3000/api/exceptions/reports/frequently-excepted?limit=10&start_date=2025-01-01&end_date=2025-01-31" \
  -H "Authorization: Bearer <admin-token>"
```

**Report Output**:

```
Frequently Excepted Standards Report
Period: 2025-01-01 to 2025-01-31

Top 10 Most Frequently Excepted Standards:

1. naming-conventions
   Exception Count: 8
   Approval Rate: 87.5%
   Average Duration: 180 days
   Reason: Legacy systems and third-party integrations

2. error-handling
   Exception Count: 5
   Approval Rate: 80%
   Average Duration: 45 days
   Reason: Temporary workarounds during migrations

3. code-complexity
   Exception Count: 4
   Approval Rate: 75%
   Average Duration: 365 days
   Reason: Generated code and legacy systems

4. documentation
   Exception Count: 3
   Approval Rate: 100%
   Average Duration: 30 days
   Reason: Temporary documentation gaps

5. security
   Exception Count: 2
   Approval Rate: 100%
   Average Duration: 90 days
   Reason: Third-party library constraints
```

### 3. Approval Metrics Report

Shows approval statistics and trends.

**Via CLI**:

```bash
wst exception report metrics \
  --start-date 2025-01-01 \
  --end-date 2025-01-31
```

**Via API**:

```bash
curl "http://localhost:3000/api/exceptions/reports/metrics?start_date=2025-01-01&end_date=2025-01-31" \
  -H "Authorization: Bearer <admin-token>"
```

**Report Output**:

```
Exception Approval Metrics Report
Period: 2025-01-01 to 2025-01-31

Approval Statistics:
  Total Requests: 24
  Approved: 18
  Rejected: 4
  Pending: 2
  Approval Rate: 75%
  Rejection Rate: 17%
  Pending Rate: 8%

Approval Timeline:
  Average Time to Approval: 2.3 hours
  Median Time to Approval: 1.5 hours
  Max Time to Approval: 24 hours
  Min Time to Approval: 15 minutes

Approval by Administrator:
  admin1@example.com: 12 approvals (67%)
  admin2@example.com: 6 approvals (33%)

Rejection Reasons:
  "Can be fixed by refactoring": 2
  "Scope too broad": 1
  "Insufficient justification": 1

Modification Requests:
  Total: 3
  Resubmitted: 2
  Abandoned: 1
```

## Report Filters

All reports support filtering to focus on specific data:

### Date Range Filter

```bash
wst exception report usage \
  --start-date 2025-01-01 \
  --end-date 2025-01-31
```

**Use cases**:

- Monthly reports
- Quarterly reviews
- Year-to-date analysis
- Trend analysis

### Standard Filter

```bash
wst exception report usage \
  --standard naming-conventions
```

**Use cases**:

- Analyze specific standard usage
- Identify patterns for specific standards
- Review standards that need updating

### Project Filter

```bash
wst exception report usage \
  --project integrations/payment-gateway
```

**Use cases**:

- Analyze project-specific exceptions
- Identify problematic projects
- Track project-specific standards compliance

### Developer Filter

```bash
wst exception report usage \
  --developer alice@example.com
```

**Use cases**:

- Track individual developer patterns
- Identify developers needing guidance
- Recognize developers with good practices

### Status Filter

```bash
wst exception report usage \
  --status approved
```

**Use cases**:

- Focus on approved exceptions
- Analyze rejected requests
- Track pending requests

## Interpreting Reports

### High Approval Rate (>80%)

**Indicates**:

- Clear exception criteria
- Well-justified requests
- Good developer understanding

**Action**:

- Continue current approach
- Use as baseline for other standards

### Low Approval Rate (<50%)

**Indicates**:

- Unclear exception criteria
- Developers requesting exceptions for fixable issues
- Possible standards issues

**Action**:

- Review rejection reasons
- Provide developer guidance
- Consider updating standards

### Frequently Excepted Standards

**Indicates**:

- Standard may be too strict
- Common legitimate use cases not covered
- Possible standards design issue

**Action**:

- Review the standard definition
- Analyze exception rationales
- Consider updating the standard
- Provide guidance to developers

### Long Average Approval Time

**Indicates**:

- Administrators are busy
- Complex requests requiring discussion
- Possible process bottleneck

**Action**:

- Add more administrators
- Streamline approval process
- Provide clearer approval criteria

### High Modification Request Rate

**Indicates**:

- Developers not understanding requirements
- Requests lacking necessary detail
- Possible documentation issues

**Action**:

- Improve user documentation
- Provide examples
- Clarify exception criteria

## Report Interpretation Examples

### Example 1: Identifying Standards Issues

**Observation**: naming-conventions has 8 exceptions (33% of all exceptions) with 87.5% approval rate

**Analysis**:

- This standard is frequently excepted
- Most requests are approved (not frivolous)
- Suggests legitimate use cases not covered by standard

**Action**:

- Review the standard definition
- Analyze exception rationales
- Consider updating standard to allow legitimate cases
- Reduce future exception requests

### Example 2: Identifying Developer Patterns

**Observation**: <alice@example.com> has 6 exceptions (25% of all exceptions)

**Analysis**:

- One developer accounts for significant portion
- Could indicate:
  - Developer working on problematic code
  - Developer not understanding standards
  - Developer working on legitimate exceptions

**Action**:

- Review alice's exceptions
- Provide guidance if needed
- Recognize if working on legitimate exceptions

### Example 3: Identifying Process Issues

**Observation**: Average approval time is 24 hours, but some requests take 5+ days

**Analysis**:

- Most requests approved quickly
- Some requests stuck in queue
- Possible bottleneck or complex requests

**Action**:

- Identify which requests are delayed
- Determine if they need more discussion
- Add administrators if needed

## Exporting Reports

### Export to CSV

```bash
wst exception report usage \
  --format csv \
  --output usage-report-2025-01.csv
```

**Use cases**:

- Import into spreadsheets
- Share with stakeholders
- Archive for compliance

### Export to JSON

```bash
wst exception report usage \
  --format json \
  --output usage-report-2025-01.json
```

**Use cases**:

- Programmatic analysis
- Integration with other tools
- Data transformation

### Export to PDF

```bash
wst exception report usage \
  --format pdf \
  --output usage-report-2025-01.pdf
```

**Use cases**:

- Executive presentations
- Compliance documentation
- Formal reporting

## Scheduling Reports

### Generate Monthly Reports

```bash
wst exception report schedule \
  --frequency monthly \
  --report-type usage \
  --recipients admin@example.com,lead@example.com
```

**Use cases**:

- Regular monitoring
- Stakeholder updates
- Trend analysis

### Generate Quarterly Reviews

```bash
wst exception report schedule \
  --frequency quarterly \
  --report-type frequently-excepted \
  --recipients admin@example.com
```

**Use cases**:

- Strategic planning
- Standards review
- Policy updates

## Report Metrics Explained

### Approval Rate

**Formula**: Approved / (Approved + Rejected)

**Interpretation**:

- High rate (>80%): Clear criteria, well-justified requests
- Low rate (<50%): Unclear criteria, need for guidance
- Moderate rate (50-80%): Balanced approach

### Average Duration

**Meaning**: Average time an exception remains active

**Interpretation**:

- Short duration (<30 days): Temporary workarounds
- Medium duration (30-180 days): Planned improvements
- Long duration (>180 days): Permanent exceptions or legacy systems

### Exception Density

**Meaning**: Exceptions per developer or per project

**Interpretation**:

- High density: More exceptions needed (standards too strict or legitimate use cases)
- Low density: Fewer exceptions needed (standards appropriate)

## Best Practices for Reporting

1. **Regular Review**: Generate reports monthly or quarterly
2. **Trend Analysis**: Compare reports over time
3. **Action Items**: Use reports to identify specific actions
4. **Stakeholder Communication**: Share reports with relevant teams
5. **Documentation**: Keep records of reports for compliance
6. **Follow-up**: Track actions taken based on reports

## Troubleshooting

### Report Shows No Data

**Possible causes**:

- Date range has no exceptions
- Filters are too restrictive
- No exceptions in workspace

**Solution**:

- Expand date range
- Remove or adjust filters
- Check if exceptions exist

### Report Takes Too Long to Generate

**Possible causes**:

- Large date range
- Many exceptions in workspace
- System performance issues

**Solution**:

- Reduce date range
- Use more specific filters
- Run during off-peak hours

### Report Numbers Don't Match

**Possible causes**:

- Exceptions created/modified during report generation
- Timezone differences
- Filtering inconsistencies

**Solution**:

- Regenerate report
- Check timezone settings
- Verify filter criteria

## Related Documentation

- [User Guide](./standards-exception-user-guide.md) — For developers requesting exceptions
- [Administrator Guide](./standards-exception-admin-guide.md) — For administrators managing exceptions
- [API Reference](./api-reference.md#exceptions) — Complete API documentation
- [CLI Reference](./cli-commands.md#exception) — Complete CLI documentation

---

**Last Updated**: November 20, 2025
