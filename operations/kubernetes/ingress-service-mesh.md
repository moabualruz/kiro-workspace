# Ingress Controllers and Service Mesh Configuration

## Overview

Ingress controllers manage external access to services, while service meshes provide advanced traffic management, security, and observability. This guide covers both technologies and their integration.

## Ingress Controllers

### NGINX Ingress Controller

**Installation**:

```bash
helm repo add ingress-nginx https://kubernetes.github.io/ingress-nginx
helm install ingress-nginx ingress-nginx/ingress-nginx \
  -n ingress-nginx \
  --create-namespace \
  --set controller.service.type=LoadBalancer
```

**Basic Ingress**:

```yaml
apiVersion: networking.k8s.io/v1
kind: Ingress
metadata:
  name: app-ingress
  namespace: prod-tenant-1
  annotations:
    cert-manager.io/cluster-issuer: letsencrypt-prod
    nginx.ingress.kubernetes.io/ssl-redirect: "true"
spec:
  ingressClassName: nginx
  tls:
    - hosts:
        - api.example.com
      secretName: app-tls
  rules:
    - host: api.example.com
      http:
        paths:
          - path: /
            pathType: Prefix
            backend:
              service:
                name: myapp
                port:
                  number: 8080
```

### Ingress Annotations

**Rate Limiting**:

```yaml
annotations:
  nginx.ingress.kubernetes.io/limit-rps: "100"
  nginx.ingress.kubernetes.io/limit-connections: "10"
```

**Authentication**:

```yaml
annotations:
  nginx.ingress.kubernetes.io/auth-type: basic
  nginx.ingress.kubernetes.io/auth-secret: basic-auth
  nginx.ingress.kubernetes.io/auth-realm: 'Authentication Required'
```

**CORS**:

```yaml
annotations:
  nginx.ingress.kubernetes.io/enable-cors: "true"
  nginx.ingress.kubernetes.io/cors-allow-origin: "https://example.com"
  nginx.ingress.kubernetes.io/cors-allow-credentials: "true"
```

**Rewrite**:

```yaml
annotations:
  nginx.ingress.kubernetes.io/rewrite-target: /$2
  nginx.ingress.kubernetes.io/rewrite-target: /api/$2
```

### Other Ingress Controllers

**Traefik**:

```bash
helm repo add traefik https://traefik.github.io/charts
helm install traefik traefik/traefik -n traefik --create-namespace
```

**HAProxy**:

```bash
helm repo add haproxytech https://haproxytech.github.io/helm-charts
helm install haproxy haproxytech/kubernetes-ingress -n haproxy --create-namespace
```

**Kong**:

```bash
helm repo add kong https://charts.konghq.com
helm install kong kong/kong -n kong --create-namespace
```

## Service Mesh: Istio

### Installation

```bash
# Download Istio
curl -L https://istio.io/downloadIstio | sh -
cd istio-*

# Install Istio
./bin/istioctl install --set profile=production -y

# Enable sidecar injection
kubectl label namespace prod-tenant-1 istio-injection=enabled
```

### Virtual Service

Route traffic to services:

```yaml
apiVersion: networking.istio.io/v1beta1
kind: VirtualService
metadata:
  name: myapp
  namespace: prod-tenant-1
spec:
  hosts:
    - myapp
  http:
    - match:
        - uri:
            prefix: /api/v1
      route:
        - destination:
            host: myapp
            port:
              number: 8080
            subset: v1
          weight: 90
        - destination:
            host: myapp
            port:
              number: 8080
            subset: v2
          weight: 10
      timeout: 30s
      retries:
        attempts: 3
        perTryTimeout: 10s
```

### Destination Rule

Define load balancing and connection pooling:

```yaml
apiVersion: networking.istio.io/v1beta1
kind: DestinationRule
metadata:
  name: myapp
  namespace: prod-tenant-1
spec:
  host: myapp
  trafficPolicy:
    connectionPool:
      tcp:
        maxConnections: 100
      http:
        http1MaxPendingRequests: 100
        http2MaxRequests: 1000
        maxRequestsPerConnection: 2
    loadBalancer:
      simple: ROUND_ROBIN
    outlierDetection:
      consecutive5xxErrors: 5
      interval: 30s
      baseEjectionTime: 30s
  subsets:
    - name: v1
      labels:
        version: v1
    - name: v2
      labels:
        version: v2
```

### Gateway

Manage ingress traffic:

```yaml
apiVersion: networking.istio.io/v1beta1
kind: Gateway
metadata:
  name: app-gateway
  namespace: prod-tenant-1
spec:
  selector:
    istio: ingressgateway
  servers:
    - port:
        number: 443
        name: https
        protocol: HTTPS
      tls:
        mode: SIMPLE
        credentialName: app-tls
      hosts:
        - "api.example.com"
    - port:
        number: 80
        name: http
        protocol: HTTP
      hosts:
        - "api.example.com"
---
apiVersion: networking.istio.io/v1beta1
kind: VirtualService
metadata:
  name: app-vs
  namespace: prod-tenant-1
spec:
  hosts:
    - "api.example.com"
  gateways:
    - app-gateway
  http:
    - route:
        - destination:
            host: myapp
            port:
              number: 8080
```

### Request Routing

**Canary Deployment**:

```yaml
apiVersion: networking.istio.io/v1beta1
kind: VirtualService
metadata:
  name: myapp
spec:
  hosts:
    - myapp
  http:
    - match:
        - headers:
            user-agent:
              regex: ".*Chrome.*"
      route:
        - destination:
            host: myapp
            subset: v2
    - route:
        - destination:
            host: myapp
            subset: v1
          weight: 95
        - destination:
            host: myapp
            subset: v2
          weight: 5
```

### Traffic Management

**Circuit Breaker**:

```yaml
apiVersion: networking.istio.io/v1beta1
kind: DestinationRule
metadata:
  name: myapp
spec:
  host: myapp
  trafficPolicy:
    outlierDetection:
      consecutive5xxErrors: 5
      interval: 30s
      baseEjectionTime: 30s
      maxEjectionPercent: 50
      minRequestVolume: 5
```

**Retry Policy**:

```yaml
apiVersion: networking.istio.io/v1beta1
kind: VirtualService
metadata:
  name: myapp
spec:
  hosts:
    - myapp
  http:
    - route:
        - destination:
            host: myapp
      retries:
        attempts: 3
        perTryTimeout: 10s
```

## Service Mesh: Linkerd

### Installation

```bash
curl --proto '=https' --tlsv1.2 -sSfL https://run.linkerd.io/install | sh
linkerd install | kubectl apply -f -
linkerd check

# Enable sidecar injection
kubectl annotate namespace prod-tenant-1 linkerd.io/inject=enabled
```

### Traffic Policy

```yaml
apiVersion: policy.linkerd.io/v1beta1
kind: Server
metadata:
  name: myapp
  namespace: prod-tenant-1
spec:
  podSelector:
    matchLabels:
      app: myapp
  port: 8080
  protocol: HTTP
---
apiVersion: policy.linkerd.io/v1beta1
kind: ServerAuthorization
metadata:
  name: myapp-authz
  namespace: prod-tenant-1
spec:
  server:
    selector:
      matchLabels:
        app: myapp
  client:
    meshTLS:
      unauthenticatedTLS: false
    networks:
      - cidr: 10.0.0.0/8
```

### Traffic Split

Canary deployments:

```yaml
apiVersion: split.smi-spec.io/v1alpha3
kind: TrafficSplit
metadata:
  name: myapp-split
  namespace: prod-tenant-1
spec:
  service: myapp
  backends:
    - service: myapp-v1
      weight: 95
    - service: myapp-v2
      weight: 5
```

## Istio vs Linkerd

| Feature | Istio | Linkerd |
|---------|-------|---------|
| Complexity | High | Low |
| Performance | Moderate | High |
| Features | Extensive | Core |
| Learning Curve | Steep | Gentle |
| Community | Large | Growing |
| Enterprise Support | Yes | Yes |

## Service Mesh Best Practices

### 1. Namespace Isolation

```yaml
apiVersion: security.istio.io/v1beta1
kind: PeerAuthentication
metadata:
  name: default
  namespace: prod-tenant-1
spec:
  mtls:
    mode: STRICT
```

### 2. Authorization Policies

```yaml
apiVersion: security.istio.io/v1beta1
kind: AuthorizationPolicy
metadata:
  name: allow-myapp
  namespace: prod-tenant-1
spec:
  selector:
    matchLabels:
      app: myapp
  rules:
    - from:
        - source:
            principals: ["cluster.local/ns/prod-tenant-1/sa/frontend"]
      to:
        - operation:
            methods: ["GET", "POST"]
            paths: ["/api/*"]
```

### 3. Observability

```yaml
apiVersion: telemetry.istio.io/v1alpha1
kind: Telemetry
metadata:
  name: custom-metrics
  namespace: prod-tenant-1
spec:
  metrics:
    - providers:
        - name: prometheus
      dimensions:
        - request_path
        - response_code
        - request_protocol
```

## Ingress + Service Mesh Integration

### Architecture

```
Internet
  ↓
Ingress Controller (NGINX)
  ↓
Service Mesh Gateway (Istio/Linkerd)
  ↓
VirtualService/TrafficSplit
  ↓
Application Pods (with sidecars)
```

### Configuration

```yaml
# Ingress routes to service mesh gateway
apiVersion: networking.k8s.io/v1
kind: Ingress
metadata:
  name: app-ingress
spec:
  ingressClassName: nginx
  rules:
    - host: api.example.com
      http:
        paths:
          - path: /
            pathType: Prefix
            backend:
              service:
                name: istio-ingressgateway
                port:
                  number: 80
---
# Service mesh handles routing
apiVersion: networking.istio.io/v1beta1
kind: Gateway
metadata:
  name: app-gateway
spec:
  selector:
    istio: ingressgateway
  servers:
    - port:
        number: 80
        name: http
        protocol: HTTP
      hosts:
        - "api.example.com"
---
apiVersion: networking.istio.io/v1beta1
kind: VirtualService
metadata:
  name: app-vs
spec:
  hosts:
    - "api.example.com"
  gateways:
    - app-gateway
  http:
    - route:
        - destination:
            host: myapp
            port:
              number: 8080
```

## Monitoring Ingress and Service Mesh

### Prometheus Queries

**Ingress request rate**:

```
sum(rate(nginx_ingress_controller_requests[5m])) by (ingress)
```

**Service mesh request latency**:

```
histogram_quantile(0.95, rate(istio_request_duration_milliseconds_bucket[5m]))
```

**Error rate**:

```
sum(rate(istio_requests_total{response_code=~"5.."}[5m])) by (destination_service)
```

## References

- [Kubernetes Ingress](https://kubernetes.io/docs/concepts/services-networking/ingress/)
- [NGINX Ingress Controller](https://kubernetes.github.io/ingress-nginx/)
- [Istio Documentation](https://istio.io/latest/docs/)
- [Linkerd Documentation](https://linkerd.io/2.15/overview/)
- [Service Mesh Interface (SMI)](https://smi-spec.io/)
