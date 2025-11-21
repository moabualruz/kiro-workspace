# Enterprise FastAPI Boilerplate

A production-ready FastAPI boilerplate with built-in enterprise-grade features including security, compliance, monitoring, and multi-tenancy support.

## Features

### Security
- JWT authentication with refresh tokens
- Role-based access control (RBAC)
- AES-256 encryption for sensitive data
- Secrets management integration
- CORS and CSRF protection
- Rate limiting and DDoS protection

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
├── config/
│   ├── security.py
│   ├── compliance.py
│   ├── monitoring.py
│   └── multi_tenancy.py
├── domain/
│   ├── entities/
│   ├── repositories/
│   └── services/
├── application/
│   ├── dto/
│   ├── services/
│   └── use_cases/
├── infrastructure/
│   ├── database/
│   ├── cache/
│   └── external_services/
├── interfaces/
│   ├── api/
│   ├── middleware/
│   └── dependencies/
├── main.py
└── app.py
```

## Quick Start

### Prerequisites
- Python 3.9+
- pip or poetry
- Docker & Docker Compose (optional)

### Installation

```bash
pip install -r requirements.txt
```

### Development

```bash
uvicorn src.main:app --reload
```

### Build

```bash
pip install -r requirements.txt
```

### Production

```bash
uvicorn src.main:app --host 0.0.0.0 --port 8000 --workers 4
```

### Docker

```bash
docker-compose up
```

## Configuration

### Environment Variables

Create a `.env` file in the root directory:

```env
# Application
ENVIRONMENT=development
APP_NAME=enterprise-fastapi
APP_PORT=8000

# Database
DATABASE_URL=postgresql://postgres:postgres@localhost:5432/enterprise_db
DATABASE_POOL_SIZE=10

# Security
JWT_SECRET=your-secret-key-change-in-production
JWT_EXPIRATION=86400
JWT_REFRESH_EXPIRATION=604800

# Encryption
ENCRYPTION_KEY=your-encryption-key-32-chars-long
ENCRYPTION_ALGORITHM=aes-256-cbc

# Vault
VAULT_URL=http://localhost:8200
VAULT_TOKEN=myroot

# Monitoring
JAEGER_ENDPOINT=http://localhost:14268/api/traces
JAEGER_SERVICE_NAME=enterprise-fastapi

# Multi-Tenancy
MULTI_TENANCY_ENABLED=true
TENANT_HEADER_NAME=X-Tenant-ID
```

### Security Configuration

Edit `src/config/security.py`:

```python
SECURITY_CONFIG = {
    'authentication': {
        'provider': 'jwt',
        'timeout': 30000,
    },
    'authorization': {
        'model': 'rbac',
        'cache_enabled': True,
    },
    'encryption': {
        'algorithm': 'aes-256-cbc',
        'key_rotation_days': 90,
    },
}
```

### Compliance Configuration

Edit `src/config/compliance.py`:

```python
COMPLIANCE_CONFIG = {
    'audit': {
        'enabled': True,
        'retention_days': 365,
    },
    'data_protection': {
        'pii_detection': True,
        'encryption_at_rest': True,
    },
    'frameworks': ['HIPAA', 'GDPR', 'SOC2'],
}
```

### Monitoring Configuration

Edit `src/config/monitoring.py`:

```python
MONITORING_CONFIG = {
    'logging': {
        'format': 'json',
        'level': 'info',
    },
    'metrics': {
        'enabled': True,
        'interval': 60,
    },
    'tracing': {
        'enabled': True,
        'sample_rate': 0.1,
    },
}
```

### Multi-Tenancy Configuration

Edit `src/config/multi_tenancy.py`:

```python
MULTI_TENANCY_CONFIG = {
    'enabled': True,
    'isolation': {
        'strategy': 'database',
        'enforce_row_level_security': True,
    },
    'per_tenant': {
        'custom_domains': True,
        'custom_branding': True,
    },
}
```

## API Documentation

API documentation is available at `/docs` (Swagger UI) or `/redoc` (ReDoc) when the application is running.

## Testing

```bash
# Run tests
pytest

# Run tests with coverage
pytest --cov=src

# Run specific test file
pytest tests/test_users.py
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
