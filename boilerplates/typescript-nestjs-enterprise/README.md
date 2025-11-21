# Enterprise NestJS Boilerplate

A production-ready NestJS boilerplate with built-in enterprise-grade features including security, compliance, monitoring, and multi-tenancy support.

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
│   ├── security/
│   ├── compliance/
│   ├── monitoring/
│   └── multi-tenancy/
├── domain/
│   ├── entities/
│   ├── repositories/
│   └── services/
├── application/
│   ├── dto/
│   ├── services/
│   └── use-cases/
├── infrastructure/
│   ├── database/
│   ├── cache/
│   └── external-services/
├── interfaces/
│   ├── controllers/
│   ├── guards/
│   └── interceptors/
└── app.module.ts
```

## Quick Start

### Prerequisites
- Node.js 16+
- npm or yarn
- Docker & Docker Compose (optional)

### Installation

```bash
npm install
```

### Development

```bash
npm run start:dev
```

### Build

```bash
npm run build
```

### Production

```bash
npm run start:prod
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
NODE_ENV=development
APP_NAME=enterprise-nestjs
APP_PORT=3000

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
JAEGER_SERVICE_NAME=enterprise-nestjs

# Multi-Tenancy
MULTI_TENANCY_ENABLED=true
TENANT_HEADER_NAME=X-Tenant-ID
```

### Security Configuration

Edit `src/config/security/security.config.ts`:

```typescript
export const securityConfig = {
  authentication: {
    provider: 'jwt',
    timeout: 30000,
  },
  authorization: {
    model: 'rbac',
    cacheEnabled: true,
  },
  encryption: {
    algorithm: 'aes-256-cbc',
    keyRotationDays: 90,
  },
};
```

### Compliance Configuration

Edit `src/config/compliance/compliance.config.ts`:

```typescript
export const complianceConfig = {
  audit: {
    enabled: true,
    retentionDays: 365,
  },
  dataProtection: {
    piiDetection: true,
    encryptionAtRest: true,
  },
  frameworks: ['HIPAA', 'GDPR', 'SOC2'],
};
```

### Monitoring Configuration

Edit `src/config/monitoring/monitoring.config.ts`:

```typescript
export const monitoringConfig = {
  logging: {
    format: 'json',
    level: 'info',
  },
  metrics: {
    enabled: true,
    interval: 60000,
  },
  tracing: {
    enabled: true,
    sampleRate: 0.1,
  },
};
```

### Multi-Tenancy Configuration

Edit `src/config/multi-tenancy/multi-tenancy.config.ts`:

```typescript
export const multiTenancyConfig = {
  enabled: true,
  isolation: {
    strategy: 'database',
    enforceRowLevelSecurity: true,
  },
  perTenant: {
    customDomains: true,
    customBranding: true,
  },
};
```

## API Documentation

API documentation is available at `/api/docs` when the application is running.

## Testing

```bash
# Unit tests
npm run test

# Integration tests
npm run test:e2e

# Test coverage
npm run test:cov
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
