# Enterprise Boilerplates — Troubleshooting Guide

## Common Issues and Solutions

### Generation Issues

#### Generation Fails with "Invalid Project Name"

**Problem**: Project generation fails with error about project name

**Cause**: Project name doesn't meet naming requirements

**Solution**:

1. Check project name requirements:
   - Must start with letter or underscore
   - Can contain letters, numbers, underscores
   - Cannot contain spaces or special characters
   - Must be 3-50 characters

2. Valid examples:
   - `my_api`
   - `MyAPI`
   - `my-api` (with hyphens)
   - `myapi123`

3. Invalid examples:
   - `123api` (starts with number)
   - `my api` (contains space)
   - `my@api` (contains special character)
   - `my` (too short)

#### Generation Fails with "Boilerplate Not Found"

**Problem**: Selected boilerplate cannot be found

**Cause**: Boilerplate may have been removed or is unavailable

**Solution**:

1. Verify boilerplate is available:
   - Check boilerplate list
   - Verify boilerplate name
   - Check boilerplate version

2. Try alternative boilerplate:
   - Select different boilerplate
   - Check compatibility
   - Verify features

3. Contact support if issue persists

#### Generation Fails with "Feature Incompatibility"

**Problem**: Selected features are incompatible

**Cause**: Feature combination not supported

**Solution**:

1. Review error message for incompatible features
2. Disable conflicting features
3. Check feature dependencies
4. Try different feature combination

**Common Incompatibilities**:

- ABAC requires RBAC
- Multi-tenancy requires Authorization
- HIPAA requires Encryption and Audit Logging
- Distributed Tracing requires Metrics

#### Generation Timeout

**Problem**: Generation takes too long and times out

**Cause**: Large project or slow system

**Solution**:

1. Check system resources:
   - Available disk space
   - Available memory
   - CPU usage

2. Try again:
   - Wait and retry
   - Check system load
   - Try at different time

3. Simplify configuration:
   - Disable optional features
   - Reduce project scope
   - Try smaller project first

### Build Issues

#### Build Fails with "Dependency Not Found"

**Problem**: Build fails because dependency cannot be found

**Cause**: Dependency repository not configured or dependency unavailable

**Solution**:

1. Check dependency configuration:
   - Verify Maven/Gradle/npm configuration
   - Check repository URLs
   - Verify credentials if needed

2. Update dependencies:
   - Run `mvn clean install` (Maven)
   - Run `gradle clean build` (Gradle)
   - Run `npm install` (npm)
   - Run `pip install -r requirements.txt` (Python)

3. Check network:
   - Verify internet connection
   - Check firewall rules
   - Check proxy configuration

#### Build Fails with "Compilation Error"

**Problem**: Build fails with compilation errors

**Cause**: Generated code has syntax errors or type mismatches

**Solution**:

1. Check Java/Python/Node version:
   - Verify correct version installed
   - Check version compatibility
   - Update if needed

2. Review error messages:
   - Check specific error
   - Look for line numbers
   - Review generated code

3. Try regenerating:
   - Delete generated files
   - Regenerate project
   - Check for improvements

#### Build Fails with "Test Failures"

**Problem**: Build fails because tests fail

**Cause**: Generated tests fail or environment not configured

**Solution**:

1. Check test configuration:
   - Verify database is running
   - Check test configuration
   - Verify test data

2. Run tests individually:
   - Run single test
   - Check specific failure
   - Debug issue

3. Skip tests temporarily:
   - Run `mvn clean install -DskipTests` (Maven)
   - Run `gradle build -x test` (Gradle)
   - Run `npm run build -- --skip-tests` (npm)

### Runtime Issues

#### Application Fails to Start

**Problem**: Generated application fails to start

**Cause**: Configuration missing or incorrect

**Solution**:

1. Check configuration:
   - Verify application.yml/application.properties
   - Check environment variables
   - Verify secrets are set

2. Check dependencies:
   - Verify database is running
   - Check cache is running
   - Verify external services

3. Check logs:
   - Review application logs
   - Look for error messages
   - Check stack traces

#### Application Crashes with "Database Connection Error"

**Problem**: Application crashes because cannot connect to database

**Cause**: Database not running or connection string incorrect

**Solution**:

1. Verify database is running:
   - Check database service status
   - Verify database is accessible
   - Check network connectivity

2. Check connection string:
   - Verify host is correct
   - Check port is correct
   - Verify credentials
   - Check database name

3. Check configuration:
   - Verify application.yml
   - Check environment variables
   - Verify secrets

**Example Configuration**:

```yaml
spring:
  datasource:
    url: jdbc:postgresql://localhost:5432/mydb
    username: postgres
    password: ${DB_PASSWORD}
    driver-class-name: org.postgresql.Driver
```

#### Application Crashes with "Authentication Error"

**Problem**: Application crashes with authentication errors

**Cause**: Authentication not configured or secrets missing

**Solution**:

1. Check authentication configuration:
   - Verify authentication type
   - Check configuration file
   - Verify secrets are set

2. Check secrets:
   - Verify JWT_SECRET is set
   - Check OAuth credentials
   - Verify OIDC configuration

3. Check logs:
   - Review authentication logs
   - Look for specific errors
   - Check stack traces

#### Application Crashes with "Out of Memory"

**Problem**: Application crashes with out of memory error

**Cause**: Memory leak or insufficient memory allocation

**Solution**:

1. Increase memory allocation:
   - For Java: `java -Xmx2g -jar app.jar`
   - For Node: `node --max-old-space-size=2048 app.js`
   - For Python: Check system memory

2. Check for memory leaks:
   - Profile application
   - Check for unclosed resources
   - Review logs for patterns

3. Optimize application:
   - Reduce logging level
   - Disable unnecessary features
   - Optimize queries

### Feature Issues

#### Audit Logging Not Working

**Problem**: Audit logs are not being created

**Cause**: Audit logging not configured or disabled

**Solution**:

1. Verify audit logging is enabled:
   - Check configuration
   - Verify database is running
   - Check permissions

2. Check configuration:
   - Verify audit logging enabled
   - Check log level
   - Verify storage location

3. Check logs:
   - Review application logs
   - Look for audit logging errors
   - Check database

#### Metrics Not Appearing

**Problem**: Prometheus metrics are not appearing

**Cause**: Metrics not configured or endpoint not accessible

**Solution**:

1. Verify metrics are enabled:
   - Check configuration
   - Verify endpoint is accessible
   - Check port

2. Check endpoint:
   - Access `/metrics` endpoint
   - Verify metrics are being collected
   - Check Prometheus configuration

3. Check configuration:
   - Verify metrics enabled
   - Check Prometheus URL
   - Verify scrape interval

#### Distributed Tracing Not Working

**Problem**: Traces are not appearing in tracing system

**Cause**: Tracing not configured or exporter not working

**Solution**:

1. Verify tracing is enabled:
   - Check configuration
   - Verify exporter is configured
   - Check endpoint

2. Check exporter:
   - Verify Jaeger/Zipkin is running
   - Check endpoint URL
   - Verify connectivity

3. Check configuration:
   - Verify tracing enabled
   - Check sampling rate
   - Verify exporter configuration

#### Multi-Tenancy Not Working

**Problem**: Tenant isolation not working

**Cause**: Tenant identification not configured or isolation not enforced

**Solution**:

1. Verify tenant identification:
   - Check tenant header/subdomain
   - Verify tenant ID is being extracted
   - Check logs for tenant ID

2. Verify isolation:
   - Check row-level security
   - Verify data is isolated
   - Check queries

3. Check configuration:
   - Verify multi-tenancy enabled
   - Check isolation strategy
   - Verify tenant identification method

### Docker Issues

#### Docker Build Fails

**Problem**: Docker image build fails

**Cause**: Dockerfile error or missing dependencies

**Solution**:

1. Check Dockerfile:
   - Verify syntax
   - Check base image
   - Verify commands

2. Check dependencies:
   - Verify all dependencies installed
   - Check package manager
   - Verify versions

3. Build with verbose output:
   - Run `docker build --progress=plain .`
   - Check for specific errors
   - Review logs

#### Docker Container Fails to Start

**Problem**: Docker container fails to start

**Cause**: Configuration missing or port already in use

**Solution**:

1. Check port:
   - Verify port is available
   - Check for conflicts
   - Use different port if needed

2. Check configuration:
   - Verify environment variables
   - Check volume mounts
   - Verify network configuration

3. Check logs:
   - Run `docker logs <container>`
   - Review error messages
   - Check stack traces

#### Docker Compose Fails

**Problem**: Docker Compose fails to start services

**Cause**: Service configuration error or dependency issue

**Solution**:

1. Check docker-compose.yml:
   - Verify syntax
   - Check service names
   - Verify ports

2. Check dependencies:
   - Verify services start in order
   - Check health checks
   - Verify connectivity

3. Debug:
   - Run `docker-compose up` (not detached)
   - Check logs for each service
   - Verify network connectivity

### Kubernetes Issues

#### Deployment Fails

**Problem**: Kubernetes deployment fails

**Cause**: Image not found or configuration error

**Solution**:

1. Check image:
   - Verify image exists
   - Check image registry
   - Verify credentials

2. Check configuration:
   - Verify deployment.yaml
   - Check resource limits
   - Verify environment variables

3. Check status:
   - Run `kubectl describe deployment <name>`
   - Check pod status
   - Review events

#### Pod Fails to Start

**Problem**: Kubernetes pod fails to start

**Cause**: Image pull error or configuration issue

**Solution**:

1. Check image pull:
   - Verify image exists
   - Check registry credentials
   - Verify network connectivity

2. Check configuration:
   - Verify ConfigMap
   - Check Secrets
   - Verify environment variables

3. Check logs:
   - Run `kubectl logs <pod>`
   - Review error messages
   - Check previous logs

#### Service Not Accessible

**Problem**: Kubernetes service is not accessible

**Cause**: Service configuration error or network issue

**Solution**:

1. Check service:
   - Verify service exists
   - Check selector labels
   - Verify port mapping

2. Check endpoints:
   - Verify endpoints are created
   - Check pod labels
   - Verify pod is running

3. Test connectivity:
   - Port forward to pod
   - Test from another pod
   - Check network policies

## Debugging Techniques

### Enable Debug Logging

**Spring Boot**:

```yaml
logging:
  level:
    root: DEBUG
    com.example: DEBUG
```

**NestJS**:

```typescript
import { Logger } from '@nestjs/common';

const logger = new Logger('MyService');
logger.debug('Debug message');
```

**FastAPI**:

```python
import logging

logging.basicConfig(level=logging.DEBUG)
logger = logging.getLogger(__name__)
logger.debug("Debug message")
```

### Check Application Logs

**Docker**:

```bash
docker logs <container-name>
docker logs -f <container-name>  # Follow logs
```

**Kubernetes**:

```bash
kubectl logs <pod-name>
kubectl logs -f <pod-name>  # Follow logs
kubectl logs <pod-name> --previous  # Previous logs
```

**Local**:

```bash
tail -f logs/application.log
```

### Test Connectivity

**Test Database Connection**:

```bash
# PostgreSQL
psql -h localhost -U postgres -d mydb

# MySQL
mysql -h localhost -u root -p mydb
```

**Test API Endpoint**:

```bash
curl http://localhost:8080/api/health
curl -H "Authorization: Bearer <token>" http://localhost:8080/api/users
```

**Test Metrics**:

```bash
curl http://localhost:8080/metrics
```

### Profile Application

**Java**:

```bash
java -XX:+UnlockDiagnosticVMOptions -XX:+TraceClassLoading -jar app.jar
```

**Python**:

```python
import cProfile
cProfile.run('main()')
```

**Node.js**:

```bash
node --prof app.js
node --prof-process isolate-*.log > profile.txt
```

## Getting Help

### Gather Information

Before contacting support, gather:

1. **Project Information**
   - Project name
   - Boilerplate used
   - Technology stack
   - Features enabled

2. **Error Information**
   - Error message
   - Stack trace
   - When error occurs
   - Steps to reproduce

3. **Environment Information**
   - Operating system
   - Java/Python/Node version
   - Docker version (if applicable)
   - Kubernetes version (if applicable)

4. **Logs**
   - Application logs
   - Build logs
   - Deployment logs
   - Error logs

### Contact Support

Provide:

1. Project details
2. Error message and stack trace
3. Steps to reproduce
4. Relevant logs
5. Environment information

## Summary

**Common issues**:

- ✅ Generation failures
- ✅ Build failures
- ✅ Runtime errors
- ✅ Feature issues
- ✅ Docker/Kubernetes issues

**Troubleshooting steps**:

1. ✅ Check error message
2. ✅ Review logs
3. ✅ Verify configuration
4. ✅ Check dependencies
5. ✅ Try solution
6. ✅ Contact support if needed

**Resources**:

- ✅ Generated documentation
- ✅ Application logs
- ✅ Configuration files
- ✅ This troubleshooting guide
- ✅ Support team

---

**Last Updated**: November 21, 2025
**Version**: 1.0.0

