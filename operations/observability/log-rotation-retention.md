# Log Rotation and Retention Guide

## Overview

This guide covers log rotation and retention strategies for application logs, system logs, and observability platform logs.

## Application Log Rotation

### Logback (Spring Boot)

**logback-spring.xml:**

```xml
<?xml version="1.0" encoding="UTF-8"?>
<configuration>
    <!-- Console appender for development -->
    <appender name="CONSOLE" class="ch.qos.logback.core.ConsoleAppender">
        <encoder>
            <pattern>%d{yyyy-MM-dd HH:mm:ss} [%thread] %-5level %logger{36} - %msg%n</pattern>
        </encoder>
    </appender>
    
    <!-- Rolling file appender with rotation -->
    <appender name="FILE" class="ch.qos.logback.core.rolling.RollingFileAppender">
        <file>/var/log/myapp/application.log</file>
        
        <!-- Rolling policy: time-based + size-based -->
        <rollingPolicy class="ch.qos.logback.core.rolling.SizeAndTimeBasedRollingPolicy">
            <!-- Daily rollover -->
            <fileNamePattern>/var/log/myapp/application-%d{yyyy-MM-dd}.%i.log.gz</fileNamePattern>
            
            <!-- Max file size before rollover -->
            <maxFileSize>100MB</maxFileSize>
            
            <!-- Keep 30 days of history -->
            <maxHistory>30</maxHistory>
            
            <!-- Total size cap -->
            <totalSizeCap>10GB</totalSizeCap>
        </rollingPolicy>
        
        <!-- JSON encoder for structured logging -->
        <encoder class="net.logstash.logback.encoder.LogstashEncoder">
            <customFields>{"app":"myapp","environment":"production"}</customFields>
            <includeMdcKeyName>tenant</includeMdcKeyName>
            <includeMdcKeyName>trace_id</includeMdcKeyName>
            <includeMdcKeyName>span_id</includeMdcKeyName>
        </encoder>
    </appender>
    
    <!-- Separate appender for errors -->
    <appender name="ERROR_FILE" class="ch.qos.logback.core.rolling.RollingFileAppender">
        <file>/var/log/myapp/error.log</file>
        <filter class="ch.qos.logback.classic.filter.ThresholdFilter">
            <level>ERROR</level>
        </filter>
        
        <rollingPolicy class="ch.qos.logback.core.rolling.SizeAndTimeBasedRollingPolicy">
            <fileNamePattern>/var/log/myapp/error-%d{yyyy-MM-dd}.%i.log.gz</fileNamePattern>
            <maxFileSize>50MB</maxFileSize>
            <maxHistory>90</maxHistory>
            <totalSizeCap>5GB</totalSizeCap>
        </rollingPolicy>
        
        <encoder class="net.logstash.logback.encoder.LogstashEncoder"/>
    </appender>
    
    <!-- Async appenders for performance -->
    <appender name="ASYNC_FILE" class="ch.qos.logback.classic.AsyncAppender">
        <appender-ref ref="FILE"/>
        <queueSize>512</queueSize>
        <discardingThreshold>0</discardingThreshold>
    </appender>
    
    <appender name="ASYNC_ERROR_FILE" class="ch.qos.logback.classic.AsyncAppender">
        <appender-ref ref="ERROR_FILE"/>
        <queueSize>256</queueSize>
        <discardingThreshold>0</discardingThreshold>
    </appender>
    
    <!-- Root logger -->
    <root level="INFO">
        <appender-ref ref="CONSOLE"/>
        <appender-ref ref="ASYNC_FILE"/>
        <appender-ref ref="ASYNC_ERROR_FILE"/>
    </root>
    
    <!-- Package-specific log levels -->
    <logger name="com.example.myapp" level="DEBUG"/>
    <logger name="org.springframework" level="INFO"/>
    <logger name="org.hibernate" level="WARN"/>
</configuration>
```

### Log4j2 (Alternative)

**log4j2.xml:**

```xml
<?xml version="1.0" encoding="UTF-8"?>
<Configuration status="WARN">
    <Appenders>
        <!-- Rolling file appender -->
        <RollingFile name="RollingFile"
                     fileName="/var/log/myapp/application.log"
                     filePattern="/var/log/myapp/application-%d{yyyy-MM-dd}-%i.log.gz">
            <JsonLayout compact="true" eventEol="true">
                <KeyValuePair key="app" value="myapp"/>
                <KeyValuePair key="environment" value="production"/>
            </JsonLayout>
            <Policies>
                <!-- Time-based rollover -->
                <TimeBasedTriggeringPolicy interval="1" modulate="true"/>
                <!-- Size-based rollover -->
                <SizeBasedTriggeringPolicy size="100MB"/>
            </Policies>
            <!-- Keep 30 files -->
            <DefaultRolloverStrategy max="30">
                <!-- Delete old files -->
                <Delete basePath="/var/log/myapp" maxDepth="1">
                    <IfFileName glob="application-*.log.gz"/>
                    <IfLastModified age="30d"/>
                </Delete>
            </DefaultRolloverStrategy>
        </RollingFile>
    </Appenders>
    
    <Loggers>
        <Root level="info">
            <AppenderRef ref="RollingFile"/>
        </Root>
    </Loggers>
</Configuration>
```

## System Log Rotation (logrotate)

### Configuration

**/etc/logrotate.d/myapp:**

```bash
/var/log/myapp/*.log {
    # Rotate daily
    daily
    
    # Keep 30 days of logs
    rotate 30
    
    # Compress old logs
    compress
    
    # Delay compression until next rotation
    delaycompress
    
    # Don't error if log file is missing
    missingok
    
    # Don't rotate if log is empty
    notifempty
    
    # Create new log file with specific permissions
    create 0640 myapp myapp
    
    # Use date as suffix
    dateext
    dateformat -%Y%m%d
    
    # Shared scripts for all logs
    sharedscripts
    
    # Post-rotation script
    postrotate
        # Reload application to reopen log files
        systemctl reload myapp || true
    endscript
}

# Separate config for error logs (longer retention)
/var/log/myapp/error.log {
    daily
    rotate 90
    compress
    delaycompress
    missingok
    notifempty
    create 0640 myapp myapp
    dateext
    sharedscripts
    postrotate
        systemctl reload myapp || true
    endscript
}
```

### Test Configuration

```bash
# Test logrotate configuration
logrotate -d /etc/logrotate.d/myapp

# Force rotation
logrotate -f /etc/logrotate.d/myapp
```

## Docker Log Rotation

### Docker Daemon Configuration

**/etc/docker/daemon.json:**

```json
{
  "log-driver": "json-file",
  "log-opts": {
    "max-size": "10m",
    "max-file": "3",
    "compress": "true"
  }
}
```

### Docker Compose

```yaml
version: '3.8'

services:
  myapp:
    image: myapp:latest
    logging:
      driver: "json-file"
      options:
        max-size: "10m"
        max-file: "3"
        compress: "true"
```

### Kubernetes

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: myapp
spec:
  containers:
    - name: myapp
      image: myapp:latest
      # Container runtime handles log rotation
      # Configure via kubelet:
      # --container-log-max-size=10Mi
      # --container-log-max-files=3
```

## Observability Platform Retention

### Prometheus Retention

**prometheus.yml:**

```yaml
global:
  scrape_interval: 15s

# Storage retention
storage:
  tsdb:
    path: /prometheus
    retention.time: 30d
    retention.size: 50GB
```

**Command-line flags:**

```bash
prometheus \
  --storage.tsdb.path=/prometheus \
  --storage.tsdb.retention.time=30d \
  --storage.tsdb.retention.size=50GB
```

### Loki Retention

**loki-config.yaml:**

```yaml
compactor:
  working_directory: /loki/compactor
  shared_store: s3
  compaction_interval: 10m
  retention_enabled: true
  retention_delete_delay: 2h
  retention_delete_worker_count: 150

limits_config:
  retention_period: 30d

# Per-tenant retention
overrides:
  tenant-a:
    retention_period: 90d
  tenant-b:
    retention_period: 7d
```

### Tempo Retention

**tempo-config.yaml:**

```yaml
compactor:
  compaction:
    block_retention: 720h  # 30 days
    compacted_block_retention: 1h
```

### S3 Lifecycle Policies

**For Loki/Tempo S3 Storage:**

```json
{
  "Rules": [
    {
      "Id": "DeleteOldLogs",
      "Status": "Enabled",
      "Prefix": "loki/",
      "Expiration": {
        "Days": 30
      },
      "NoncurrentVersionExpiration": {
        "NoncurrentDays": 7
      }
    },
    {
      "Id": "TransitionToIA",
      "Status": "Enabled",
      "Prefix": "loki/",
      "Transitions": [
        {
          "Days": 7,
          "StorageClass": "STANDARD_IA"
        },
        {
          "Days": 30,
          "StorageClass": "GLACIER"
        }
      ]
    }
  ]
}
```

## Retention Strategies by Use Case

### Development Environment

```yaml
# Short retention, high verbosity
logs:
  retention: 7d
  level: DEBUG
  rotation: daily
  max_size: 100MB
```

### Staging Environment

```yaml
# Medium retention
logs:
  retention: 14d
  level: INFO
  rotation: daily
  max_size: 100MB
```

### Production Environment

```yaml
# Long retention for compliance
logs:
  retention: 90d
  level: INFO
  rotation: daily
  max_size: 100MB
  
errors:
  retention: 365d
  level: ERROR
```

### Compliance Requirements

```yaml
# HIPAA/SOC2 compliance
audit_logs:
  retention: 2555d  # 7 years
  immutable: true
  encryption: required
  
application_logs:
  retention: 90d
  
security_logs:
  retention: 365d
```

## Automated Cleanup Scripts

### Bash Script for Log Cleanup

```bash
#!/bin/bash
# cleanup-logs.sh

LOG_DIR="/var/log/myapp"
RETENTION_DAYS=30

# Find and delete logs older than retention period
find "$LOG_DIR" -name "*.log.gz" -type f -mtime +$RETENTION_DAYS -delete

# Find and delete logs older than retention period (uncompressed)
find "$LOG_DIR" -name "*.log.*" -type f -mtime +$RETENTION_DAYS -delete

# Log cleanup action
echo "$(date): Cleaned up logs older than $RETENTION_DAYS days" >> /var/log/cleanup.log
```

### Cron Job

```bash
# /etc/cron.d/log-cleanup
0 2 * * * root /usr/local/bin/cleanup-logs.sh
```

### Kubernetes CronJob

```yaml
apiVersion: batch/v1
kind: CronJob
metadata:
  name: log-cleanup
  namespace: monitoring
spec:
  schedule: "0 2 * * *"
  jobTemplate:
    spec:
      template:
        spec:
          containers:
            - name: cleanup
              image: busybox
              command:
                - /bin/sh
                - -c
                - |
                  find /logs -name "*.log.gz" -type f -mtime +30 -delete
              volumeMounts:
                - name: logs
                  mountPath: /logs
          volumes:
            - name: logs
              persistentVolumeClaim:
                claimName: logs-pvc
          restartPolicy: OnFailure
```

## Monitoring Log Storage

### Disk Usage Alerts

```promql
# Prometheus alert
- alert: HighLogDiskUsage
  expr: |
    (
      node_filesystem_avail_bytes{mountpoint="/var/log"}
      /
      node_filesystem_size_bytes{mountpoint="/var/log"}
    ) < 0.15
  for: 10m
  labels:
    severity: warning
  annotations:
    summary: "Low disk space for logs"
    description: "Log partition has less than 15% free space"
```

### Log Volume Metrics

```promql
# Log ingestion rate
sum(rate(loki_distributor_bytes_received_total[5m]))

# Log storage size
loki_ingester_chunks_stored_total
```

## Best Practices

### 1. Structured Logging

```kotlin
// Use structured logging with MDC
MDC.put("tenant", tenantId)
MDC.put("trace_id", traceId)
logger.info("User logged in", mapOf(
    "user_id" to userId,
    "ip_address" to ipAddress
))
MDC.clear()
```

### 2. Log Levels

```
ERROR: System errors requiring immediate attention
WARN: Potential issues that should be investigated
INFO: Important business events
DEBUG: Detailed diagnostic information (development only)
TRACE: Very detailed diagnostic information (rarely used)
```

### 3. Compression

```bash
# Always compress rotated logs
compress
delaycompress

# Use gzip for better compression
compresscmd /bin/gzip
compressext .gz
```

### 4. Separate Critical Logs

```xml
<!-- Separate appender for audit logs -->
<appender name="AUDIT_FILE" class="ch.qos.logback.core.rolling.RollingFileAppender">
    <file>/var/log/myapp/audit.log</file>
    <rollingPolicy class="ch.qos.logback.core.rolling.TimeBasedRollingPolicy">
        <fileNamePattern>/var/log/myapp/audit-%d{yyyy-MM-dd}.log.gz</fileNamePattern>
        <maxHistory>2555</maxHistory>  <!-- 7 years for compliance -->
    </rollingPolicy>
</appender>
```

### 5. Async Logging

```xml
<!-- Use async appenders for performance -->
<appender name="ASYNC" class="ch.qos.logback.classic.AsyncAppender">
    <appender-ref ref="FILE"/>
    <queueSize>512</queueSize>
    <discardingThreshold>0</discardingThreshold>
    <neverBlock>false</neverBlock>
</appender>
```

## Troubleshooting

### Logs Not Rotating

```bash
# Check logrotate status
cat /var/lib/logrotate/status

# Check for errors
logrotate -d /etc/logrotate.d/myapp

# Verify permissions
ls -la /var/log/myapp/
```

### High Disk Usage

```bash
# Find largest log files
du -h /var/log/* | sort -rh | head -20

# Check for uncompressed logs
find /var/log -name "*.log.*" -not -name "*.gz" -ls

# Force compression
gzip /var/log/myapp/*.log.*
```

### Application Not Reopening Logs

```bash
# Send SIGHUP to application
kill -HUP $(cat /var/run/myapp.pid)

# Or restart service
systemctl reload myapp
```

## References

- [Logback Documentation](https://logback.qos.ch/manual/)
- [logrotate Man Page](https://linux.die.net/man/8/logrotate)
- [Docker Logging](https://docs.docker.com/config/containers/logging/)
- [Kubernetes Logging Architecture](https://kubernetes.io/docs/concepts/cluster-administration/logging/)
- [Loki Retention](https://grafana.com/docs/loki/latest/operations/storage/retention/)
