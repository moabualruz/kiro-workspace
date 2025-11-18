# Init Containers and Sidecar Patterns

## Overview

Init containers and sidecars are specialized pod patterns for handling setup tasks and cross-cutting concerns. This guide covers their use cases, configuration, and best practices.

## Init Containers

### Purpose

Init containers run before application containers start, used for:

- Database migrations
- Configuration setup
- Dependency checks
- Secret provisioning
- Data initialization

### Basic Configuration

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: app-pod
spec:
  initContainers:
    - name: init-db
      image: postgres:15
      command:
        - sh
        - -c
        - |
          until pg_isready -h postgres -p 5432; do
            echo 'Waiting for PostgreSQL...'
            sleep 2
          done
          echo 'PostgreSQL is ready!'
  containers:
    - name: app
      image: myapp:1.0.0
      ports:
        - containerPort: 8080
```

### Multiple Init Containers

Init containers run sequentially:

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: app-pod
spec:
  initContainers:
    # First: Wait for dependencies
    - name: wait-for-db
      image: busybox:1.35
      command:
        - sh
        - -c
        - |
          until nc -z postgres 5432; do
            echo 'Waiting for database...'
            sleep 2
          done
    
    # Second: Run migrations
    - name: db-migrate
      image: myapp:1.0.0
      command:
        - /app/migrate.sh
      env:
        - name: DATABASE_URL
          valueFrom:
            secretKeyRef:
              name: db-credentials
              key: url
    
    # Third: Initialize cache
    - name: init-cache
      image: redis:7
      command:
        - sh
        - -c
        - |
          redis-cli -h redis FLUSHALL
          redis-cli -h redis LOAD < /config/cache-init.rdb
      volumeMounts:
        - name: cache-config
          mountPath: /config
  
  containers:
    - name: app
      image: myapp:1.0.0
  
  volumes:
    - name: cache-config
      configMap:
        name: cache-init
```

### Init Container with Shared Volume

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: app-pod
spec:
  initContainers:
    - name: setup
      image: busybox:1.35
      command:
        - sh
        - -c
        - |
          echo "Initializing application..."
          mkdir -p /shared/config
          cp /config/app.properties /shared/config/
          echo "Setup complete"
      volumeMounts:
        - name: config
          mountPath: /config
        - name: shared
          mountPath: /shared
  
  containers:
    - name: app
      image: myapp:1.0.0
      volumeMounts:
        - name: shared
          mountPath: /app/config
  
  volumes:
    - name: config
      configMap:
        name: app-config
    - name: shared
      emptyDir: {}
```

### Init Container Best Practices

1. **Keep init containers lightweight** - Use minimal images
2. **Set appropriate timeouts** - Prevent hanging pods
3. **Handle failures gracefully** - Implement retry logic
4. **Log initialization steps** - Aid troubleshooting
5. **Use shared volumes** - Pass data to app containers

## Sidecar Containers

### Purpose

Sidecars run alongside application containers for:

- Logging and log aggregation
- Monitoring and metrics collection
- Service mesh proxies
- Security agents
- Configuration management

### Logging Sidecar

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: app-pod
spec:
  containers:
    # Main application
    - name: app
      image: myapp:1.0.0
      ports:
        - containerPort: 8080
      volumeMounts:
        - name: logs
          mountPath: /var/log/app
    
    # Logging sidecar
    - name: log-forwarder
      image: fluent-bit:2.0
      volumeMounts:
        - name: logs
          mountPath: /var/log/app
          readOnly: true
        - name: fluent-bit-config
          mountPath: /fluent-bit/etc
      env:
        - name: LOKI_URL
          value: "http://loki:3100"
  
  volumes:
    - name: logs
      emptyDir: {}
    - name: fluent-bit-config
      configMap:
        name: fluent-bit-config
```

### Monitoring Sidecar

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: app-pod
spec:
  containers:
    # Main application
    - name: app
      image: myapp:1.0.0
      ports:
        - containerPort: 8080
    
    # Monitoring sidecar
    - name: prometheus-exporter
      image: prometheus-node-exporter:1.6
      ports:
        - containerPort: 9100
          name: metrics
      args:
        - --collector.filesystem.mount-points-exclude=^/(sys|proc|dev|host|etc)($$|/)
        - --collector.netdev.device-exclude=^(veth.*)$$
```

### Service Mesh Sidecar (Istio)

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: app-pod
  annotations:
    sidecar.istio.io/inject: "true"
spec:
  containers:
    - name: app
      image: myapp:1.0.0
      ports:
        - containerPort: 8080
```

The Istio sidecar injector automatically injects the Envoy proxy.

### Configuration Management Sidecar

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: app-pod
spec:
  containers:
    # Main application
    - name: app
      image: myapp:1.0.0
      ports:
        - containerPort: 8080
      volumeMounts:
        - name: config
          mountPath: /etc/config
    
    # Config sync sidecar
    - name: config-sync
      image: config-sync:1.0
      volumeMounts:
        - name: config
          mountPath: /etc/config
      env:
        - name: CONFIG_SOURCE
          value: "consul://consul:8500"
        - name: SYNC_INTERVAL
          value: "30s"
```

## Sidecar Best Practices

1. **Use resource limits** - Prevent sidecars from consuming excessive resources
2. **Implement health checks** - Monitor sidecar health
3. **Use shared volumes** - Communicate between containers
4. **Log sidecar activity** - Aid troubleshooting
5. **Keep sidecars independent** - Failure shouldn't crash app

## Init Container vs Sidecar

| Aspect | Init Container | Sidecar |
|--------|---|---|
| Lifecycle | Runs before app | Runs with app |
| Purpose | Setup/initialization | Cross-cutting concerns |
| Failure | Pod fails to start | Pod continues |
| Resource Usage | Temporary | Persistent |
| Examples | Migrations, setup | Logging, monitoring |

## Advanced Patterns

### Sidecar with Readiness Gate

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: app-pod
spec:
  readinessGates:
    - conditionType: www.example.com/ready
  containers:
    - name: app
      image: myapp:1.0.0
    - name: sidecar
      image: sidecar:1.0
      command:
        - sh
        - -c
        - |
          # Do setup work
          sleep 5
          # Signal readiness
          kubectl patch pod $HOSTNAME -p '{"status":{"conditions":[{"type":"www.example.com/ready","status":"True"}]}}'
```

### Init Container with Retry

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: app-pod
spec:
  initContainers:
    - name: wait-for-service
      image: busybox:1.35
      command:
        - sh
        - -c
        - |
          MAX_ATTEMPTS=30
          ATTEMPT=0
          while [ $ATTEMPT -lt $MAX_ATTEMPTS ]; do
            if nc -z service 8080; then
              echo "Service is ready"
              exit 0
            fi
            ATTEMPT=$((ATTEMPT + 1))
            echo "Attempt $ATTEMPT/$MAX_ATTEMPTS: Waiting for service..."
            sleep 2
          done
          echo "Service failed to become ready"
          exit 1
  containers:
    - name: app
      image: myapp:1.0.0
```

### Multi-Container Pod with Shared Storage

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: app-pod
spec:
  initContainers:
    - name: init-shared
      image: busybox:1.35
      command:
        - sh
        - -c
        - |
          mkdir -p /shared/data
          echo "Shared storage initialized" > /shared/data/status.txt
      volumeMounts:
        - name: shared
          mountPath: /shared
  
  containers:
    - name: app
      image: myapp:1.0.0
      volumeMounts:
        - name: shared
          mountPath: /app/shared
    
    - name: sidecar
      image: sidecar:1.0
      volumeMounts:
        - name: shared
          mountPath: /sidecar/shared
  
  volumes:
    - name: shared
      emptyDir: {}
```

## Troubleshooting

### Check Init Container Status

```bash
# Describe pod to see init container status
kubectl describe pod app-pod

# View init container logs
kubectl logs app-pod -c init-db

# Check pod events
kubectl get events --field-selector involvedObject.name=app-pod
```

### Common Issues

**Init container stuck**:

```bash
# Check logs
kubectl logs app-pod -c init-db

# Increase timeout
kubectl set env pod app-pod INIT_TIMEOUT=300
```

**Sidecar consuming resources**:

```bash
# Set resource limits
kubectl set resources pod app-pod -c sidecar --limits=cpu=100m,memory=128Mi
```

## References

- [Init Containers](https://kubernetes.io/docs/concepts/workloads/pods/init-containers/)
- [Sidecar Containers](https://kubernetes.io/docs/concepts/workloads/pods/sidecar-containers/)
- [Pod Lifecycle](https://kubernetes.io/docs/concepts/workloads/pods/pod-lifecycle/)
