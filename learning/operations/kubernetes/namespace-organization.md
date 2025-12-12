# Kubernetes Namespace Organization for Multi-Tenancy

## Overview

Namespaces provide logical isolation within a Kubernetes cluster, enabling multiple teams, projects, or tenants to share cluster resources while maintaining separation. This guide covers best practices for organizing namespaces in multi-tenant environments.

## Namespace Isolation Strategy

### Namespace-Per-Tenant Model

Allocate one namespace per tenant for complete logical isolation:

```yaml
# Create tenant namespace
apiVersion: v1
kind: Namespace
metadata:
  name: tenant-acme
  labels:
    tenant: acme
    environment: production
    managed-by: platform-team
  annotations:
    description: "Namespace for ACME Corporation"
    owner: "platform-team@example.com"
```

### Namespace Naming Conventions

Use consistent naming patterns:

```
{environment}-{tenant-id}
{team}-{project}-{environment}
{application}-{environment}

Examples:
- prod-acme
- prod-globex
- dev-team-a-api
- staging-team-b-web
- prod-payment-service
```

### Namespace Hierarchy

Organize namespaces by concern:

```
System Namespaces:
├── kube-system          # Kubernetes core components
├── kube-public          # Public resources
├── kube-node-lease      # Node heartbeats
└── default              # Default namespace (avoid using)

Platform Namespaces:
├── ingress-nginx        # Ingress controller
├── cert-manager         # Certificate management
├── monitoring           # Prometheus, Grafana, Loki, Tempo
├── logging              # Log aggregation
├── security             # Security tools (Falco, etc.)
└── operators            # Kubernetes operators

Tenant Namespaces:
├── prod-tenant-1
├── prod-tenant-2
├── staging-tenant-1
└── dev-tenant-1
```

## Resource Quotas

### Define Resource Quotas Per Namespace

Prevent resource exhaustion by limiting tenant resource consumption:

```yaml
# prod-tenant-1-quota.yaml
apiVersion: v1
kind: ResourceQuota
metadata:
  name: tenant-quota
  namespace: prod-tenant-1
spec:
  hard:
    # Pod limits
    pods: "100"
    
    # Compute resources
    requests.cpu: "50"
    requests.memory: "100Gi"
    limits.cpu: "100"
    limits.memory: "200Gi"
    
    # Storage
    requests.storage: "500Gi"
    persistentvolumeclaims: "10"
    
    # Services
    services: "10"
    services.loadbalancers: "2"
    services.nodeports: "5"
    
    # Ingresses
    ingresses: "5"
    
    # ConfigMaps and Secrets
    configmaps: "50"
    secrets: "50"
```

### Scoped Quotas

Apply quotas to specific pod priorities:

```yaml
apiVersion: v1
kind: ResourceQuota
metadata:
  name: high-priority-quota
  namespace: prod-tenant-1
spec:
  scopeSelector:
    matchExpressions:
      - operator: In
        scopeName: PriorityClass
        values: ["high", "critical"]
  hard:
    pods: "50"
    requests.cpu: "100"
    requests.memory: "200Gi"
```

## Network Policies

### Namespace Isolation

Deny all traffic by default, then allow specific flows:

```yaml
# templates/network-policy-deny-all.yaml
apiVersion: networking.k8s.io/v1
kind: NetworkPolicy
metadata:
  name: deny-all-ingress
  namespace: prod-tenant-1
spec:
  podSelector: {}
  policyTypes:
    - Ingress
---
apiVersion: networking.k8s.io/v1
kind: NetworkPolicy
metadata:
  name: deny-all-egress
  namespace: prod-tenant-1
spec:
  podSelector: {}
  policyTypes:
    - Egress
```

### Allow Specific Traffic

```yaml
# Allow ingress from ingress controller
apiVersion: networking.k8s.io/v1
kind: NetworkPolicy
metadata:
  name: allow-ingress-controller
  namespace: prod-tenant-1
spec:
  podSelector: {}
  policyTypes:
    - Ingress
  ingress:
    - from:
        - namespaceSelector:
            matchLabels:
              name: ingress-nginx
      ports:
        - protocol: TCP
          port: 8080
---
# Allow DNS egress
apiVersion: networking.k8s.io/v1
kind: NetworkPolicy
metadata:
  name: allow-dns-egress
  namespace: prod-tenant-1
spec:
  podSelector: {}
  policyTypes:
    - Egress
  egress:
    - to:
        - namespaceSelector:
            matchLabels:
              name: kube-system
      ports:
        - protocol: UDP
          port: 53
```

### Cross-Namespace Communication

Allow specific inter-namespace traffic:

```yaml
# Allow traffic from monitoring namespace
apiVersion: networking.k8s.io/v1
kind: NetworkPolicy
metadata:
  name: allow-monitoring
  namespace: prod-tenant-1
spec:
  podSelector: {}
  policyTypes:
    - Ingress
  ingress:
    - from:
        - namespaceSelector:
            matchLabels:
              name: monitoring
      ports:
        - protocol: TCP
          port: 8080
```

## Role-Based Access Control (RBAC)

### Namespace-Scoped Roles

Create roles limited to specific namespaces:

```yaml
# Role for tenant developers
apiVersion: rbac.authorization.k8s.io/v1
kind: Role
metadata:
  name: developer
  namespace: prod-tenant-1
rules:
  - apiGroups: [""]
    resources: ["pods", "pods/logs", "pods/exec"]
    verbs: ["get", "list", "watch"]
  - apiGroups: [""]
    resources: ["services", "configmaps"]
    verbs: ["get", "list"]
  - apiGroups: ["apps"]
    resources: ["deployments", "statefulsets"]
    verbs: ["get", "list", "watch"]
---
# Bind role to user
apiVersion: rbac.authorization.k8s.io/v1
kind: RoleBinding
metadata:
  name: developer-binding
  namespace: prod-tenant-1
roleRef:
  apiGroup: rbac.authorization.k8s.io
  kind: Role
  name: developer
subjects:
  - kind: User
    name: "developer@acme.com"
    apiGroup: rbac.authorization.k8s.io
```

### Tenant Admin Role

```yaml
apiVersion: rbac.authorization.k8s.io/v1
kind: Role
metadata:
  name: tenant-admin
  namespace: prod-tenant-1
rules:
  - apiGroups: ["*"]
    resources: ["*"]
    verbs: ["*"]
  - apiGroups: [""]
    resources: ["namespaces"]
    verbs: []  # Prevent namespace deletion
---
apiVersion: rbac.authorization.k8s.io/v1
kind: RoleBinding
metadata:
  name: tenant-admin-binding
  namespace: prod-tenant-1
roleRef:
  apiGroup: rbac.authorization.k8s.io
  kind: Role
  name: tenant-admin
subjects:
  - kind: Group
    name: "acme-admins"
    apiGroup: rbac.authorization.k8s.io
```

## Pod Security Standards

### Enforce Pod Security Standards

```yaml
apiVersion: v1
kind: Namespace
metadata:
  name: prod-tenant-1
  labels:
    pod-security.kubernetes.io/enforce: restricted
    pod-security.kubernetes.io/audit: restricted
    pod-security.kubernetes.io/warn: restricted
```

Pod Security Standards levels:

- **Privileged**: No restrictions
- **Baseline**: Minimal restrictions, prevents known privilege escalations
- **Restricted**: Enforces hardened pod security practices

## LimitRanges

### Set Default Resource Limits

```yaml
apiVersion: v1
kind: LimitRange
metadata:
  name: tenant-limits
  namespace: prod-tenant-1
spec:
  limits:
    # Pod limits
    - type: Pod
      max:
        cpu: "2"
        memory: "4Gi"
      min:
        cpu: "100m"
        memory: "128Mi"
    
    # Container limits
    - type: Container
      max:
        cpu: "1"
        memory: "2Gi"
      min:
        cpu: "50m"
        memory: "64Mi"
      default:
        cpu: "500m"
        memory: "512Mi"
      defaultRequest:
        cpu: "250m"
        memory: "256Mi"
    
    # PVC limits
    - type: PersistentVolumeClaim
      max:
        storage: "100Gi"
      min:
        storage: "1Gi"
```

## Namespace Provisioning

### Automated Namespace Creation

```yaml
# Helm chart for tenant namespace provisioning
# templates/namespace.yaml
apiVersion: v1
kind: Namespace
metadata:
  name: {{ .Values.tenant.namespace }}
  labels:
    tenant: {{ .Values.tenant.id }}
    environment: {{ .Values.environment }}
    managed-by: platform
---
apiVersion: v1
kind: ResourceQuota
metadata:
  name: tenant-quota
  namespace: {{ .Values.tenant.namespace }}
spec:
  hard:
    pods: "{{ .Values.quotas.pods }}"
    requests.cpu: "{{ .Values.quotas.cpu }}"
    requests.memory: "{{ .Values.quotas.memory }}"
    requests.storage: "{{ .Values.quotas.storage }}"
---
apiVersion: v1
kind: LimitRange
metadata:
  name: tenant-limits
  namespace: {{ .Values.tenant.namespace }}
spec:
  limits:
    - type: Container
      max:
        cpu: "{{ .Values.limits.maxCpu }}"
        memory: "{{ .Values.limits.maxMemory }}"
      default:
        cpu: "{{ .Values.limits.defaultCpu }}"
        memory: "{{ .Values.limits.defaultMemory }}"
```

Install for new tenant:

```bash
helm install tenant-acme tenant-namespace-chart \
  --set tenant.id=acme \
  --set tenant.namespace=prod-acme \
  --set environment=production
```

## Namespace Monitoring

### Monitor Namespace Resource Usage

```yaml
# Prometheus query for namespace CPU usage
sum(rate(container_cpu_usage_seconds_total{namespace="prod-tenant-1"}[5m])) by (namespace)

# Prometheus query for namespace memory usage
sum(container_memory_usage_bytes{namespace="prod-tenant-1"}) by (namespace)

# Prometheus query for quota utilization
sum(kube_resourcequota_used{namespace="prod-tenant-1"}) by (resource)
```

### Alert on Quota Exhaustion

```yaml
# prometheus-rules.yaml
groups:
  - name: namespace-quotas
    rules:
      - alert: NamespaceQuotaExhausted
        expr: |
          (kube_resourcequota_used / kube_resourcequota_hard) > 0.9
        for: 5m
        annotations:
          summary: "Namespace {{ $labels.namespace }} quota {{ $labels.resource }} is {{ $value | humanizePercentage }} exhausted"
```

## Namespace Cleanup

### Delete Namespace

```bash
# Delete namespace and all resources
kubectl delete namespace prod-tenant-1

# Verify deletion
kubectl get namespaces
```

### Prevent Accidental Deletion

Use finalizers to prevent accidental namespace deletion:

```yaml
apiVersion: v1
kind: Namespace
metadata:
  name: prod-tenant-1
  finalizers:
    - kubernetes
```

## Best Practices Summary

1. **One namespace per tenant** for complete isolation
2. **Use consistent naming conventions** for easy identification
3. **Define resource quotas** to prevent resource exhaustion
4. **Implement network policies** for traffic control
5. **Use RBAC** to limit tenant permissions
6. **Enforce pod security standards** for security
7. **Set LimitRanges** for default resource limits
8. **Monitor namespace usage** for capacity planning
9. **Automate namespace provisioning** for scalability
10. **Document namespace organization** for team clarity

## References

- [Kubernetes Namespaces](https://kubernetes.io/docs/concepts/overview/working-with-objects/namespaces/)
- [Resource Quotas](https://kubernetes.io/docs/concepts/policy/resource-quotas/)
- [Network Policies](https://kubernetes.io/docs/concepts/services-networking/network-policies/)
- [RBAC Authorization](https://kubernetes.io/docs/reference/access-authn-authz/rbac/)
- [Pod Security Standards](https://kubernetes.io/docs/concepts/security/pod-security-standards/)
