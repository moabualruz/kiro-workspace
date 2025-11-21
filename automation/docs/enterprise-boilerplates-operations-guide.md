# Enterprise Boilerplates — Operations Guide

## Overview

This guide covers operating and maintaining enterprise boilerplate-generated projects in production environments.

## Table of Contents

1. [Daily Operations](#daily-operations)
2. [Monitoring](#monitoring)
3. [Performance Tuning](#performance-tuning)
4. [Troubleshooting](#troubleshooting)
5. [Maintenance](#maintenance)
6. [Security Operations](#security-operations)
7. [Incident Response](#incident-response)

## Daily Operations

### Health Monitoring

**Check Application Health**:

```bash
curl http://localhost:8080/health
```

**Expected Response**:

```json
{
  "status": "UP",
  "components": {
    "db": {
      "status": "UP"
    },
    "diskSpace": {
      "status": "UP"
    },
    "livenessState": {
      "status": "UP"
    },
    "readinessState": {
      "status": "UP"
    }
  }
}
```

### Log Monitoring

**View Recent Logs**:

```bash
# Docker
docker logs -f my-api

# Kubernetes
kubectl logs -f deployment/my-api -n my-app

# Local
tail -f logs/application.log
```

**Log Levels**:

- `DEBUG`: Detailed debugging information
- `INFO`: General informational messages
- `WARN`: Warning messages
- `ERROR`: Error messages

### Resource Monitoring

**Check CPU and Memory**:

```bash
# Docker
docker stats my-api

# Kubernetes
kubectl top pods -n my-app

# Linux
top -p $(pgrep -f java)
```

**Expected Metrics**:

- CPU: < 80% under normal load
- Memory: < 80% of allocated
- Disk: > 10% free space

### Database Monitoring

**Check Database Connection**:

```bash
# PostgreSQL
psql -h localhost -U postgres -d mydb -c "SELECT 1"

# MySQL
mysql -h localhost -u root -p mydb -e "SELECT 1"
```

**Check Database Size**:

```bash
# PostgreSQL
psql -h localhost -U postgres -d mydb -c "SELECT pg_size_pretty(pg_database_size('mydb'))"
```

## Monitoring

### Metrics Collection

**Access Prometheus Metrics**:

```bash
curl http://localhost:8080/actuator/prometheus
```

**Key Metrics**:

- `http_requests_total`: Total HTTP requests
- `http_request_duration_seconds`: Request duration
- `jvm_memory_used_bytes`: JVM memory usage
- `jvm_gc_pause_seconds`: Garbage collection pause time
- `db_connection_pool_size`: Database connection pool size

### Distributed Tracing

**Access Jaeger UI**:

```
http://localhost:16686
```

**Trace Request**:

1. Make request to application
2. Get trace ID from response header: `X-Trace-ID`
3. Search trace ID in Jaeger UI
4. View request flow and timing

### Alerting

**Configure Alerts**:

```yaml
# Prometheus alert rules
groups:
  - name: application
    rules:
      - alert: HighErrorRate
        expr: rate(http_requests_total{status=~"5.."}[5m]) > 0.01
        for: 5m
        annotations:
          summary: "High error rate detected"
      
      - alert: HighMemoryUsage
        expr: jvm_memory_used_bytes / jvm_memory_max_bytes > 0.9
        for: 5m
        annotations:
          summary: "High memory usage detected"
      
      - alert: DatabaseConnectionPoolExhausted
        expr: db_connection_pool_size == db_connection_pool_max_size
        for: 1m
        annotations:
          summary: "Database connection pool exhausted"
```

## Performance Tuning

### JVM Tuning (Spring Boot)

**Heap Size Configuration**:

```bash
# Set heap size
java -Xms2g -Xmx4g -jar app.jar

# Recommended: Set Xms = Xmx for consistent performance
```

**Garbage Collection Tuning**:

```bash
# Use G1GC (recommended for modern JVMs)
java -XX:+UseG1GC -Xms2g -Xmx4g -jar app.jar

# Tune GC pause time
java -XX:+UseG1GC -XX:MaxGCPauseMillis=200 -Xms2g -Xmx4g -jar app.jar
```

### Database Connection Pool

**Configure Connection Pool**:

```yaml
spring:
  datasource:
    hikari:
      maximum-pool-size: 20
      minimum-idle: 5
      connection-timeout: 30000
      idle-timeout: 600000
      max-lifetime: 1800000
```

**Monitor Connection Pool**:

```bash
curl http://localhost:8080/actuator/prometheus | grep db_connection_pool
```

### Caching

**Enable Caching**:

```yaml
spring:
  cache:
    type: redis
    redis:
      host: localhost
      port: 6379
      timeout: 2000
```

**Cache Metrics**:

```bash
curl http://localhost:8080/actuator/prometheus | grep cache
```

### Query Optimization

**Enable Query Logging**:

```yaml
logging:
  level:
    org.hibernate.SQL: DEBUG
    org.hibernate.type.descriptor.sql.BasicBinder: TRACE
```

**Analyze Slow Queries**:

```bash
# PostgreSQL
SELECT query, calls, mean_time FROM pg_stat_statements 
ORDER BY mean_time DESC LIMIT 10;
```

## Troubleshooting

### High CPU Usage

**Identify Cause**:

```bash
# Get thread dump
jstack $(pgrep -f java) > thread_dump.txt

# Analyze thread dump
grep "runnable" thread_dump.txt | wc -l
```

**Solutions**:

1. Check for infinite loops
2. Optimize hot paths
3. Increase thread pool size
4. Enable profiling

### High Memory Usage

**Identify Cause**:

```bash
# Get heap dump
jmap -dump:live,format=b,file=heap.bin $(pgrep -f java)

# Analyze heap dump
jhat heap.bin
```

**Solutions**:

1. Check for memory leaks
2. Increase heap size
3. Enable garbage collection logging
4. Optimize object creation

### Database Connection Issues

**Check Connection Pool**:

```bash
curl http://localhost:8080/actuator/prometheus | grep db_connection
```

**Solutions**:

1. Increase connection pool size
2. Check for connection leaks
3. Optimize query performance
4. Add connection timeout

### Slow Requests

**Enable Request Logging**:

```yaml
logging:
  level:
    org.springframework.web: DEBUG
```

**Analyze Slow Requests**:

```bash
# Find slow requests in logs
grep "took" logs/application.log | sort -t= -k2 -rn | head -10
```

**Solutions**:

1. Optimize database queries
2. Add caching
3. Increase thread pool size
4. Profile application

## Maintenance

### Regular Tasks

**Daily**:

- ✅ Check application health
- ✅ Review error logs
- ✅ Monitor resource usage
- ✅ Check database size

**Weekly**:

- ✅ Review performance metrics
- ✅ Check for security updates
- ✅ Verify backups
- ✅ Review audit logs

**Monthly**:

- ✅ Update dependencies
- ✅ Review and optimize queries
- ✅ Analyze performance trends
- ✅ Conduct security review

### Dependency Updates

**Check for Updates**:

```bash
# Maven
mvn versions:display-dependency-updates

# npm
npm outdated

# Python
pip list --outdated
```

**Update Dependencies**:

```bash
# Maven
mvn versions:use-latest-versions

# npm
npm update

# Python
pip install --upgrade -r requirements.txt
```

**Test After Update**:

```bash
# Run tests
mvn test

# Run integration tests
mvn verify

# Deploy to staging
```

### Database Maintenance

**Vacuum Database** (PostgreSQL):

```bash
psql -h localhost -U postgres -d mydb -c "VACUUM ANALYZE"
```

**Optimize Tables** (MySQL):

```bash
mysql -h localhost -u root -p mydb -e "OPTIMIZE TABLE table_name"
```

**Rebuild Indexes**:

```bash
# PostgreSQL
psql -h localhost -U postgres -d mydb -c "REINDEX DATABASE mydb"

# MySQL
mysql -h localhost -u root -p mydb -e "REPAIR TABLE table_name"
```

### Log Rotation

**Configure Log Rotation**:

```yaml
logging:
  file:
    name: logs/application.log
    max-size: 10MB
    max-history: 30
    total-size-cap: 1GB
```

**Manual Log Rotation**:

```bash
# Archive old logs
tar -czf logs/archive/logs_$(date +%Y%m%d).tar.gz logs/*.log

# Delete old logs
find logs -name "*.log" -mtime +30 -delete
```

## Security Operations

### Access Control

**Review User Permissions**:

```bash
# List users
curl -H "Authorization: Bearer <token>" http://localhost:8080/api/users

# Check user roles
curl -H "Authorization: Bearer <token>" http://localhost:8080/api/users/<id>/roles
```

**Revoke Access**:

```bash
# Disable user
curl -X PUT -H "Authorization: Bearer <token>" \
  http://localhost:8080/api/users/<id> \
  -d '{"enabled": false}'
```

### Secrets Rotation

**Rotate JWT Secret**:

```bash
# Generate new secret
openssl rand -base64 32

# Update in secrets manager
aws secretsmanager update-secret \
  --secret-id my-app/jwt-secret \
  --secret-string "new-secret"

# Restart application
kubectl rollout restart deployment/my-api -n my-app
```

### Audit Log Review

**View Audit Logs**:

```bash
# Recent audit logs
curl -H "Authorization: Bearer <token>" \
  http://localhost:8080/api/audit-logs?limit=100

# Filter by event type
curl -H "Authorization: Bearer <token>" \
  http://localhost:8080/api/audit-logs?event_type=authentication
```

**Export Audit Logs**:

```bash
# Export to CSV
curl -H "Authorization: Bearer <token>" \
  http://localhost:8080/api/audit-logs/export?format=csv > audit_logs.csv
```

### Security Scanning

**Scan Dependencies**:

```bash
# Maven
mvn dependency-check:check

# npm
npm audit

# Python
pip-audit
```

**Scan Code**:

```bash
# SonarQube
mvn sonar:sonar

# Checkmarx
checkmarx scan
```

## Incident Response

### Incident Detection

**Monitor for Incidents**:

- High error rate (> 1%)
- High latency (p95 > 1s)
- Service unavailable
- Database connection failures
- Memory/CPU exhaustion

### Incident Response Procedure

**1. Detect Incident**:

- Alert triggered
- Monitoring dashboard shows issue
- User reports problem

**2. Assess Severity**:

- **Critical**: Service down, data loss risk
- **High**: Degraded performance, errors
- **Medium**: Minor issues, workaround available
- **Low**: Cosmetic issues, no impact

**3. Immediate Actions**:

```bash
# Check application health
curl http://localhost:8080/health

# Check logs
kubectl logs -f deployment/my-api -n my-app

# Check metrics
curl http://localhost:8080/actuator/prometheus

# Check database
psql -h localhost -U postgres -d mydb -c "SELECT 1"
```

**4. Mitigation**:

- Restart application
- Scale up replicas
- Failover to backup
- Rollback to previous version

**5. Root Cause Analysis**:

- Review logs
- Analyze metrics
- Check recent changes
- Review error traces

**6. Resolution**:

- Fix issue
- Deploy fix
- Verify resolution
- Monitor for recurrence

### Rollback Procedure

**Kubernetes Rollback**:

```bash
# View rollout history
kubectl rollout history deployment/my-api -n my-app

# Rollback to previous version
kubectl rollout undo deployment/my-api -n my-app

# Verify rollback
kubectl rollout status deployment/my-api -n my-app
```

**Docker Rollback**:

```bash
# Stop current container
docker stop my-api

# Start previous version
docker run -d --name my-api my-api:previous
```

### Post-Incident Review

**Document Incident**:

1. Incident ID
2. Start and end time
3. Impact (users affected, data loss)
4. Root cause
5. Resolution steps
6. Prevention measures

**Share Findings**:

- Post-incident review meeting
- Update runbooks
- Update monitoring
- Train team

## Summary

**Daily Operations**:

- ✅ Health monitoring
- ✅ Log monitoring
- ✅ Resource monitoring
- ✅ Database monitoring

**Monitoring**:

- ✅ Metrics collection
- ✅ Distributed tracing
- ✅ Alerting

**Performance Tuning**:

- ✅ JVM tuning
- ✅ Database optimization
- ✅ Caching
- ✅ Query optimization

**Maintenance**:

- ✅ Regular tasks
- ✅ Dependency updates
- ✅ Database maintenance
- ✅ Log rotation

**Security**:

- ✅ Access control
- ✅ Secrets rotation
- ✅ Audit log review
- ✅ Security scanning

**Incident Response**:

- ✅ Detection
- ✅ Assessment
- ✅ Mitigation
- ✅ Resolution
- ✅ Post-incident review

---

**Last Updated**: November 21, 2025
**Version**: 1.0.0

