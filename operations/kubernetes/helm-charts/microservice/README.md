# Microservice Helm Chart

A reusable Helm chart for deploying microservices to Kubernetes with best practices.

## Features

- Deployment with configurable replicas
- Service and Ingress configuration
- Horizontal Pod Autoscaling (HPA)
- Pod Disruption Budget (PDB)
- Health checks (liveness and readiness probes)
- Resource requests and limits
- Security context configuration
- ConfigMap and Secret management
- Persistent volume support
- Network policies
- RBAC support

## Installation

### Basic Installation

```bash
helm install my-service . \
  --set image.repository=myregistry.azurecr.io/my-service \
  --set image.tag=1.0.0
```

### With Custom Values

```bash
helm install my-service . -f values-prod.yaml
```

### With Multiple Value Files

```bash
helm install my-service . \
  -f values.yaml \
  -f values-prod.yaml \
  -f my-custom-values.yaml
```

## Configuration

### Image Configuration

```yaml
image:
  repository: myregistry.azurecr.io/my-service
  tag: "1.0.0"
  pullPolicy: IfNotPresent
```

### Replica Configuration

```yaml
replicaCount: 3

autoscaling:
  enabled: true
  minReplicas: 2
  maxReplicas: 10
  targetCPUUtilizationPercentage: 70
```

### Service Configuration

```yaml
service:
  type: ClusterIP
  port: 80
  targetPort: 8080
```

### Ingress Configuration

```yaml
ingress:
  enabled: true
  className: nginx
  hosts:
    - host: api.example.com
      paths:
        - path: /
          pathType: Prefix
  tls:
    - secretName: api-tls
      hosts:
        - api.example.com
```

### Resource Configuration

```yaml
resources:
  limits:
    cpu: 500m
    memory: 512Mi
  requests:
    cpu: 250m
    memory: 256Mi
```

### Health Checks

```yaml
livenessProbe:
  httpGet:
    path: /health
    port: 8080
  initialDelaySeconds: 30
  periodSeconds: 10

readinessProbe:
  httpGet:
    path: /ready
    port: 8080
  initialDelaySeconds: 5
  periodSeconds: 5
```

### Persistence

```yaml
persistence:
  enabled: true
  storageClassName: standard
  size: 10Gi
  mountPath: /data
```

## Usage Examples

### Deploy with Custom Configuration

```bash
helm install my-service . \
  --set replicaCount=5 \
  --set image.tag=2.0.0 \
  --set resources.limits.cpu=1000m \
  --set resources.limits.memory=1Gi
```

### Deploy with Environment-Specific Values

```bash
# Development
helm install my-service . -f values-dev.yaml

# Staging
helm install my-service . -f values-staging.yaml

# Production
helm install my-service . -f values-prod.yaml
```

### Upgrade Deployment

```bash
helm upgrade my-service . \
  --set image.tag=2.0.0
```

### Rollback Deployment

```bash
helm rollback my-service 1
```

## Customization

### Create Custom Values File

```yaml
# my-values.yaml
replicaCount: 5
image:
  repository: myregistry.azurecr.io/my-service
  tag: "2.0.0"
service:
  port: 8080
ingress:
  enabled: true
  hosts:
    - host: myservice.example.com
      paths:
        - path: /
          pathType: Prefix
resources:
  limits:
    cpu: 1000m
    memory: 1Gi
  requests:
    cpu: 500m
    memory: 512Mi
```

Install with custom values:

```bash
helm install my-service . -f my-values.yaml
```

### Override Specific Values

```bash
helm install my-service . \
  -f values-prod.yaml \
  --set image.tag=2.0.0 \
  --set replicaCount=10
```

## Testing

### Lint Chart

```bash
helm lint .
```

### Validate Templates

```bash
helm template my-service . | kubectl apply --dry-run=client -f -
```

### Render Templates

```bash
helm template my-service . -f values-prod.yaml
```

### Run Helm Tests

```bash
helm test my-service
```

## Troubleshooting

### Check Deployment Status

```bash
kubectl get deployment my-service
kubectl describe deployment my-service
kubectl logs -l app.kubernetes.io/instance=my-service
```

### Check Ingress Status

```bash
kubectl get ingress
kubectl describe ingress my-service
```

### Check HPA Status

```bash
kubectl get hpa
kubectl describe hpa my-service
```

### View Release History

```bash
helm history my-service
helm get values my-service
helm get manifest my-service
```

## Best Practices

1. **Use semantic versioning** for chart versions
2. **Provide environment-specific values** files
3. **Set appropriate resource requests and limits**
4. **Implement health checks** for reliability
5. **Use Pod Disruption Budgets** for availability
6. **Enable autoscaling** for production workloads
7. **Configure ingress** for external access
8. **Use ConfigMaps** for configuration
9. **Use Secrets** for sensitive data
10. **Test thoroughly** before production deployment

## References

- [Helm Documentation](https://helm.sh/docs/)
- [Kubernetes Deployment](https://kubernetes.io/docs/concepts/workloads/controllers/deployment/)
- [Kubernetes Service](https://kubernetes.io/docs/concepts/services-networking/service/)
- [Kubernetes Ingress](https://kubernetes.io/docs/concepts/services-networking/ingress/)
