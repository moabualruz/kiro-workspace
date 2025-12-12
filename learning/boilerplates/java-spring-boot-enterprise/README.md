# Enterprise Spring Boot Boilerplate

A production-ready Spring Boot boilerplate with built-in enterprise-grade features including security, compliance, monitoring, and multi-tenancy support.

## Features

### Security
- OAuth2/OIDC authentication
- Role-based access control (RBAC)
- AES-256 encryption for sensitive data
- Secrets management integration
- JWT token handling
- CORS and CSRF protection

### Compliance
- Comprehensive audit logging
- Data protection and PII detection
- Regulatory compliance framework support (HIPAA, GDPR, SOC2)
- Data retention policies
- Encryption at rest and in transit

### Monitoring & Observability
- Structured JSON logging with correlation IDs
- Prometheus metrics collection
- Distributed tracing with Jaeger
- Health checks and readiness probes
- Performance monitoring

### Multi-Tenancy
- Database-level tenant isolation
- Row-level security (RLS)
- Per-tenant configuration
- Tenant-aware audit logging
- Custom domain support

## Project Structure

```
src/
├── main/
│   ├── java/
│   │   └── com/example/
│   │       ├── config/
│   │       │   ├── security/
│   │       │   ├── compliance/
│   │       │   ├── monitoring/
│   │       │   └── multi_tenancy/
│   │       ├── domain/
│   │       ├── application/
│   │       ├── infrastructure/
│   │       └── interfaces/
│   └── resources/
│       ├── application.yml
│       ├── application-security.yml
│       ├── application-compliance.yml
│       ├── application-monitoring.yml
│       └── application-multi-tenancy.yml
└── test/
    ├── java/
    └── resources/
```

## Quick Start

### Prerequisites
- Java 11+
- Maven 3.6+
- Docker & Docker Compose (optional)

### Build

```bash
mvn clean package
```

### Run

```bash
mvn spring-boot:run
```

### Docker

```bash
docker-compose up
```

## Configuration

### Security Configuration

Edit `src/main/resources/application-security.yml`:

```yaml
security:
  authentication:
    provider: oauth2
    timeout: 30000
  authorization:
    model: rbac
    cache_enabled: true
  encryption:
    algorithm: AES-256
    key_rotation_days: 90
```

### Compliance Configuration

Edit `src/main/resources/application-compliance.yml`:

```yaml
compliance:
  audit:
    enabled: true
    retention_days: 365
  data_protection:
    pii_detection: true
    encryption_at_rest: true
    encryption_in_transit: true
  frameworks:
    - HIPAA
    - GDPR
    - SOC2
```

### Monitoring Configuration

Edit `src/main/resources/application-monitoring.yml`:

```yaml
monitoring:
  logging:
    format: json
    level: INFO
    include_correlation_id: true
  metrics:
    enabled: true
    interval_seconds: 60
  tracing:
    enabled: true
    sample_rate: 0.1
```

### Multi-Tenancy Configuration

Edit `src/main/resources/application-multi-tenancy.yml`:

```yaml
multi_tenancy:
  isolation:
    strategy: database
    enforce_row_level_security: true
  per_tenant:
    custom_domains: true
    custom_branding: true
    feature_flags: true
```

## API Documentation

API documentation is available at `/swagger-ui.html` when the application is running.

## Testing

```bash
mvn test
```

## Deployment

### Kubernetes

```bash
kubectl apply -f k8s/
```

### Cloud Platforms

- AWS: See `docs/deployment/aws.md`
- Azure: See `docs/deployment/azure.md`
- GCP: See `docs/deployment/gcp.md`

## Documentation

- [Architecture Guide](docs/ARCHITECTURE.md)
- [Security Guide](docs/SECURITY.md)
- [Compliance Guide](docs/COMPLIANCE.md)
- [Deployment Guide](docs/DEPLOYMENT.md)
- [Operations Guide](docs/OPERATIONS.md)

## Support

For issues and questions, please refer to the documentation or contact the development team.

## License

This boilerplate is provided as-is for enterprise use.
