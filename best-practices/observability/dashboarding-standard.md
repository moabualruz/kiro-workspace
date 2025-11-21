# Standard: Dashboarding

## Description

Dashboarding visualizes system metrics and logs to provide visibility into system health and performance. Effective dashboards enable quick problem identification.

## Applicability

This standard applies to:

- All production systems
- Performance monitoring
- Business metrics
- Infrastructure monitoring
- Incident response

## Requirements

1. **Visualize Key Metrics**
   - Display important metrics
   - Use appropriate visualizations
   - Support drill-down
   - Include alerts

2. **Support Drill-Down**
   - Link to detailed views
   - Support time range selection
   - Support filtering
   - Support custom queries

3. **Include Alerts**
   - Show alert status
   - Link to alert details
   - Support alert history
   - Enable alert management

4. **Support Sharing**
   - Share dashboards
   - Support dashboard templates
   - Version dashboards
   - Support annotations

## Implementation

### Step 1: Choose Dashboarding Tool

- Grafana
- Kibana
- Datadog
- New Relic

### Step 2: Create Dashboards

Build dashboards for key metrics.

### Step 3: Configure Alerts

Add alerts to dashboards.

### Step 4: Share Dashboards

Make dashboards available to team.

## Examples

### Grafana Dashboard

```json
{
  "dashboard": {
    "title": "Application Performance",
    "panels": [
      {
        "title": "Request Rate",
        "targets": [
          {
            "expr": "rate(http_requests_total[5m])"
          }
        ]
      },
      {
        "title": "Error Rate",
        "targets": [
          {
            "expr": "rate(http_requests_total{status=~\"5..\"}[5m])"
          }
        ]
      }
    ]
  }
}
```

## Related Standards

- [Metrics Collection](./metrics-collection-standard.md)
- [Alerting](./alerting-standard.md)

## Sources

- **Pattern**: Dashboarding
- **Extracted from**: Workspace documents
- **Industry Standard**: Essential for visibility
- **References**:
  - Grafana Documentation
  - Dashboard Best Practices

## Traceability

**Source Requirements**:
- Requirement 3.2: Generalize patterns into reusable standards
- Requirement 3.3: Convert specific requirements into best practices
- Requirement 3.4: Ensure standards are measurable and actionable

**Related Acceptance Criteria**:
- 3.2.1: Patterns identified and generalized
- 3.3.1: Standards converted to best practices
- 3.4.1: Standards are traceable to source requirements
