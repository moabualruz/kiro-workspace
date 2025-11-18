# Sentry Self-Hosted Deployment Guide

## Overview

Sentry is an error tracking and performance monitoring platform. This guide covers self-hosted deployment for complete control over your data.

**Official Repository:** <https://github.com/getsentry/self-hosted>

## Prerequisites

- Docker 20.10.0+
- Docker Compose 2.0.0+
- 4 CPU cores minimum
- 8GB RAM minimum
- 20GB disk space minimum

## Installation

### 1. Clone Repository

```bash
git clone https://github.com/getsentry/self-hosted.git
cd self-hosted
```

### 2. Run Install Script

```bash
./install.sh
```

This script will:

- Generate secret keys
- Create initial configuration
- Build Docker images
- Create database schema
- Create superuser account

### 3. Start Sentry

```bash
docker-compose up -d
```

**Access Sentry:**

- URL: <http://localhost:9000>
- Login with credentials created during installation

## Configuration

### docker-compose.override.yml

```yaml
version: '3.8'

services:
  web:
    environment:
      # System settings
      SENTRY_SYSTEM_URL_PREFIX: 'https://sentry.example.com'
      SENTRY_SYSTEM_ADMIN_EMAIL: 'admin@example.com'
      
      # Email settings
      SENTRY_EMAIL_HOST: 'smtp.example.com'
      SENTRY_EMAIL_PORT: 587
      SENTRY_EMAIL_USER: 'sentry@example.com'
      SENTRY_EMAIL_PASSWORD: 'smtp_password'
      SENTRY_EMAIL_USE_TLS: 'true'
      SENTRY_SERVER_EMAIL: 'sentry@example.com'
      
      # GitHub OAuth
      SENTRY_GITHUB_APP_ID: 'your_github_app_id'
      SENTRY_GITHUB_API_SECRET: 'your_github_secret'
      
      # Slack integration
      SENTRY_SLACK_CLIENT_ID: 'your_slack_client_id'
      SENTRY_SLACK_CLIENT_SECRET: 'your_slack_secret'
      SENTRY_SLACK_VERIFICATION_TOKEN: 'your_slack_token'
    
    # Resource limits
    deploy:
      resources:
        limits:
          cpus: '2'
          memory: 4G
        reservations:
          cpus: '1'
          memory: 2G
  
  # Increase worker resources
  worker:
    deploy:
      replicas: 3
      resources:
        limits:
          cpus: '1'
          memory: 2G
  
  # Nginx reverse proxy
  nginx:
    ports:
      - "443:443"
    volumes:
      - ./nginx/ssl:/etc/nginx/ssl:ro
      - ./nginx/nginx.conf:/etc/nginx/nginx.conf:ro
```

### sentry.conf.py

```python
# Location: sentry/sentry.conf.py

from sentry.conf.server import *

# System settings
SENTRY_OPTIONS['system.url-prefix'] = 'https://sentry.example.com'
SENTRY_OPTIONS['system.admin-email'] = 'admin@example.com'

# Email configuration
SENTRY_OPTIONS['mail.backend'] = 'smtp'
SENTRY_OPTIONS['mail.host'] = 'smtp.example.com'
SENTRY_OPTIONS['mail.port'] = 587
SENTRY_OPTIONS['mail.username'] = 'sentry@example.com'
SENTRY_OPTIONS['mail.password'] = 'smtp_password'
SENTRY_OPTIONS['mail.use-tls'] = True
SENTRY_OPTIONS['mail.from'] = 'sentry@example.com'

# Redis configuration
SENTRY_OPTIONS['redis.clusters'] = {
    'default': {
        'hosts': {
            0: {
                'host': 'redis',
                'port': 6379,
                'password': '',
                'db': 0,
            }
        }
    }
}

# PostgreSQL configuration
DATABASES = {
    'default': {
        'ENGINE': 'sentry.db.postgres',
        'NAME': 'sentry',
        'USER': 'sentry',
        'PASSWORD': 'sentry_password',
        'HOST': 'postgres',
        'PORT': '5432',
        'AUTOCOMMIT': True,
        'ATOMIC_REQUESTS': False,
    }
}

# File storage (S3)
SENTRY_OPTIONS['filestore.backend'] = 's3'
SENTRY_OPTIONS['filestore.options'] = {
    'access_key': 'your_access_key',
    'secret_key': 'your_secret_key',
    'bucket_name': 'sentry-files',
    'region_name': 'us-east-1',
}

# Rate limiting
SENTRY_OPTIONS['system.rate-limit'] = 500

# Data retention
SENTRY_OPTIONS['system.event-retention-days'] = 90

# Performance monitoring
SENTRY_OPTIONS['performance.issues.all.problem-detection'] = 1.0
SENTRY_OPTIONS['performance.issues.n_plus_one_db.problem-creation'] = 1.0

# Multi-tenant configuration
SENTRY_FEATURES['organizations:multi-region'] = True
```

## Kubernetes Deployment

### Using Helm Chart

```bash
# Add Sentry Helm repository
helm repo add sentry https://sentry-kubernetes.github.io/charts
helm repo update

# Install Sentry
helm install sentry sentry/sentry \
  --namespace monitoring \
  --create-namespace \
  --set user.email=admin@example.com \
  --set user.password=admin_password \
  --set ingress.enabled=true \
  --set ingress.hostname=sentry.example.com
```

### Custom Values (values.yaml)

```yaml
user:
  email: admin@example.com
  password: admin_password

system:
  url: https://sentry.example.com
  adminEmail: admin@example.com

mail:
  backend: smtp
  host: smtp.example.com
  port: 587
  username: sentry@example.com
  password: smtp_password
  useTls: true
  from: sentry@example.com

filestore:
  backend: s3
  s3:
    accessKey: your_access_key
    secretKey: your_secret_key
    bucketName: sentry-files
    region: us-east-1

postgresql:
  enabled: true
  postgresqlUsername: sentry
  postgresqlPassword: sentry_password
  postgresqlDatabase: sentry
  persistence:
    enabled: true
    size: 50Gi

redis:
  enabled: true
  master:
    persistence:
      enabled: true
      size: 10Gi

web:
  replicas: 2
  resources:
    requests:
      cpu: 500m
      memory: 2Gi
    limits:
      cpu: 2000m
      memory: 4Gi

worker:
  replicas: 3
  resources:
    requests:
      cpu: 500m
      memory: 1Gi
    limits:
      cpu: 1000m
      memory: 2Gi

ingress:
  enabled: true
  hostname: sentry.example.com
  annotations:
    kubernetes.io/ingress.class: nginx
    cert-manager.io/cluster-issuer: letsencrypt-prod
  tls:
    - secretName: sentry-tls
      hosts:
        - sentry.example.com
```

## Backup and Restore

### Backup

```bash
# Backup PostgreSQL
docker-compose exec postgres pg_dump -U sentry sentry > sentry-backup-$(date +%Y%m%d).sql

# Backup Redis
docker-compose exec redis redis-cli SAVE
docker cp sentry_redis_1:/data/dump.rdb redis-backup-$(date +%Y%m%d).rdb

# Backup configuration
tar -czf sentry-config-$(date +%Y%m%d).tar.gz sentry/
```

### Restore

```bash
# Restore PostgreSQL
cat sentry-backup-20241115.sql | docker-compose exec -T postgres psql -U sentry sentry

# Restore Redis
docker cp redis-backup-20241115.rdb sentry_redis_1:/data/dump.rdb
docker-compose restart redis

# Restore configuration
tar -xzf sentry-config-20241115.tar.gz
```

## Monitoring

### Key Metrics

```promql
# Event ingestion rate
rate(sentry_events_total[5m])

# Error rate
rate(sentry_errors_total[5m])

# Queue size
sentry_queue_size

# Worker processing time
sentry_worker_processing_seconds
```

### Health Check

```bash
curl http://localhost:9000/_health/
```

## Upgrading

```bash
# Pull latest changes
cd self-hosted
git pull

# Run upgrade script
./install.sh --skip-user-creation

# Restart services
docker-compose down
docker-compose up -d
```

## Troubleshooting

### High Memory Usage

```yaml
# Reduce worker count
worker:
  replicas: 2

# Increase memory limits
worker:
  resources:
    limits:
      memory: 4G
```

### Slow Performance

```bash
# Check queue size
docker-compose exec redis redis-cli LLEN default

# Scale workers
docker-compose up -d --scale worker=5
```

## References

- [Sentry Self-Hosted Repository](https://github.com/getsentry/self-hosted)
- [Sentry Documentation](https://docs.sentry.io/product/sentry-basics/guides/getting-started/)
- [Sentry Helm Chart](https://github.com/sentry-kubernetes/charts)
