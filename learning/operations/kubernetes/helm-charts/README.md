# Example Helm Charts for Microservices

This directory contains example Helm charts for deploying microservices to Kubernetes. These charts demonstrate best practices and can be used as templates for your own applications.

## Charts Included

### 1. Generic Microservice Chart

A reusable chart for deploying any microservice with common patterns:

```bash
helm install my-service ./microservice \
  --set image.repository=myregistry.azurecr.io/my-service \
  --set image.tag=1.0.0 \
  --set replicaCount=3
```

**Features**:

- Deployment with health checks
- Service and Ingress
- ConfigMap and Secret management
- HPA configuration
- Pod Disruption Budget
- Network Policies
- RBAC

### 2. Database Chart

Example chart for deploying PostgreSQL with persistence:

```bash
helm install postgres ./database \
  --set postgresql.auth.password=secretpassword \
  --set persistence.size=100Gi
```

**Features**:

- StatefulSet with persistent storage
- Backup and restore jobs
- Monitoring integration
- High availability setup

### 3. Cache Chart

Example chart for deploying Redis:

```bash
helm install redis ./cache \
  --set replicas=3 \
  --set persistence.enabled=true
```

**Features**:

- Redis cluster setup
- Persistence configuration
- Monitoring and alerting
- Backup strategies

## Chart Structure

Each chart follows the standard Helm structure:

```
chart-name/
├── Chart.yaml
├── values.yaml
├── values-dev.yaml
├── values-prod.yaml
├── templates/
│   ├── deployment.yaml
│   ├── service.yaml
│   ├── ingress.yaml
│   ├── configmap.yaml
│   ├── secret.yaml
│   ├── hpa.yaml
│   ├── pdb.yaml
│   ├── _helpers.tpl
│   └── NOTES.txt
├── tests/
│   └── test-connection.yaml
└── README.md
```

## Usage

### Install Chart

```bash
helm install release-name ./chart-name -f values-prod.yaml
```

### Upgrade Chart

```bash
helm upgrade release-name ./chart-name -f values-prod.yaml
```

### Uninstall Chart

```bash
helm uninstall release-name
```

### Lint Chart

```bash
helm lint ./chart-name
```

### Template Rendering

```bash
helm template release-name ./chart-name -f values-prod.yaml
```

## Customization

### Override Values

Create a custom values file:

```yaml
# my-values.yaml
replicaCount: 5
image:
  tag: "2.0.0"
resources:
  limits:
    cpu: 1000m
    memory: 1Gi
```

Install with custom values:

```bash
helm install my-release ./chart-name -f my-values.yaml
```

### Add Dependencies

Update `Chart.yaml`:

```yaml
dependencies:
  - name: postgresql
    version: "12.x.x"
    repository: https://charts.bitnami.com/bitnami
    condition: postgresql.enabled
```

Update dependencies:

```bash
helm dependency update ./chart-name
```

## Best Practices

1. **Use semantic versioning** for chart versions
2. **Document all values** in values.yaml
3. **Provide environment-specific values** (dev, staging, prod)
4. **Include health checks** in deployments
5. **Set resource requests and limits**
6. **Use init containers** for setup tasks
7. **Implement proper RBAC**
8. **Add monitoring and alerting**
9. **Test charts thoroughly**
10. **Keep charts DRY** - use helpers and templates

## Testing

### Lint Charts

```bash
helm lint ./microservice
```

### Validate Templates

```bash
helm template test ./microservice | kubectl apply --dry-run=client -f -
```

### Run Helm Tests

```bash
helm test my-release
```

## Publishing Charts

### Package Chart

```bash
helm package ./microservice
```

### Create Repository Index

```bash
helm repo index .
```

### Publish to Repository

```bash
# Upload packaged charts and index.yaml to your repository
aws s3 cp microservice-1.0.0.tgz s3://my-helm-repo/
aws s3 cp index.yaml s3://my-helm-repo/
```

### Add Repository

```bash
helm repo add myrepo https://my-helm-repo.s3.amazonaws.com
helm repo update
helm install my-release myrepo/microservice
```

## Troubleshooting

### Check Chart Syntax

```bash
helm lint ./chart-name --strict
```

### Debug Template Rendering

```bash
helm template my-release ./chart-name --debug
```

### Check Installed Release

```bash
helm get values my-release
helm get manifest my-release
```

### View Release History

```bash
helm history my-release
helm rollback my-release 1
```

## References

- [Helm Documentation](https://helm.sh/docs/)
- [Helm Best Practices](https://helm.sh/docs/chart_best_practices/)
- [Helm Hub](https://artifacthub.io/)
