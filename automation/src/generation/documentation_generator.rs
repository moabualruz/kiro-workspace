//! Documentation Generator for Enterprise Boilerplates
//!
//! This module provides the DocumentationGenerator component that creates comprehensive
//! documentation for enterprise projects including architecture guides, feature guides,
//! security documentation, compliance documentation, and deployment guides.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Enterprise documentation structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnterpriseDocumentation {
    /// Architecture guide documentation
    pub architecture_guide: String,

    /// Feature-specific guides indexed by feature ID
    pub feature_guides: HashMap<String, String>,

    /// Security and best practices guide
    pub security_guide: String,

    /// Compliance and regulatory guide
    pub compliance_guide: String,

    /// Deployment guide
    pub deployment_guide: String,

    /// Operations and maintenance guide
    pub operations_guide: String,

    /// Troubleshooting guide
    pub troubleshooting_guide: String,

    /// Inline code documentation
    pub inline_documentation: HashMap<String, String>,
}

impl EnterpriseDocumentation {
    /// Create new enterprise documentation
    pub fn new() -> Self {
        EnterpriseDocumentation {
            architecture_guide: String::new(),
            feature_guides: HashMap::new(),
            security_guide: String::new(),
            compliance_guide: String::new(),
            deployment_guide: String::new(),
            operations_guide: String::new(),
            troubleshooting_guide: String::new(),
            inline_documentation: HashMap::new(),
        }
    }

    /// Set architecture guide
    pub fn with_architecture_guide(mut self, guide: String) -> Self {
        self.architecture_guide = guide;
        self
    }

    /// Add feature guide
    pub fn add_feature_guide(mut self, feature_id: String, guide: String) -> Self {
        self.feature_guides.insert(feature_id, guide);
        self
    }

    /// Set security guide
    pub fn with_security_guide(mut self, guide: String) -> Self {
        self.security_guide = guide;
        self
    }

    /// Set compliance guide
    pub fn with_compliance_guide(mut self, guide: String) -> Self {
        self.compliance_guide = guide;
        self
    }

    /// Set deployment guide
    pub fn with_deployment_guide(mut self, guide: String) -> Self {
        self.deployment_guide = guide;
        self
    }

    /// Set operations guide
    pub fn with_operations_guide(mut self, guide: String) -> Self {
        self.operations_guide = guide;
        self
    }

    /// Set troubleshooting guide
    pub fn with_troubleshooting_guide(mut self, guide: String) -> Self {
        self.troubleshooting_guide = guide;
        self
    }

    /// Add inline documentation
    pub fn add_inline_documentation(mut self, key: String, doc: String) -> Self {
        self.inline_documentation.insert(key, doc);
        self
    }

    /// Validate documentation completeness
    pub fn validate(&self) -> Result<(), String> {
        if self.architecture_guide.is_empty() {
            return Err("Architecture guide cannot be empty".to_string());
        }

        if self.security_guide.is_empty() {
            return Err("Security guide cannot be empty".to_string());
        }

        if self.compliance_guide.is_empty() {
            return Err("Compliance guide cannot be empty".to_string());
        }

        if self.deployment_guide.is_empty() {
            return Err("Deployment guide cannot be empty".to_string());
        }

        if self.operations_guide.is_empty() {
            return Err("Operations guide cannot be empty".to_string());
        }

        if self.troubleshooting_guide.is_empty() {
            return Err("Troubleshooting guide cannot be empty".to_string());
        }

        Ok(())
    }

    /// Get all documentation sections
    pub fn get_all_sections(&self) -> Vec<(&str, &str)> {
        vec![
            ("architecture", &self.architecture_guide),
            ("security", &self.security_guide),
            ("compliance", &self.compliance_guide),
            ("deployment", &self.deployment_guide),
            ("operations", &self.operations_guide),
            ("troubleshooting", &self.troubleshooting_guide),
        ]
    }
}

impl Default for EnterpriseDocumentation {
    fn default() -> Self {
        Self::new()
    }
}

/// Documentation generator configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentationGeneratorConfig {
    /// Project name
    pub project_name: String,

    /// Technology stack description
    pub technology_stack: String,

    /// Enabled features
    pub enabled_features: Vec<String>,

    /// Organization name
    pub organization_name: String,

    /// Compliance frameworks
    pub compliance_frameworks: Vec<String>,

    /// Include deployment guide
    pub include_deployment_guide: bool,

    /// Include operations guide
    pub include_operations_guide: bool,

    /// Include troubleshooting guide
    pub include_troubleshooting_guide: bool,
}

impl DocumentationGeneratorConfig {
    /// Create new documentation generator configuration
    pub fn new(project_name: impl Into<String>, technology_stack: impl Into<String>) -> Self {
        DocumentationGeneratorConfig {
            project_name: project_name.into(),
            technology_stack: technology_stack.into(),
            enabled_features: Vec::new(),
            organization_name: String::new(),
            compliance_frameworks: Vec::new(),
            include_deployment_guide: true,
            include_operations_guide: true,
            include_troubleshooting_guide: true,
        }
    }

    /// Add enabled feature
    pub fn with_feature(mut self, feature: impl Into<String>) -> Self {
        self.enabled_features.push(feature.into());
        self
    }

    /// Set organization name
    pub fn with_organization(mut self, org: impl Into<String>) -> Self {
        self.organization_name = org.into();
        self
    }

    /// Add compliance framework
    pub fn with_compliance_framework(mut self, framework: impl Into<String>) -> Self {
        self.compliance_frameworks.push(framework.into());
        self
    }

    /// Validate configuration
    pub fn validate(&self) -> Result<(), String> {
        if self.project_name.is_empty() {
            return Err("Project name cannot be empty".to_string());
        }

        if self.technology_stack.is_empty() {
            return Err("Technology stack cannot be empty".to_string());
        }

        Ok(())
    }
}

/// Documentation generator
pub struct DocumentationGenerator;

impl DocumentationGenerator {
    /// Generate architecture guide
    pub fn generate_architecture_guide(config: &DocumentationGeneratorConfig) -> String {
        format!(
            r#"# Architecture Guide

## Overview

This document describes the architecture of the {} project built with {}.

## Project Structure

The project follows a layered architecture pattern with clear separation of concerns:

- **Domain Layer**: Core business logic and domain models
- **Application Layer**: Use cases and application services
- **Infrastructure Layer**: External integrations and persistence
- **Interface Layer**: API endpoints and user interfaces

## Technology Stack

- **Framework**: {}
- **Organization**: {}

## Enabled Features

The following enterprise features are enabled in this project:

{}

## Design Principles

1. **Separation of Concerns**: Each layer has distinct responsibilities
2. **Dependency Inversion**: High-level modules depend on abstractions
3. **Single Responsibility**: Each component has one reason to change
4. **Open/Closed Principle**: Open for extension, closed for modification

## Directory Structure

```
src/
├── domain/              # Domain models and business logic
├── application/         # Use cases and application services
├── infrastructure/      # External integrations
├── interfaces/          # API endpoints and controllers
└── config/             # Configuration and setup
```

## Data Flow

1. User request enters through Interface Layer
2. Application Layer processes the request
3. Domain Layer executes business logic
4. Infrastructure Layer handles persistence and external calls
5. Response flows back through the layers

## Scalability Considerations

- Stateless design enables horizontal scaling
- Database connection pooling for efficient resource usage
- Caching strategies for frequently accessed data
- Asynchronous processing for long-running operations

## Security Architecture

- Authentication at the interface layer
- Authorization checks in application and domain layers
- Encryption for sensitive data in transit and at rest
- Audit logging for compliance and troubleshooting
"#,
            config.project_name,
            config.technology_stack,
            config.technology_stack,
            config.organization_name,
            config
                .enabled_features
                .iter()
                .map(|f| format!("- {}", f))
                .collect::<Vec<_>>()
                .join("\n")
        )
    }

    /// Generate feature guide
    pub fn generate_feature_guide(feature_name: &str, feature_description: &str) -> String {
        format!(
            r#"# {} Feature Guide

## Overview

{}

## Configuration

This feature can be configured through environment variables and configuration files.

### Environment Variables

- `{}_ENABLED`: Enable/disable this feature (default: true)
- `{}_CONFIG`: Path to feature configuration file

### Configuration File

Create a configuration file for this feature:

```yaml
{}:
  enabled: true
  # Feature-specific configuration
```

## Usage

### Basic Usage

```
// Example usage of this feature
```

### Advanced Configuration

For advanced configuration options, see the [Security Guide](./SECURITY.md).

## Best Practices

1. Always validate configuration on startup
2. Use environment variables for sensitive data
3. Log feature initialization and errors
4. Monitor feature performance metrics

## Troubleshooting

If you encounter issues with this feature:

1. Check that the feature is enabled
2. Verify configuration is correct
3. Review logs for error messages
4. See the [Troubleshooting Guide](./TROUBLESHOOTING.md)

## Support

For additional support, refer to the main documentation or contact your administrator.
"#,
            feature_name,
            feature_description,
            feature_name.to_uppercase(),
            feature_name.to_uppercase(),
            feature_name.to_lowercase()
        )
    }

    /// Generate security guide
    pub fn generate_security_guide(config: &DocumentationGeneratorConfig) -> String {
        format!(
            r#"# Security Guide

## Overview

This guide covers security best practices and configurations for the {} project at {}.

## Authentication

### OAuth2 Configuration

The project uses OAuth2 for authentication. Configure the following:

```yaml
oauth2:
  provider: "your-provider"
  client_id: "$OAUTH2_CLIENT_ID"
  client_secret: "$OAUTH2_CLIENT_SECRET"
  redirect_uri: "https://your-domain/callback"
```

### JWT Tokens

JWT tokens are used for API authentication:

- Token expiration: 1 hour
- Refresh token expiration: 7 days
- Algorithm: HS256

## Authorization

Role-based access control (RBAC) is implemented:

- **Admin**: Full system access
- **User**: Standard user permissions
- **Guest**: Limited read-only access

## Data Protection

### Encryption

- **In Transit**: TLS 1.3 for all communications
- **At Rest**: AES-256 for sensitive data
- **Key Management**: Rotate keys every 90 days

### Sensitive Data

Never log or expose:
- Passwords
- API keys
- Personal information
- Financial data

## Secrets Management

Store secrets in environment variables or a secrets manager:

```bash
export DATABASE_PASSWORD="secure-password"
export API_KEY="your-api-key"
```

## Security Headers

The following security headers are configured:

- X-Frame-Options: DENY
- X-Content-Type-Options: nosniff
- Content-Security-Policy: default-src 'self'
- Strict-Transport-Security: max-age=31536000

## Compliance Frameworks

The following compliance frameworks are supported:

{}

## Audit Logging

All security-relevant events are logged:

- Authentication attempts
- Authorization failures
- Data access
- Configuration changes
- Administrative actions

## Incident Response

In case of a security incident:

1. Isolate affected systems
2. Collect evidence and logs
3. Notify security team
4. Implement remediation
5. Document lessons learned

## Security Checklist

- [ ] Change default credentials
- [ ] Enable HTTPS/TLS
- [ ] Configure firewall rules
- [ ] Set up monitoring and alerts
- [ ] Review access logs regularly
- [ ] Keep dependencies updated
- [ ] Perform security testing
- [ ] Document security procedures
"#,
            config.project_name,
            config.organization_name,
            config
                .compliance_frameworks
                .iter()
                .map(|f| format!("- {}", f))
                .collect::<Vec<_>>()
                .join("\n")
        )
    }

    /// Generate compliance guide
    pub fn generate_compliance_guide(config: &DocumentationGeneratorConfig) -> String {
        format!(
            r#"# Compliance Guide

## Overview

This guide covers compliance requirements and configurations for the {} project at {}.

## Compliance Frameworks

The project is configured to comply with the following frameworks:

{}

## Audit Logging

Comprehensive audit logging is enabled to track:

- User authentication and authorization
- Data access and modifications
- System configuration changes
- Administrative actions
- Security events

### Audit Log Format

```json
{{
  "timestamp": "2024-01-01T00:00:00Z",
  "event_type": "user_login",
  "user_id": "user-123",
  "action": "login",
  "result": "success",
  "ip_address": "192.168.1.1"
}}
```

## Data Protection

### Data Classification

- **Public**: No restrictions
- **Internal**: Limited to organization
- **Confidential**: Restricted access
- **Restricted**: Highly sensitive data

### Data Retention

- Audit logs: 7 years
- User data: As per user request
- Temporary data: 30 days

### Data Deletion

Data is securely deleted using:
- Cryptographic erasure
- Physical destruction for backups
- Verified deletion procedures

## Access Control

### Role-Based Access Control

- Principle of least privilege
- Regular access reviews
- Segregation of duties
- Emergency access procedures

### Multi-Factor Authentication

- Required for administrative access
- Supported methods: TOTP, SMS, Hardware keys
- Backup codes for account recovery

## Incident Management

### Incident Response Plan

1. **Detection**: Monitor for security incidents
2. **Response**: Activate incident response team
3. **Investigation**: Determine scope and impact
4. **Remediation**: Fix vulnerabilities
5. **Recovery**: Restore normal operations
6. **Lessons Learned**: Document and improve

### Breach Notification

In case of a data breach:
- Notify affected parties within 72 hours
- Provide details of the breach
- Offer remediation assistance
- Document the incident

## Compliance Checklist

- [ ] Audit logging enabled
- [ ] Access controls configured
- [ ] Data encryption enabled
- [ ] Backup procedures in place
- [ ] Incident response plan documented
- [ ] Regular compliance audits scheduled
- [ ] Staff training completed
- [ ] Documentation up to date
"#,
            config.project_name,
            config.organization_name,
            config
                .compliance_frameworks
                .iter()
                .map(|f| format!("- {}", f))
                .collect::<Vec<_>>()
                .join("\n")
        )
    }

    /// Generate deployment guide
    pub fn generate_deployment_guide(config: &DocumentationGeneratorConfig) -> String {
        format!(
            r#"# Deployment Guide

## Overview

This guide covers deployment procedures for the {} project built with {}.

## Prerequisites

- Docker and Docker Compose installed
- Kubernetes cluster (for production)
- Environment variables configured
- Database initialized

## Development Deployment

### Local Setup

1. Clone the repository
2. Install dependencies
3. Configure environment variables
4. Run database migrations
5. Start the application

```bash
# Install dependencies
npm install

# Configure environment
cp .env.example .env

# Run migrations
npm run migrate

# Start development server
npm run dev
```

## Staging Deployment

### Docker Deployment

```bash
# Build Docker image
docker build -t {}-staging .

# Run container
docker run -p 8080:8080 {}-staging
```

### Docker Compose

```bash
# Start services
docker-compose -f docker-compose.staging.yml up -d

# View logs
docker-compose logs -f
```

## Production Deployment

### Kubernetes Deployment

```bash
# Apply configuration
kubectl apply -f k8s/

# Check deployment status
kubectl get deployments

# View logs
kubectl logs -f deployment/{}
```

### Environment Configuration

Set the following environment variables:

- `NODE_ENV=production`
- `DATABASE_URL=<production-database>`
- `API_KEY=<production-api-key>`
- `LOG_LEVEL=info`

## Health Checks

The application exposes health check endpoints:

- `/health`: Basic health check
- `/health/ready`: Readiness probe
- `/health/live`: Liveness probe

## Monitoring

### Metrics

Prometheus metrics are available at `/metrics`

### Logging

Logs are sent to:
- Console (development)
- ELK Stack (production)

### Tracing

Distributed tracing is enabled via Jaeger

## Rollback Procedures

If deployment fails:

```bash
# Kubernetes rollback
kubectl rollout undo deployment/{}

# Docker rollback
docker run -p 8080:8080 <previous-image>
```

## Deployment Checklist

- [ ] All tests passing
- [ ] Environment variables configured
- [ ] Database migrations completed
- [ ] Backups created
- [ ] Monitoring configured
- [ ] Health checks passing
- [ ] Load balancer configured
- [ ] SSL certificates valid
"#,
            config.project_name,
            config.technology_stack,
            config.project_name,
            config.project_name,
            config.project_name,
            config.project_name
        )
    }

    /// Generate operations guide
    pub fn generate_operations_guide(config: &DocumentationGeneratorConfig) -> String {
        format!(
            r#"# Operations Guide

## Overview

This guide covers operational procedures for the {} project.

## System Monitoring

### Key Metrics

Monitor the following metrics:

- CPU usage: < 80%
- Memory usage: < 85%
- Disk space: > 10% free
- Response time: < 500ms (p95)
- Error rate: < 1%

### Alerting

Configure alerts for:

- High CPU usage (> 80%)
- High memory usage (> 85%)
- Low disk space (< 10%)
- High error rate (> 1%)
- Service unavailability

## Maintenance

### Regular Tasks

- **Daily**: Review logs and alerts
- **Weekly**: Check disk space and backups
- **Monthly**: Review performance metrics
- **Quarterly**: Security audit
- **Annually**: Disaster recovery drill

### Database Maintenance

```bash
# Backup database
pg_dump database > backup.sql

# Optimize database
VACUUM ANALYZE;

# Check database health
SELECT * FROM pg_stat_database;
```

### Log Management

- Rotate logs daily
- Archive logs after 30 days
- Delete logs after 1 year
- Monitor log disk usage

## Troubleshooting

### Common Issues

#### High CPU Usage

1. Check running processes
2. Review application logs
3. Analyze slow queries
4. Scale horizontally if needed

#### Memory Leaks

1. Monitor memory over time
2. Check for unclosed connections
3. Review application code
4. Restart service if necessary

#### Database Issues

1. Check database connectivity
2. Review query performance
3. Check disk space
4. Review error logs

## Backup and Recovery

### Backup Strategy

- **Frequency**: Daily
- **Retention**: 30 days
- **Location**: Off-site storage
- **Verification**: Weekly restore test

### Recovery Procedures

```bash
# Restore from backup
psql database < backup.sql

# Verify data integrity
SELECT COUNT(*) FROM tables;
```

## Performance Tuning

### Database Optimization

- Create indexes on frequently queried columns
- Analyze query execution plans
- Archive old data
- Partition large tables

### Application Optimization

- Enable caching
- Optimize database queries
- Use connection pooling
- Implement rate limiting

## Operations Checklist

- [ ] Monitoring configured
- [ ] Alerts configured
- [ ] Backup procedures in place
- [ ] Recovery procedures tested
- [ ] Documentation up to date
- [ ] Team trained on procedures
- [ ] Runbooks created
- [ ] Escalation procedures defined
"#,
            config.project_name
        )
    }

    /// Generate troubleshooting guide
    pub fn generate_troubleshooting_guide(config: &DocumentationGeneratorConfig) -> String {
        format!(
            r#"# Troubleshooting Guide

## Overview

This guide helps troubleshoot common issues with the {} project.

## Common Issues

### Application Won't Start

**Symptoms**: Application fails to start or crashes immediately

**Solutions**:

1. Check environment variables are set
2. Verify database connection
3. Check port availability
4. Review application logs

```bash
# Check logs
tail -f logs/application.log

# Check port
lsof -i :8080

# Verify database
psql -c "SELECT 1"
```

### High Memory Usage

**Symptoms**: Memory usage continuously increases

**Solutions**:

1. Check for memory leaks
2. Review application logs
3. Monitor process memory
4. Restart service if necessary

```bash
# Monitor memory
watch -n 1 'ps aux | grep application'

# Check for leaks
jmap -histo:live <pid>
```

### Database Connection Issues

**Symptoms**: Cannot connect to database

**Solutions**:

1. Verify database is running
2. Check connection string
3. Verify credentials
4. Check firewall rules

```bash
# Test connection
psql -h localhost -U user -d database

# Check database status
systemctl status postgresql
```

### Slow Response Times

**Symptoms**: API responses are slow

**Solutions**:

1. Check database query performance
2. Review application logs
3. Check system resources
4. Analyze slow queries

```bash
# Enable query logging
SET log_min_duration_statement = 1000;

# Analyze slow queries
EXPLAIN ANALYZE SELECT ...;
```

### High Error Rate

**Symptoms**: Many requests are failing

**Solutions**:

1. Check application logs
2. Verify external service connectivity
3. Check rate limiting
4. Review recent changes

```bash
# Check error logs
grep ERROR logs/application.log

# Check error rate
curl http://localhost:8080/metrics | grep error_rate
```

## Debugging

### Enable Debug Logging

```yaml
logging:
  level: DEBUG
  format: json
```

### Common Log Patterns

- `ERROR`: Critical errors requiring attention
- `WARN`: Warnings about potential issues
- `INFO`: Informational messages
- `DEBUG`: Detailed debugging information

### Correlation IDs

All requests include correlation IDs for tracing:

```
X-Correlation-ID: abc-123-def-456
```

Use this ID to trace requests through logs.

## Performance Analysis

### Profiling

```bash
# CPU profiling
go tool pprof http://localhost:6060/debug/pprof/profile

# Memory profiling
go tool pprof http://localhost:6060/debug/pprof/heap
```

### Metrics

Access metrics at `/metrics`:

```bash
curl http://localhost:8080/metrics
```

## Getting Help

### Support Channels

- Documentation: See README.md
- Issues: GitHub Issues
- Email: support@example.com
- Slack: #support channel

### Information to Provide

When reporting issues, include:

1. Error message and stack trace
2. Steps to reproduce
3. Environment details
4. Recent changes
5. Relevant logs
6. Correlation ID

## Troubleshooting Checklist

- [ ] Checked logs
- [ ] Verified configuration
- [ ] Checked system resources
- [ ] Verified external dependencies
- [ ] Reviewed recent changes
- [ ] Tested in isolation
- [ ] Collected diagnostic data
- [ ] Contacted support if needed
"#,
            config.project_name
        )
    }

    /// Generate complete documentation
    pub fn generate(config: &DocumentationGeneratorConfig) -> Result<EnterpriseDocumentation, String> {
        config.validate()?;

        let mut docs = EnterpriseDocumentation::new();

        // Generate all guides
        docs = docs.with_architecture_guide(Self::generate_architecture_guide(config));
        docs = docs.with_security_guide(Self::generate_security_guide(config));
        docs = docs.with_compliance_guide(Self::generate_compliance_guide(config));

        if config.include_deployment_guide {
            docs = docs.with_deployment_guide(Self::generate_deployment_guide(config));
        }

        if config.include_operations_guide {
            docs = docs.with_operations_guide(Self::generate_operations_guide(config));
        }

        if config.include_troubleshooting_guide {
            docs = docs.with_troubleshooting_guide(Self::generate_troubleshooting_guide(config));
        }

        // Generate feature guides
        for feature in &config.enabled_features {
            let guide = Self::generate_feature_guide(feature, "Enterprise feature");
            docs = docs.add_feature_guide(feature.clone(), guide);
        }

        // Validate documentation
        docs.validate()?;

        Ok(docs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_enterprise_documentation_creation() {
        let docs = EnterpriseDocumentation::new();
        assert!(docs.architecture_guide.is_empty());
        assert!(docs.feature_guides.is_empty());
    }

    #[test]
    fn test_enterprise_documentation_with_guides() {
        let docs = EnterpriseDocumentation::new()
            .with_architecture_guide("Architecture content".to_string())
            .with_security_guide("Security content".to_string())
            .with_compliance_guide("Compliance content".to_string())
            .with_deployment_guide("Deployment content".to_string())
            .with_operations_guide("Operations content".to_string())
            .with_troubleshooting_guide("Troubleshooting content".to_string());

        assert!(!docs.architecture_guide.is_empty());
        assert!(!docs.security_guide.is_empty());
        assert!(!docs.compliance_guide.is_empty());
        assert!(!docs.deployment_guide.is_empty());
        assert!(!docs.operations_guide.is_empty());
        assert!(!docs.troubleshooting_guide.is_empty());
    }

    #[test]
    fn test_documentation_generator_config_creation() {
        let config = DocumentationGeneratorConfig::new("MyProject", "Spring Boot");
        assert_eq!(config.project_name, "MyProject");
        assert_eq!(config.technology_stack, "Spring Boot");
    }

    #[test]
    fn test_documentation_generator_config_validation() {
        let config = DocumentationGeneratorConfig::new("MyProject", "Spring Boot");
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_documentation_generator_config_validation_empty_project() {
        let config = DocumentationGeneratorConfig::new("", "Spring Boot");
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_generate_architecture_guide() {
        let config = DocumentationGeneratorConfig::new("MyProject", "Spring Boot");
        let guide = DocumentationGenerator::generate_architecture_guide(&config);
        assert!(guide.contains("MyProject"));
        assert!(guide.contains("Spring Boot"));
        assert!(guide.contains("Architecture"));
    }

    #[test]
    fn test_generate_security_guide() {
        let config = DocumentationGeneratorConfig::new("MyProject", "Spring Boot");
        let guide = DocumentationGenerator::generate_security_guide(&config);
        assert!(guide.contains("MyProject"));
        assert!(guide.contains("Security"));
        assert!(guide.contains("Authentication"));
    }

    #[test]
    fn test_generate_compliance_guide() {
        let config = DocumentationGeneratorConfig::new("MyProject", "Spring Boot");
        let guide = DocumentationGenerator::generate_compliance_guide(&config);
        assert!(guide.contains("MyProject"));
        assert!(guide.contains("Compliance"));
        assert!(guide.contains("Audit"));
    }

    #[test]
    fn test_generate_deployment_guide() {
        let config = DocumentationGeneratorConfig::new("MyProject", "Spring Boot");
        let guide = DocumentationGenerator::generate_deployment_guide(&config);
        assert!(guide.contains("MyProject"));
        assert!(guide.contains("Deployment"));
        assert!(guide.contains("Docker"));
    }

    #[test]
    fn test_generate_operations_guide() {
        let config = DocumentationGeneratorConfig::new("MyProject", "Spring Boot");
        let guide = DocumentationGenerator::generate_operations_guide(&config);
        assert!(guide.contains("MyProject"));
        assert!(guide.contains("Operations"));
        assert!(guide.contains("Monitoring"));
    }

    #[test]
    fn test_generate_troubleshooting_guide() {
        let config = DocumentationGeneratorConfig::new("MyProject", "Spring Boot");
        let guide = DocumentationGenerator::generate_troubleshooting_guide(&config);
        assert!(guide.contains("MyProject"));
        assert!(guide.contains("Troubleshooting"));
        assert!(guide.contains("Common Issues"));
    }

    #[test]
    fn test_generate_feature_guide() {
        let guide = DocumentationGenerator::generate_feature_guide("Authentication", "OAuth2 authentication");
        assert!(guide.contains("Authentication"));
        assert!(guide.contains("OAuth2 authentication"));
    }

    #[test]
    fn test_documentation_generator_generate() {
        let config = DocumentationGeneratorConfig::new("MyProject", "Spring Boot")
            .with_feature("Authentication")
            .with_feature("Audit Logging");

        let result = DocumentationGenerator::generate(&config);
        assert!(result.is_ok());

        let docs = result.unwrap();
        assert!(!docs.architecture_guide.is_empty());
        assert!(!docs.security_guide.is_empty());
        assert!(!docs.compliance_guide.is_empty());
        assert_eq!(docs.feature_guides.len(), 2);
    }

    #[test]
    fn test_documentation_validation() {
        let docs = EnterpriseDocumentation::new()
            .with_architecture_guide("Architecture".to_string())
            .with_security_guide("Security".to_string())
            .with_compliance_guide("Compliance".to_string())
            .with_deployment_guide("Deployment".to_string())
            .with_operations_guide("Operations".to_string())
            .with_troubleshooting_guide("Troubleshooting".to_string());

        assert!(docs.validate().is_ok());
    }

    #[test]
    fn test_documentation_validation_missing_guide() {
        let docs = EnterpriseDocumentation::new()
            .with_architecture_guide("Architecture".to_string())
            .with_security_guide("Security".to_string());

        assert!(docs.validate().is_err());
    }
}
