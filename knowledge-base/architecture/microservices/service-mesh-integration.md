# Service Mesh Integration

## Overview

A service mesh is a dedicated infrastructure layer that handles service-to-service communication in microservices architectures. It provides traffic management, security, and observability without requiring changes to application code.

## Service Mesh Solutions

### Istio

**Strengths**:

- Feature-rich (traffic management, security, observability)
- Powerful traffic routing and load balancing
- Advanced security policies (mTLS, authorization)
- Comprehensive observability integration

**Weaknesses**:

- Complex to operate and configure
- Higher resource consumption
- Steep learning curve
- Requires significant operational expertise

**Use Cases**:

- Large-scale microservices deployments
- Complex traffic management requirements
- Advanced security policies needed
- Multi-cluster deployments

### Linkerd

**Strengths**:

- Lightweight and simple to operate
- Fast and efficient (written in Rust)
- Easy to understand and debug
- Lower resource overhead

**Weaknesses**:

- Fewer features than Istio
- Smaller ecosystem
- Less mature for some use cases

**Use Cases**:

- Smaller to medium deployments
- Simplicity and operational ease prioritized
- Resource-constrained environments
- Teams preferring simpler solutions

## Istio Architecture

### Components

1. **Data Plane**: Envoy proxies (sidecars) handling traffic
2. **Control Plane**: Istiod managing configuration and certificates
3. **Ingress Gateway**: Entry point for external traffic
4. **Egress Gateway**: Exit point for external traffic

### Installation

```bash
# Download Istio
curl -L https://istio.io/downloadIstio | sh -

# Install Istio
istioctl install --set profile=demo -y

# Enable sidecar injection
kubectl label namespace default istio-injection=enabled
```

## Traffic Management

### Virtual Service

Route traffic to different versions:

```yaml
apiVersion: networking.istio.io/v1beta1
kind: VirtualService
metadata:
  name: user-service
spec:
  hosts:
  - user-service
  http:
  - match:
    - headers:
        user-type:
          exact: "premium"
    route:
    - destination:
        host: user-service
        subset: v2
      weight: 100
  - route:
    - destination:
        host: user-service
        subset: v1
      weight: 90
    - destination:
        host: user-service
        subset: v2
      weight: 10
```

### Destination Rule

Define load balancing and connection pooling:

```yaml
apiVersion: networking.istio.io/v1beta1
kind: DestinationRule
metadata:
  name: user-service
spec:
  host: user-service
  trafficPolicy:
    connectionPool:
      tcp:
        maxConnections: 100
      http:
        http1MaxPendingRequests: 100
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

### Retry Policy

```yaml
apiVersion: networking.istio.io/v1beta1
kind: VirtualService
metadata:
  name: order-service
spec:
  hosts:
  - order-service
  http:
  - route:
    - destination:
        host: order-service
    retries:
      attempts: 3
      perTryTimeout: 2s
      retryOn: 5xx,reset,connect-failure,retriable-4xx
```

### Circuit Breaker

```yaml
apiVersion: networking.istio.io/v1beta1
kind: DestinationRule
metadata:
  name: payment-service
spec:
  host: payment-service
  trafficPolicy:
    outlierDetection:
      consecutive5xxErrors: 5
      interval: 30s
      baseEjectionTime: 30s
      maxEjectionPercent: 50
      minRequestVolume: 5
      splitExternalLocalOriginErrors: true
```

## Security

### mTLS Configuration

```yaml
apiVersion: security.istio.io/v1beta1
kind: PeerAuthentication
metadata:
  name: default
spec:
  mtls:
    mode: STRICT  # Enforce mTLS for all services
```

### Authorization Policy

```yaml
apiVersion: security.istio.io/v1beta1
kind: AuthorizationPolicy
metadata:
  name: user-service-policy
spec:
  selector:
    matchLabels:
      app: user-service
  rules:
  - from:
    - source:
        principals: ["cluster.local/ns/default/sa/order-service"]
    to:
    - operation:
        methods: ["GET"]
        paths: ["/api/v1/users/*"]
  - from:
    - source:
        principals: ["cluster.local/ns/default/sa/admin-service"]
    to:
    - operation:
        methods: ["*"]
```

## Observability Integration

### Distributed Tracing

```yaml
apiVersion: telemetry.istio.io/v1alpha1
kind: Telemetry
metadata:
  name: tracing
spec:
  tracing:
  - providers:
    - name: jaeger
    randomSamplingPercentage: 100.0
    useRequestIdForTraceSampling: true
```

### Metrics Collection

```yaml
apiVersion: telemetry.istio.io/v1alpha1
kind: Telemetry
metadata:
  name: metrics
spec:
  metrics:
  - providers:
    - name: prometheus
    dimensions:
    - request_path
    - response_code
    - grpc_method
```

## Linkerd Setup

### Installation

```bash
# Install Linkerd CLI
curl https://run.linkerd.io/install | sh

# Install Linkerd control plane
linkerd install | kubectl apply -f -

# Verify installation
linkerd check

# Enable automatic sidecar injection
kubectl annotate namespace default linkerd.io/inject=enabled
```

### Traffic Policy

```yaml
apiVersion: policy.linkerd.io/v1beta1
kind: Server
metadata:
  name: user-service
spec:
  podSelector:
    matchLabels:
      app: user-service
  port: 8080
  protocol: HTTP
---
apiVersion: policy.linkerd.io/v1beta1
kind: ServerAuthorization
metadata:
  name: user-service-authz
spec:
  server: user-service
  client:
    meshTLS:
      serviceAccounts:
      - name: order-service
      - name: admin-service
```

## Application Integration

### Spring Boot with Istio

```kotlin
@Configuration
class IstioConfig {
    @Bean
    fun restTemplate(): RestTemplate {
        // Istio handles retries and circuit breaking
        // Application just needs standard HTTP client
        return RestTemplate()
    }
}

@Service
class UserServiceClient(
    private val restTemplate: RestTemplate
) {
    fun getUser(id: String): UserDto {
        // Istio VirtualService handles routing
        return restTemplate.getForObject(
            "http://user-service/api/v1/users/$id",
            UserDto::class.java
        ) ?: throw UserNotFoundException(id)
    }
}
```

### Distributed Tracing Headers

```kotlin
@Component
class TraceHeaderPropagation : ClientHttpRequestInterceptor {
    override fun intercept(
        request: HttpRequest,
        body: ByteArray,
        execution: ClientHttpRequestExecution
    ): ClientHttpResponse {
        // Propagate trace headers for Istio
        val traceId = MDC.get("trace-id") ?: UUID.randomUUID().toString()
        val spanId = MDC.get("span-id") ?: UUID.randomUUID().toString()
        
        request.headers.add("x-trace-id", traceId)
        request.headers.add("x-span-id", spanId)
        request.headers.add("x-parent-span-id", MDC.get("parent-span-id") ?: "")
        
        return execution.execute(request, body)
    }
}
```

## Monitoring Service Mesh

### Key Metrics

- Request latency (p50, p95, p99)
- Error rate by service
- Traffic volume
- mTLS certificate expiration
- Sidecar resource usage

### Prometheus Queries

```promql
# Request latency
histogram_quantile(0.95, rate(istio_request_duration_milliseconds_bucket[5m]))

# Error rate
rate(istio_requests_total{response_code=~"5.."}[5m])

# Traffic volume
rate(istio_requests_total[5m])

# mTLS connections
rate(envoy_ssl_connections_ssl_total[5m])
```

## Canary Deployments

```yaml
apiVersion: networking.istio.io/v1beta1
kind: VirtualService
metadata:
  name: user-service-canary
spec:
  hosts:
  - user-service
  http:
  - match:
    - uri:
        prefix: "/api/v1/users"
    route:
    - destination:
        host: user-service
        subset: stable
      weight: 95
    - destination:
        host: user-service
        subset: canary
      weight: 5
    timeout: 10s
    retries:
      attempts: 3
      perTryTimeout: 2s
```

## Blue-Green Deployments

```yaml
apiVersion: networking.istio.io/v1beta1
kind: VirtualService
metadata:
  name: order-service-blue-green
spec:
  hosts:
  - order-service
  http:
  - route:
    - destination:
        host: order-service
        subset: blue
      weight: 100
    - destination:
        host: order-service
        subset: green
      weight: 0
```

## Common Pitfalls

1. **Over-Configuration**: Start simple, add complexity as needed
2. **Resource Overhead**: Monitor sidecar resource usage
3. **Debugging Complexity**: Service mesh adds debugging complexity
4. **Certificate Management**: Ensure proper mTLS certificate rotation
5. **Performance Impact**: Measure latency impact of service mesh
6. **Operational Overhead**: Requires dedicated expertise
7. **Version Compatibility**: Keep Istio/Linkerd versions compatible

## Decision Matrix

| Requirement | Istio | Linkerd |
|-------------|-------|---------|
| Traffic Management | ⭐⭐⭐⭐⭐ | ⭐⭐⭐⭐ |
| Security | ⭐⭐⭐⭐⭐ | ⭐⭐⭐⭐ |
| Observability | ⭐⭐⭐⭐⭐ | ⭐⭐⭐⭐ |
| Simplicity | ⭐⭐ | ⭐⭐⭐⭐⭐ |
| Resource Usage | ⭐⭐ | ⭐⭐⭐⭐⭐ |
| Learning Curve | ⭐⭐ | ⭐⭐⭐⭐ |
| Ecosystem | ⭐⭐⭐⭐⭐ | ⭐⭐⭐ |

## Related Patterns

- [Synchronous REST Communication](./synchronous-rest-communication.md)
- [Circuit Breakers & Retries](./circuit-breakers-retries.md)
- [Distributed Tracing](./distributed-tracing-correlation.md)
- [Kubernetes Deployment](../../../operations/kubernetes/)
