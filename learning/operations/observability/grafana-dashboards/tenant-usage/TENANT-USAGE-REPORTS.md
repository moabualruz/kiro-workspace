# Tenant Usage Report Generation

This document provides guidance on generating comprehensive tenant usage reports for billing, analytics, and compliance purposes.

## Report Types

### 1. Daily Usage Report

**Purpose**: Track daily usage metrics for each tenant

**Metrics Included**:

- API requests (count, rate, latency p95/p99)
- Storage usage (current, growth)
- Active users
- Cost breakdown by category
- Quota utilization percentages

**Generation Frequency**: Daily at 00:00 UTC

**Query Template**:

```promql
# Daily API requests
sum(increase(tenant_api_requests_total{tenant_id=~"$tenant_id"}[1d])) by (tenant_id)

# Daily storage average
avg_over_time(sum(tenant_storage_bytes{tenant_id=~"$tenant_id"}) by (tenant_id)[1d:1h])

# Daily cost
sum(increase(tenant_cost_total{tenant_id=~"$tenant_id"}[1d])) by (tenant_id)

# Daily active users (peak)
max_over_time(sum(tenant_active_users{tenant_id=~"$tenant_id"}) by (tenant_id)[1d:1h])
```

### 2. Weekly Usage Report

**Purpose**: Provide weekly summaries for trend analysis

**Metrics Included**:

- Weekly API requests and trends
- Weekly storage growth
- Weekly cost and category breakdown
- User growth
- Quota utilization trends
- Top operations/endpoints
- Performance metrics (latency, error rates)

**Generation Frequency**: Weekly on Monday at 08:00 UTC

**Query Template**:

```promql
# Weekly API requests
sum(increase(tenant_api_requests_total{tenant_id=~"$tenant_id"}[7d])) by (tenant_id)

# Weekly cost by category
sum(increase(tenant_cost_by_category{tenant_id=~"$tenant_id"}[7d])) by (tenant_id, category)

# Week-over-week growth
(sum(increase(tenant_api_requests_total{tenant_id=~"$tenant_id"}[7d])) by (tenant_id) - 
 sum(increase(tenant_api_requests_total{tenant_id=~"$tenant_id"}[7d] offset 7d)) by (tenant_id)) / 
sum(increase(tenant_api_requests_total{tenant_id=~"$tenant_id"}[7d] offset 7d)) by (tenant_id) * 100
```

### 3. Monthly Billing Report

**Purpose**: Generate invoices and billing statements

**Metrics Included**:

- Total monthly cost
- Cost breakdown by category (compute, storage, network, database)
- Cost per service/module
- Quota utilization (peak and average)
- Overage charges
- Discount/credit adjustments
- Invoice line items

**Generation Frequency**: Monthly on the 1st at 00:00 UTC

**Query Template**:

```promql
# Monthly cost
sum(increase(tenant_cost_total{tenant_id=~"$tenant_id"}[30d])) by (tenant_id)

# Monthly cost by category
sum(increase(tenant_cost_by_category{tenant_id=~"$tenant_id"}[30d])) by (tenant_id, category)

# Peak quota utilization
max_over_time(
  (sum(tenant_api_requests_total{tenant_id=~"$tenant_id"}) by (tenant_id) / 
   on(tenant_id) group_left() 
   sum(tenant_quota_api_requests{tenant_id=~"$tenant_id"}) by (tenant_id)) * 100
  [30d:1h]
)
```

### 4. Anomaly Report

**Purpose**: Identify unusual usage patterns and potential issues

**Metrics Included**:

- Anomaly scores and trends
- Spike detection (API requests, storage, cost)
- Deviation from baseline
- Affected tenants
- Recommended actions

**Generation Frequency**: Daily at 06:00 UTC

**Query Template**:

```promql
# Tenants with high anomaly scores
sum(tenant_anomaly_score{tenant_id=~"$tenant_id"}) by (tenant_id) > 70

# API request spikes
(sum(rate(tenant_api_requests_total{tenant_id=~"$tenant_id"}[5m])) by (tenant_id) / 
 avg_over_time((sum(rate(tenant_api_requests_total{tenant_id=~"$tenant_id"}[5m])) by (tenant_id))[7d:5m])) > 2

# Cost spikes
(sum(rate(tenant_cost_total{tenant_id=~"$tenant_id"}[1h])) by (tenant_id) / 
 avg_over_time((sum(rate(tenant_cost_total{tenant_id=~"$tenant_id"}[1h])) by (tenant_id))[7d:1h])) > 2
```

### 5. Quota Compliance Report

**Purpose**: Monitor quota adherence and identify violations

**Metrics Included**:

- Quota utilization by type (API, storage, users, cost)
- Tenants exceeding quotas
- Projected quota violations
- Recommended quota adjustments
- Overage charges

**Generation Frequency**: Daily at 12:00 UTC

**Query Template**:

```promql
# Quota utilization
(sum(tenant_api_requests_total{tenant_id=~"$tenant_id"}) by (tenant_id) / 
 on(tenant_id) group_left() 
 sum(tenant_quota_api_requests{tenant_id=~"$tenant_id"}) by (tenant_id)) * 100

# Tenants exceeding quota
sum(tenant_api_requests_total{tenant_id=~"$tenant_id"}) by (tenant_id) > 
on(tenant_id) group_left() 
sum(tenant_quota_api_requests{tenant_id=~"$tenant_id"}) by (tenant_id)

# Days until quota exceeded
(sum(tenant_quota_storage_bytes{tenant_id=~"$tenant_id"}) by (tenant_id) - 
 sum(tenant_storage_bytes{tenant_id=~"$tenant_id"}) by (tenant_id)) / 
(sum(rate(tenant_storage_bytes{tenant_id=~"$tenant_id"}[1h])) by (tenant_id) * 24)
```

### 6. Performance Report

**Purpose**: Track API performance and reliability

**Metrics Included**:

- API latency (p50, p95, p99)
- Error rates
- Request success rate
- Availability/uptime
- Slowest endpoints
- Most used endpoints

**Generation Frequency**: Weekly on Friday at 17:00 UTC

**Query Template**:

```promql
# API latency percentiles
histogram_quantile(0.95, 
  sum(rate(tenant_api_latency_seconds_bucket{tenant_id=~"$tenant_id"}[5m])) by (le, tenant_id)
) * 1000

# Error rate
sum(rate(tenant_api_errors_total{tenant_id=~"$tenant_id"}[5m])) by (tenant_id) / 
sum(rate(tenant_api_requests_total{tenant_id=~"$tenant_id"}[5m])) by (tenant_id) * 100
```

## Report Generation Implementation

### Using Prometheus HTTP API

```bash
#!/bin/bash

# Generate daily usage report
TENANT_ID="tenant-123"
DATE=$(date +%Y-%m-%d)
REPORT_FILE="reports/daily-${TENANT_ID}-${DATE}.json"

# Query Prometheus
curl -s "http://prometheus:9090/api/v1/query" \
  --data-urlencode 'query=sum(increase(tenant_api_requests_total{tenant_id="'$TENANT_ID'"}[1d])) by (tenant_id)' \
  > $REPORT_FILE

echo "Report generated: $REPORT_FILE"
```

### Using Grafana API

```bash
#!/bin/bash

# Export dashboard as PDF
DASHBOARD_UID="tenant-overview"
TENANT_ID="tenant-123"
DATE=$(date +%Y-%m-%d)

curl -s "http://grafana:3000/api/dashboards/uid/${DASHBOARD_UID}/render" \
  -H "Authorization: Bearer $GRAFANA_API_TOKEN" \
  -d "var-tenant_id=${TENANT_ID}" \
  -d "from=$(date -d '1 day ago' +%s)000" \
  -d "to=$(date +%s)000" \
  -d "width=1920" \
  -d "height=1080" \
  > "reports/dashboard-${TENANT_ID}-${DATE}.pdf"

echo "Dashboard exported: reports/dashboard-${TENANT_ID}-${DATE}.pdf"
```

### Using Custom Script (Python)

```python
#!/usr/bin/env python3

import requests
import json
from datetime import datetime, timedelta
import csv

class TenantUsageReporter:
    def __init__(self, prometheus_url, tenant_id):
        self.prometheus_url = prometheus_url
        self.tenant_id = tenant_id
        self.session = requests.Session()
    
    def query(self, promql):
        """Execute PromQL query"""
        response = self.session.get(
            f"{self.prometheus_url}/api/v1/query",
            params={"query": promql}
        )
        return response.json()
    
    def query_range(self, promql, start, end, step):
        """Execute PromQL range query"""
        response = self.session.get(
            f"{self.prometheus_url}/api/v1/query_range",
            params={
                "query": promql,
                "start": start,
                "end": end,
                "step": step
            }
        )
        return response.json()
    
    def generate_daily_report(self, date=None):
        """Generate daily usage report"""
        if date is None:
            date = datetime.now() - timedelta(days=1)
        
        start = int(date.replace(hour=0, minute=0, second=0).timestamp())
        end = int(date.replace(hour=23, minute=59, second=59).timestamp())
        
        report = {
            "tenant_id": self.tenant_id,
            "date": date.strftime("%Y-%m-%d"),
            "metrics": {}
        }
        
        # API requests
        result = self.query(
            f'sum(increase(tenant_api_requests_total{{tenant_id="{self.tenant_id}"}}[1d]))'
        )
        if result["data"]["result"]:
            report["metrics"]["api_requests"] = float(result["data"]["result"][0]["value"][1])
        
        # Storage
        result = self.query(
            f'sum(tenant_storage_bytes{{tenant_id="{self.tenant_id}"}})'
        )
        if result["data"]["result"]:
            report["metrics"]["storage_bytes"] = float(result["data"]["result"][0]["value"][1])
        
        # Cost
        result = self.query(
            f'sum(increase(tenant_cost_total{{tenant_id="{self.tenant_id}"}}[1d]))'
        )
        if result["data"]["result"]:
            report["metrics"]["cost"] = float(result["data"]["result"][0]["value"][1])
        
        # Active users
        result = self.query(
            f'sum(tenant_active_users{{tenant_id="{self.tenant_id}"}})'
        )
        if result["data"]["result"]:
            report["metrics"]["active_users"] = float(result["data"]["result"][0]["value"][1])
        
        return report
    
    def generate_monthly_report(self, year, month):
        """Generate monthly billing report"""
        from calendar import monthrange
        
        days_in_month = monthrange(year, month)[1]
        start_date = datetime(year, month, 1)
        end_date = datetime(year, month, days_in_month, 23, 59, 59)
        
        start = int(start_date.timestamp())
        end = int(end_date.timestamp())
        
        report = {
            "tenant_id": self.tenant_id,
            "period": f"{year}-{month:02d}",
            "metrics": {}
        }
        
        # Monthly cost
        result = self.query(
            f'sum(increase(tenant_cost_total{{tenant_id="{self.tenant_id}"}}[30d]))'
        )
        if result["data"]["result"]:
            report["metrics"]["total_cost"] = float(result["data"]["result"][0]["value"][1])
        
        # Cost by category
        result = self.query(
            f'sum(increase(tenant_cost_by_category{{tenant_id="{self.tenant_id}"}}[30d])) by (category)'
        )
        report["metrics"]["cost_by_category"] = {}
        for item in result["data"]["result"]:
            category = item["metric"]["category"]
            cost = float(item["value"][1])
            report["metrics"]["cost_by_category"][category] = cost
        
        return report
    
    def export_csv(self, report, filename):
        """Export report to CSV"""
        with open(filename, 'w', newline='') as f:
            writer = csv.writer(f)
            writer.writerow(["Metric", "Value"])
            for key, value in report["metrics"].items():
                if isinstance(value, dict):
                    for subkey, subvalue in value.items():
                        writer.writerow([f"{key}.{subkey}", subvalue])
                else:
                    writer.writerow([key, value])

# Usage
if __name__ == "__main__":
    reporter = TenantUsageReporter("http://prometheus:9090", "tenant-123")
    
    # Generate daily report
    daily_report = reporter.generate_daily_report()
    print(json.dumps(daily_report, indent=2))
    reporter.export_csv(daily_report, "daily_report.csv")
    
    # Generate monthly report
    monthly_report = reporter.generate_monthly_report(2024, 12)
    print(json.dumps(monthly_report, indent=2))
    reporter.export_csv(monthly_report, "monthly_report.csv")
```

## Report Distribution

### Email Distribution

```bash
#!/bin/bash

# Send report via email
TENANT_ID="tenant-123"
DATE=$(date +%Y-%m-%d)
REPORT_FILE="reports/daily-${TENANT_ID}-${DATE}.json"
EMAIL="billing@tenant.com"

mail -s "Daily Usage Report - ${DATE}" \
     -a "Content-Type: application/json" \
     -a "From: reports@platform.com" \
     "$EMAIL" < "$REPORT_FILE"
```

### Webhook Notification

```bash
#!/bin/bash

# Send report via webhook
TENANT_ID="tenant-123"
DATE=$(date +%Y-%m-%d)
REPORT_FILE="reports/daily-${TENANT_ID}-${DATE}.json"
WEBHOOK_URL="https://tenant.com/webhooks/usage-report"

curl -X POST "$WEBHOOK_URL" \
     -H "Content-Type: application/json" \
     -d @"$REPORT_FILE"
```

## Report Retention

- **Daily Reports**: Retain for 90 days
- **Weekly Reports**: Retain for 1 year
- **Monthly Reports**: Retain indefinitely (for compliance)
- **Anomaly Reports**: Retain for 1 year

## Compliance and Audit

All reports should include:

- Generation timestamp
- Report period
- Tenant identification
- Data source (Prometheus instance)
- Digital signature (for compliance)
- Audit trail (who accessed the report)

## Best Practices

1. **Automation**: Schedule report generation using cron or workflow orchestration
2. **Validation**: Verify report data against source metrics
3. **Archival**: Store reports in secure, immutable storage
4. **Access Control**: Restrict report access to authorized users
5. **Encryption**: Encrypt reports in transit and at rest
6. **Versioning**: Track report versions for audit purposes
7. **Notifications**: Alert on anomalies or quota violations
8. **SLA Tracking**: Include SLA metrics in performance reports
