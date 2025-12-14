# Enterprise Boilerplates — Deployment Guide

## Overview

This guide covers deploying enterprise boilerplate-generated projects to various environments including local development, Docker, Kubernetes, and cloud platforms.

## Table of Contents

1. [Local Development](#local-development)
2. [Docker Deployment](#docker-deployment)
3. [Kubernetes Deployment](#kubernetes-deployment)
4. [Cloud Platform Deployment](#cloud-platform-deployment)
5. [Configuration Management](#configuration-management)
6. [Monitoring and Observability](#monitoring-and-observability)
7. [Backup and Recovery](#backup-and-recovery)

## Local Development

### Prerequisites

**Required**:

- Java 21+ (for Spring Boot)
- Node.js 18+ (for NestJS)
- Python 3.10+ (for FastAPI)
- Rust 1.70+ (for Axum)
- Go 1.20+ (for Go Gin)
- Docker (for database)
- Git

### Setup Development Environment

**1. Clone Repository**:

```bash
git clone <repository-url>
cd <project-name>
```

**2. Install Dependencies**:

**Spring Boot**:

```bash
mvn clean install
```

**NestJS**:

```bash
npm install
```

**FastAPI**:

```bash
pip install -r requirements.txt
```

**Axum**:

```bash
cargo build
```

**Go Gin**:

```bash
go mod download
```

**3. Start Database**:

```bash
docker-compose up -d
```

**4. Run Migrations**:

**Spring Boot**:

```bash
mvn flyway:migrate
```

**NestJS**:

```bash
npm run typeorm migration:run
```

**FastAPI**:

```bash
alembic upgrade head
```

**5. Start Application**:

**Spring Boot**:

```bash
mvn spring-boot:run
```

**NestJS**:

```bash
npm run start:dev
```

**FastAPI**:

```bash
uvicorn main:app --reload
```

**Axum**:

```bash
cargo run
```

**Go Gin**:

```bash
go run main.go
```

**6. Verify Application**:

```bash
curl http://localhost:8080/health
```

### Environment Configuration

**Create .env file**:

```bash
# Database
DB_HOST=localhost
DB_PORT=5432
DB_NAME=mydb
DB_USER=postgres
DB_PASSWORD=postgres

# Authentication
JWT_SECRET=your-secret-key-here

# Application
APP_ENV=development
APP_DEBUG=true
LOG_LEVEL=DEBUG

# External Services
EXTERNAL_API_URL=https://api.example.com
EXTERNAL_API_KEY=your-api-key
```

**Load environment variables**:

```bash
# Linux/Mac
export $(cat .env | xargs)

# Windows
# Use .env file directly in IDE or set manually
```

## Docker Deployment

### Build Docker Image

**Build Image**:

```bash
docker build -t my-api:latest .
```

**Build with Tags**:

```bash
docker build -t my-api:latest -t my-api:1.0.0 .
```

**Build for Multiple Platforms**:

```bash
docker buildx build --platform linux/amd64,linux/arm64 -t my-api:latest .
```

### Run Docker Container

**Run Container**:

```bash
docker run -d \
  --name my-api \
  -p 8080:8080 \
  -e DB_HOST=postgres \
  -e DB_PASSWORD=postgres \
  -e JWT_SECRET=secret \
  my-api:latest
```

**Run with Docker Compose**:

```bash
docker-compose up -d
```

**docker-compose.yml Example**:

```yaml
version: '3.8'

services:
  api:
    build: .
    ports:
      - "8080:8080"
    environment:
      DB_HOST: postgres
      DB_PASSWORD: postgres
      JWT_SECRET: ${JWT_SECRET}
    depends_on:
      - postgres
    networks:
      - app-network

  postgres:
    image: postgres:15
    environment:
      POSTGRES_DB: mydb
      POSTGRES_PASSWORD: postgres
    volumes:
      - postgres_data:/var/lib/postgresql/data
    networks:
      - app-network

volumes:
  postgres_data:

networks:
  app-network:
```

### Push to Registry

**Push to Docker Hub**:

```bash
docker tag my-api:latest username/my-api:latest
docker push username/my-api:latest
```

**Push to AWS ECR**:

```bash
aws ecr get-login-password --region us-east-1 | docker login --username AWS --password-stdin 123456789.dkr.ecr.us-east-1.amazonaws.com

docker tag my-api:latest 123456789.dkr.ecr.us-east-1.amazonaws.com/my-api:latest
docker push 123456789.dkr.ecr.us-east-1.amazonaws.com/my-api:latest
```

## Kubernetes Deployment

### Prerequisites

- Kubernetes cluster (1.24+)
- kubectl configured
- Docker image in registry

### Create Kubernetes Manifests

**deployment.yaml**:

```yaml
apiVersion: apps/v1
kind: Deployment
metadata:
  name: my-api
  labels:
    app: my-api
spec:
  replicas: 3
  selector:
    matchLabels:
      app: my-api
  template:
    metadata:
      labels:
        app: my-api
    spec:
      containers:
      - name: api
        image: my-api:latest
        ports:
        - containerPort: 8080
        env:
        - name: DB_HOST
          valueFrom:
            configMapKeyRef:
              name: app-config
              key: db_host
        - name: DB_PASSWORD
          valueFrom:
            secretKeyRef:
              name: app-secrets
              key: db_password
        - name: JWT_SECRET
          valueFrom:
            secretKeyRef:
              name: app-secrets
              key: jwt_secret
        resources:
          requests:
            memory: "256Mi"
            cpu: "250m"
          limits:
            memory: "512Mi"
            cpu: "500m"
        livenessProbe:
          httpGet:
            path: /health
            port: 8080
          initialDelaySeconds: 30
          periodSeconds: 10
        readinessProbe:
          httpGet:
            path: /health
            port: 8080
          initialDelaySeconds: 5
          periodSeconds: 5
```

**service.yaml**:

```yaml
apiVersion: v1
kind: Service
metadata:
  name: my-api
spec:
  selector:
    app: my-api
  ports:
  - protocol: TCP
    port: 80
    targetPort: 8080
  type: LoadBalancer
```

**configmap.yaml**:

```yaml
apiVersion: v1
kind: ConfigMap
metadata:
  name: app-config
data:
  db_host: postgres.default.svc.cluster.local
  app_env: production
  log_level: INFO
```

**secret.yaml**:

```yaml
apiVersion: v1
kind: Secret
metadata:
  name: app-secrets
type: Opaque
stringData:
  db_password: your-secure-password
  jwt_secret: your-jwt-secret
```

### Deploy to Kubernetes

**Create Namespace**:

```bash
kubectl create namespace my-app
```

**Apply Manifests**:

```bash
kubectl apply -f configmap.yaml -n my-app
kubectl apply -f secret.yaml -n my-app
kubectl apply -f deployment.yaml -n my-app
kubectl apply -f service.yaml -n my-app
```

**Verify Deployment**:

```bash
kubectl get deployments -n my-app
kubectl get pods -n my-app
kubectl get services -n my-app
```

**Check Logs**:

```bash
kubectl logs -f deployment/my-api -n my-app
```

### Scale Deployment

**Scale Replicas**:

```bash
kubectl scale deployment my-api --replicas=5 -n my-app
```

**Auto-scaling**:

```yaml
apiVersion: autoscaling/v2
kind: HorizontalPodAutoscaler
metadata:
  name: my-api-hpa
spec:
  scaleTargetRef:
    apiVersion: apps/v1
    kind: Deployment
    name: my-api
  minReplicas: 2
  maxReplicas: 10
  metrics:
  - type: Resource
    resource:
      name: cpu
      target:
        type: Utilization
        averageUtilization: 70
```

## Cloud Platform Deployment

### AWS Deployment

**Deploy to ECS**:

```bash
# Create ECS cluster
aws ecs create-cluster --cluster-name my-app

# Register task definition
aws ecs register-task-definition --cli-input-json file://task-definition.json

# Create service
aws ecs create-service \
  --cluster my-app \
  --service-name my-api \
  --task-definition my-api:1 \
  --desired-count 3
```

**Deploy to EKS**:

```bash
# Create EKS cluster
eksctl create cluster --name my-app --region us-east-1

# Deploy application
kubectl apply -f deployment.yaml
```

### Azure Deployment

**Deploy to AKS**:

```bash
# Create AKS cluster
az aks create --resource-group my-rg --name my-aks --node-count 3

# Get credentials
az aks get-credentials --resource-group my-rg --name my-aks

# Deploy application
kubectl apply -f deployment.yaml
```

**Deploy to Container Instances**:

```bash
az container create \
  --resource-group my-rg \
  --name my-api \
  --image my-api:latest \
  --ports 8080 \
  --environment-variables DB_HOST=postgres DB_PASSWORD=secret
```

### Google Cloud Deployment

**Deploy to GKE**:

```bash
# Create GKE cluster
gcloud container clusters create my-app --zone us-central1-a

# Deploy application
kubectl apply -f deployment.yaml
```

**Deploy to Cloud Run**:

```bash
gcloud run deploy my-api \
  --image my-api:latest \
  --platform managed \
  --region us-central1 \
  --set-env-vars DB_HOST=postgres,DB_PASSWORD=secret
```

## Configuration Management

### Environment Variables

**Production Configuration**:

```bash
# Database
DB_HOST=prod-db.example.com
DB_PORT=5432
DB_NAME=mydb_prod
DB_USER=app_user
DB_PASSWORD=${DB_PASSWORD}  # From secrets manager

# Authentication
JWT_SECRET=${JWT_SECRET}  # From secrets manager
JWT_EXPIRATION=3600

# Application
APP_ENV=production
APP_DEBUG=false
LOG_LEVEL=INFO

# External Services
EXTERNAL_API_URL=https://api.example.com
EXTERNAL_API_KEY=${EXTERNAL_API_KEY}  # From secrets manager

# Monitoring
PROMETHEUS_ENABLED=true
JAEGER_ENABLED=true
JAEGER_ENDPOINT=http://jaeger:14268/api/traces
```

### Secrets Management

**AWS Secrets Manager**:

```bash
# Store secret
aws secretsmanager create-secret \
  --name my-app/db-password \
  --secret-string "your-password"

# Retrieve secret
aws secretsmanager get-secret-value \
  --secret-id my-app/db-password
```

**HashiCorp Vault**:

```bash
# Store secret
vault kv put secret/my-app/db password="your-password"

# Retrieve secret
vault kv get secret/my-app/db
```

### Configuration Files

**application-prod.yml**:

```yaml
spring:
  datasource:
    url: jdbc:postgresql://${DB_HOST}:${DB_PORT}/${DB_NAME}
    username: ${DB_USER}
    password: ${DB_PASSWORD}
  jpa:
    hibernate:
      ddl-auto: validate
    show-sql: false

logging:
  level:
    root: INFO
    com.example: INFO

management:
  endpoints:
    web:
      exposure:
        include: health,metrics,prometheus
  metrics:
    export:
      prometheus:
        enabled: true
```

## Monitoring and Observability

### Health Checks

**Configure Health Checks**:

```yaml
management:
  health:
    livenessState:
      enabled: true
    readinessState:
      enabled: true
  endpoint:
    health:
      show-details: when-authorized
```

**Check Health**:

```bash
curl http://localhost:8080/health
```

### Metrics Collection

**Enable Prometheus**:

```yaml
management:
  metrics:
    export:
      prometheus:
        enabled: true
  endpoints:
    web:
      exposure:
        include: metrics,prometheus
```

**Access Metrics**:

```bash
curl http://localhost:8080/metrics
curl http://localhost:8080/actuator/prometheus
```

### Distributed Tracing

**Configure Jaeger**:

```yaml
management:
  tracing:
    sampling:
      probability: 0.1
  otlp:
    tracing:
      endpoint: http://jaeger:4317
```

### Logging

**Configure Structured Logging**:

```yaml
logging:
  pattern:
    console: "%d{yyyy-MM-dd HH:mm:ss} - %msg%n"
  level:
    root: INFO
```

## Backup and Recovery

### Database Backup

**PostgreSQL Backup**:

```bash
# Full backup
pg_dump -h localhost -U postgres mydb > backup.sql

# Compressed backup
pg_dump -h localhost -U postgres mydb | gzip > backup.sql.gz

# Restore
psql -h localhost -U postgres mydb < backup.sql
```

**Automated Backups**:

```bash
# Daily backup script
#!/bin/bash
BACKUP_DIR="/backups"
DATE=$(date +%Y%m%d_%H%M%S)
pg_dump -h localhost -U postgres mydb | gzip > $BACKUP_DIR/backup_$DATE.sql.gz

# Keep only last 30 days
find $BACKUP_DIR -name "backup_*.sql.gz" -mtime +30 -delete
```

### Application Backup

**Backup Configuration**:

```bash
# Backup application files
tar -czf app_backup_$(date +%Y%m%d).tar.gz /app

# Backup to S3
aws s3 cp app_backup_$(date +%Y%m%d).tar.gz s3://my-backups/
```

### Disaster Recovery

**Recovery Procedure**:

1. **Restore Database**:

   ```bash
   psql -h localhost -U postgres mydb < backup.sql
   ```

2. **Restore Application**:

   ```bash
   tar -xzf app_backup_20240101.tar.gz -C /
   ```

3. **Verify Application**:

   ```bash
   curl http://localhost:8080/health
   ```

4. **Restore Data**:

   ```bash
   # Run migrations
   mvn flyway:migrate
   ```

## Rollback Procedures

### Kubernetes Rollback

**View Rollout History**:

```bash
kubectl rollout history deployment/my-api -n my-app
```

**Rollback to Previous Version**:

```bash
kubectl rollout undo deployment/my-api -n my-app
```

**Rollback to Specific Revision**:

```bash
kubectl rollout undo deployment/my-api --to-revision=2 -n my-app
```

### Docker Rollback

**Rollback to Previous Image**:

```bash
docker service update --image my-api:previous my-api
```

## Summary

**Deployment Options**:

- ✅ Local development
- ✅ Docker containers
- ✅ Kubernetes orchestration
- ✅ Cloud platforms (AWS, Azure, GCP)

**Key Considerations**:

- ✅ Configuration management
- ✅ Secrets management
- ✅ Monitoring and observability
- ✅ Backup and recovery
- ✅ Rollback procedures

**Best Practices**:

- ✅ Use environment variables for configuration
- ✅ Store secrets securely
- ✅ Enable health checks
- ✅ Implement monitoring
- ✅ Maintain backups
- ✅ Plan for disaster recovery

---

**Last Updated**: November 21, 2025
**Version**: 1.0.0

