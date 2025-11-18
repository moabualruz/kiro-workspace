# Horizontal Pod Autoscaling (HPA) and Custom Metrics

## Overview

Horizontal Pod Autoscaling automatically adjusts the number of pod replicas based on observed metrics. This guide covers HPA configuration, custom metrics, and KEDA for event-driven autoscaling.

## Horizontal Pod Autoscaler (HPA)

### Basic HPA Configuration

```yaml
apiVersion: autoscaling/v2
kind: HorizontalPodAutoscaler
metadata:
  name: app-hpa
  namespace: prod-tenant-1
spec:
  scaleTargetRef:
    apiVersion: apps/v1
    kind: Deployment
    name: myapp
  minReplicas: 2
  maxReplicas: 10
  metrics:
    - type: Resource
      resource:
        name: cpu
        target:
          type: Utilization
          averageUtilization: 70
    - type: Resource
      resource:
        name: memory
        target:
          type: Utilization
          averageUtilization: 80
  behavior:
    scaleDown:
      stabilizationWindowSeconds: 300
      policies:
        - type: Percent
          value: 50
          periodSeconds: 60
    scaleUp:
      stabilizationWindowSeconds: 0
      policies:
        - type: Percent
          value: 100
          periodSeconds: 30
        - type: Pods
          value: 2
          periodSeconds: 30
      selectPolicy: Max
```

### HPA Versions

**v1** (deprecated): Only CPU-based scaling
**v2beta1**: Custom and external metrics support
**v2** (stable): Recommended for production

### Metrics Types

**Resource Metrics** (CPU, Memory):

```yaml
metrics:
  - type: Resource
    resource:
      name: cpu
      target:
        type: Utilization
        averageUtilization: 70
```

**Custom Metrics** (application-specific):

```yaml
metrics:
  - type: Pods
    pods:
      metric:
        name: http_requests_per_second
      target:
        type: AverageValue
        averageValue: "1000"
```

**External Metrics** (from external systems):

```yaml
metrics:
  - type: External
    external:
      metric:
        name: queue_depth
        selector:
          matchLabels:
            queue_name: "myqueue"
      target:
        type: AverageValue
        averageValue: "100"
```

### HPA Behavior

Control scaling behavior with policies:

```yaml
behavior:
  scaleDown:
    stabilizationWindowSeconds: 300  # Wait 5 minutes before scaling down
    policies:
      - type: Percent
        value: 50  # Scale down by 50% max
        periodSeconds: 60
      - type: Pods
        value: 2  # Remove max 2 pods
        periodSeconds: 60
    selectPolicy: Min  # Use most conservative policy
  
  scaleUp:
    stabilizationWindowSeconds: 0  # Scale up immediately
    policies:
      - type: Percent
        value: 100  # Double the replicas
        periodSeconds: 30
      - type: Pods
        value: 4  # Add max 4 pods
        periodSeconds: 30
    selectPolicy: Max  # Use most aggressive policy
```

### Monitoring HPA

```bash
# Check HPA status
kubectl get hpa -n prod-tenant-1

# Describe HPA
kubectl describe hpa app-hpa -n prod-tenant-1

# Watch HPA scaling
kubectl get hpa app-hpa -n prod-tenant-1 --watch

# View HPA events
kubectl get events -n prod-tenant-1 --field-selector involvedObject.name=app-hpa
```

### HPA Metrics Server

HPA requires Metrics Server for resource metrics:

```bash
# Install Metrics Server
kubectl apply -f https://github.com/kubernetes-sigs/metrics-server/releases/latest/download/components.yaml

# Verify installation
kubectl get deployment metrics-server -n kube-system
```

## Custom Metrics

### Prometheus Adapter

Use Prometheus Adapter to expose custom metrics to HPA:

```bash
helm repo add prometheus-community https://prometheus-community.github.io/helm-charts
helm install prometheus-adapter prometheus-community/prometheus-adapter \
  -n monitoring \
  --create-namespace
```

### Configure Custom Metrics

```yaml
# prometheus-adapter-config.yaml
rules:
  - seriesQuery: 'http_requests_total{job="myapp"}'
    resources:
      overrides:
        namespace: {resource: "namespace"}
        pod: {resource: "pod"}
    name:
      matches: "^http_requests_total"
      as: "http_requests_per_second"
    metricsQuery: 'rate(http_requests_total{<<.LabelMatchers>>}[1m])'
  
  - seriesQuery: 'application_queue_depth{job="myapp"}'
    resources:
      overrides:
        namespace: {resource: "namespace"}
        pod: {resource: "pod"}
    name:
      matches: "^application_queue_depth"
      as: "queue_depth"
    metricsQuery: 'application_queue_depth{<<.LabelMatchers>>}'
```

### Use Custom Metrics in HPA

```yaml
apiVersion: autoscaling/v2
kind: HorizontalPodAutoscaler
metadata:
  name: app-hpa-custom
  namespace: prod-tenant-1
spec:
  scaleTargetRef:
    apiVersion: apps/v1
    kind: Deployment
    name: myapp
  minReplicas: 2
  maxReplicas: 20
  metrics:
    - type: Pods
      pods:
        metric:
          name: http_requests_per_second
        target:
          type: AverageValue
          averageValue: "1000"
    - type: Pods
      pods:
        metric:
          name: queue_depth
        target:
          type: AverageValue
          averageValue: "100"
```

## KEDA (Kubernetes Event-Driven Autoscaling)

### Overview

KEDA enables autoscaling based on event sources and custom metrics beyond CPU/memory.

### Installation

```bash
helm repo add kedacore https://kedacore.github.io/charts
helm install keda kedacore/keda \
  -n keda \
  --create-namespace
```

### ScaledObject Configuration

```yaml
apiVersion: keda.sh/v1alpha1
kind: ScaledObject
metadata:
  name: kafka-scaler
  namespace: prod-tenant-1
spec:
  scaleTargetRef:
    name: kafka-consumer
    kind: Deployment
  minReplicaCount: 1
  maxReplicaCount: 100
  triggers:
    - type: kafka
      metadata:
        bootstrapServers: kafka-broker:9092
        consumerGroup: myapp-group
        topic: myapp-topic
        lagThreshold: "100"
        offsetResetPolicy: "latest"
```

### Common KEDA Scalers

**Kafka**:

```yaml
triggers:
  - type: kafka
    metadata:
      bootstrapServers: kafka:9092
      consumerGroup: myapp
      topic: myapp-topic
      lagThreshold: "100"
```

**AWS SQS**:

```yaml
triggers:
  - type: aws-sqs-queue
    metadata:
      queueURL: https://sqs.us-east-1.amazonaws.com/123456789/myqueue
      queueLength: "5"
      awsRegion: "us-east-1"
```

**RabbitMQ**:

```yaml
triggers:
  - type: rabbitmq
    metadata:
      host: amqp://user:password@rabbitmq:5672
      queueName: myqueue
      queueLength: "30"
```

**PostgreSQL**:

```yaml
triggers:
  - type: postgresql
    metadata:
      query: "SELECT COUNT(*) FROM jobs WHERE status='pending'"
      targetQueryValue: "100"
      connectionString: "postgresql://user:password@postgres:5432/mydb"
```

**HTTP**:

```yaml
triggers:
  - type: external
    metadata:
      scalerAddress: "http://custom-scaler:8080"
      metricName: "custom_metric"
      threshold: "100"
```

### KEDA vs HPA

| Feature | HPA | KEDA |
|---------|-----|------|
| CPU/Memory | ✓ | ✓ |
| Custom Metrics | ✓ | ✓ |
| Event-Driven | ✗ | ✓ |
| Kafka | ✗ | ✓ |
| SQS | ✗ | ✓ |
| RabbitMQ | ✗ | ✓ |
| Cron | ✗ | ✓ |
| Scale to Zero | ✗ | ✓ |

### KEDA Scale to Zero

```yaml
apiVersion: keda.sh/v1alpha1
kind: ScaledObject
metadata:
  name: kafka-scaler
  namespace: prod-tenant-1
spec:
  scaleTargetRef:
    name: kafka-consumer
  minReplicaCount: 0  # Scale to zero
  maxReplicaCount: 100
  triggers:
    - type: kafka
      metadata:
        bootstrapServers: kafka:9092
        consumerGroup: myapp
        topic: myapp-topic
        lagThreshold: "100"
```

## Vertical Pod Autoscaling (VPA)

### Overview

VPA automatically adjusts CPU and memory requests/limits based on actual usage.

### Installation

```bash
git clone https://github.com/kubernetes/autoscaler.git
cd autoscaler/vertical-pod-autoscaler
./hack/vpa-up.sh
```

### VPA Configuration

```yaml
apiVersion: autoscaling.k8s.io/v1
kind: VerticalPodAutoscaler
metadata:
  name: app-vpa
  namespace: prod-tenant-1
spec:
  targetRef:
    apiVersion: apps/v1
    kind: Deployment
    name: myapp
  updatePolicy:
    updateMode: "Auto"  # or "Off", "Initial", "Recreate"
  resourcePolicy:
    containerPolicies:
      - containerName: app
        minAllowed:
          cpu: 100m
          memory: 128Mi
        maxAllowed:
          cpu: 2
          memory: 2Gi
        controlledResources: ["cpu", "memory"]
```

## Combining HPA and VPA

Use HPA for scaling replicas and VPA for resource optimization:

```yaml
# HPA for replica scaling
apiVersion: autoscaling/v2
kind: HorizontalPodAutoscaler
metadata:
  name: app-hpa
spec:
  scaleTargetRef:
    apiVersion: apps/v1
    kind: Deployment
    name: myapp
  minReplicas: 2
  maxReplicas: 10
  metrics:
    - type: Resource
      resource:
        name: cpu
        target:
          type: Utilization
          averageUtilization: 70
---
# VPA for resource optimization
apiVersion: autoscaling.k8s.io/v1
kind: VerticalPodAutoscaler
metadata:
  name: app-vpa
spec:
  targetRef:
    apiVersion: apps/v1
    kind: Deployment
    name: myapp
  updatePolicy:
    updateMode: "Auto"
```

## Autoscaling Best Practices

### 1. Set Appropriate Resource Requests

```yaml
spec:
  containers:
    - name: app
      resources:
        requests:
          cpu: 250m
          memory: 256Mi
        limits:
          cpu: 500m
          memory: 512Mi
```

### 2. Use Multiple Metrics

```yaml
metrics:
  - type: Resource
    resource:
      name: cpu
      target:
        type: Utilization
        averageUtilization: 70
  - type: Resource
    resource:
      name: memory
      target:
        type: Utilization
        averageUtilization: 80
  - type: Pods
    pods:
      metric:
        name: http_requests_per_second
      target:
        type: AverageValue
        averageValue: "1000"
```

### 3. Configure Scaling Behavior

```yaml
behavior:
  scaleDown:
    stabilizationWindowSeconds: 300
    policies:
      - type: Percent
        value: 50
        periodSeconds: 60
  scaleUp:
    stabilizationWindowSeconds: 0
    policies:
      - type: Percent
        value: 100
        periodSeconds: 30
```

### 4. Monitor Autoscaling

```bash
# Prometheus queries
# HPA scaling events
increase(keda_scaler_active[5m])

# Pod replica count
kube_deployment_status_replicas{deployment="myapp"}

# CPU utilization
sum(rate(container_cpu_usage_seconds_total{pod=~"myapp-.*"}[5m])) / sum(kube_pod_container_resource_requests{pod=~"myapp-.*",resource="cpu"})
```

### 5. Set Pod Disruption Budgets

```yaml
apiVersion: policy/v1
kind: PodDisruptionBudget
metadata:
  name: app-pdb
  namespace: prod-tenant-1
spec:
  minAvailable: 1
  selector:
    matchLabels:
      app: myapp
```

## Troubleshooting HPA

### Check HPA Status

```bash
kubectl describe hpa app-hpa -n prod-tenant-1
```

### Common Issues

**Metrics not available**:

```bash
# Check Metrics Server
kubectl get deployment metrics-server -n kube-system

# Check metrics
kubectl top nodes
kubectl top pods -n prod-tenant-1
```

**HPA not scaling**:

```bash
# Check HPA conditions
kubectl get hpa app-hpa -n prod-tenant-1 -o yaml

# Check events
kubectl get events -n prod-tenant-1 --sort-by='.lastTimestamp'
```

**Rapid scaling (flapping)**:

- Increase stabilization window
- Adjust target utilization
- Use multiple metrics

## References

- [Kubernetes HPA](https://kubernetes.io/docs/tasks/run-application/horizontal-pod-autoscale/)
- [KEDA Documentation](https://keda.sh/)
- [Prometheus Adapter](https://github.com/kubernetes-sigs/prometheus-adapter)
- [Vertical Pod Autoscaler](https://github.com/kubernetes/autoscaler/tree/master/vertical-pod-autoscaler)
