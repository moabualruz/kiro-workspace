# Persistent Volumes and Stateful Services

## Overview

Persistent Volumes (PVs) and Persistent Volume Claims (PVCs) provide storage for stateful applications. This guide covers storage provisioning, StatefulSets, and best practices for managing persistent data in Kubernetes.

## Storage Classes

### Define Storage Classes

```yaml
apiVersion: storage.k8s.io/v1
kind: StorageClass
metadata:
  name: fast-ssd
provisioner: kubernetes.io/aws-ebs
parameters:
  type: gp3
  iops: "3000"
  throughput: "125"
  encrypted: "true"
allowVolumeExpansion: true
volumeBindingMode: WaitForFirstConsumer
reclaimPolicy: Delete
```

### Storage Class Parameters

**AWS EBS**:

```yaml
provisioner: kubernetes.io/aws-ebs
parameters:
  type: gp3  # gp2, gp3, io1, io2, st1, sc1
  iops: "3000"
  throughput: "125"
  encrypted: "true"
  kmsKeyId: "arn:aws:kms:..."
```

**Azure Disk**:

```yaml
provisioner: kubernetes.io/azure-disk
parameters:
  storageaccounttype: Premium_LRS  # Standard_LRS, Standard_GRS, Premium_LRS
  kind: Managed
```

**Google Persistent Disk**:

```yaml
provisioner: kubernetes.io/gce-pd
parameters:
  type: pd-ssd  # pd-standard, pd-ssd, pd-balanced
  replication-type: regional-pd
```

**NFS**:

```yaml
provisioner: nfs.io/nfs
parameters:
  server: nfs-server.default.svc.cluster.local
  path: /exports
```

## Persistent Volume Claims

### Create PVC

```yaml
apiVersion: v1
kind: PersistentVolumeClaim
metadata:
  name: app-data
  namespace: prod-tenant-1
spec:
  accessModes:
    - ReadWriteOnce
  storageClassName: fast-ssd
  resources:
    requests:
      storage: 100Gi
```

### Access Modes

- **ReadWriteOnce (RWO)**: Single node read-write
- **ReadOnlyMany (ROX)**: Multiple nodes read-only
- **ReadWriteMany (RWX)**: Multiple nodes read-write
- **ReadWriteOncePod (RWOP)**: Single pod read-write

### Mount PVC in Pod

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: app-pod
spec:
  containers:
    - name: app
      image: myapp:1.0.0
      volumeMounts:
        - name: data
          mountPath: /data
  volumes:
    - name: data
      persistentVolumeClaim:
        claimName: app-data
```

## StatefulSets

### StatefulSet Configuration

```yaml
apiVersion: apps/v1
kind: StatefulSet
metadata:
  name: postgres
  namespace: prod-tenant-1
spec:
  serviceName: postgres
  replicas: 3
  selector:
    matchLabels:
      app: postgres
  template:
    metadata:
      labels:
        app: postgres
    spec:
      containers:
        - name: postgres
          image: postgres:15
          ports:
            - containerPort: 5432
              name: postgres
          env:
            - name: POSTGRES_PASSWORD
              valueFrom:
                secretKeyRef:
                  name: postgres-secret
                  key: password
          volumeMounts:
            - name: data
              mountPath: /var/lib/postgresql/data
          livenessProbe:
            exec:
              command:
                - /bin/sh
                - -c
                - pg_isready -U postgres
            initialDelaySeconds: 30
            periodSeconds: 10
          readinessProbe:
            exec:
              command:
                - /bin/sh
                - -c
                - pg_isready -U postgres
            initialDelaySeconds: 5
            periodSeconds: 10
  serviceName: postgres
  volumeClaimTemplates:
    - metadata:
        name: data
      spec:
        accessModes:
          - ReadWriteOnce
        storageClassName: fast-ssd
        resources:
          requests:
            storage: 100Gi
---
apiVersion: v1
kind: Service
metadata:
  name: postgres
  namespace: prod-tenant-1
spec:
  clusterIP: None
  selector:
    app: postgres
  ports:
    - port: 5432
      targetPort: 5432
```

### StatefulSet Characteristics

- **Stable network identity**: `postgres-0.postgres`, `postgres-1.postgres`, etc.
- **Ordered deployment**: Pods created sequentially
- **Ordered termination**: Pods terminated in reverse order
- **Persistent storage**: Each pod gets its own PVC

## Volume Expansion

### Enable Volume Expansion

```yaml
apiVersion: storage.k8s.io/v1
kind: StorageClass
metadata:
  name: expandable-ssd
provisioner: kubernetes.io/aws-ebs
allowVolumeExpansion: true
```

### Expand PVC

```bash
# Edit PVC
kubectl patch pvc app-data -p '{"spec":{"resources":{"requests":{"storage":"200Gi"}}}}'

# Or edit directly
kubectl edit pvc app-data
# Change storage: 100Gi to storage: 200Gi
```

## Backup and Restore

### Backup Strategy

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: backup-pod
spec:
  containers:
    - name: backup
      image: backup-tool:1.0.0
      volumeMounts:
        - name: data
          mountPath: /data
          readOnly: true
      command:
        - /bin/sh
        - -c
        - |
          tar czf /backup/data-$(date +%Y%m%d-%H%M%S).tar.gz /data
          aws s3 cp /backup/ s3://my-backup-bucket/ --recursive
  volumes:
    - name: data
      persistentVolumeClaim:
        claimName: app-data
  restartPolicy: Never
```

### Restore from Backup

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: restore-pod
spec:
  containers:
    - name: restore
      image: backup-tool:1.0.0
      volumeMounts:
        - name: data
          mountPath: /data
      command:
        - /bin/sh
        - -c
        - |
          aws s3 cp s3://my-backup-bucket/data-latest.tar.gz /tmp/
          tar xzf /tmp/data-latest.tar.gz -C /data
  volumes:
    - name: data
      persistentVolumeClaim:
        claimName: app-data
  restartPolicy: Never
```

## Snapshot and Clone

### Volume Snapshots

```yaml
apiVersion: snapshot.storage.k8s.io/v1
kind: VolumeSnapshot
metadata:
  name: app-data-snapshot
  namespace: prod-tenant-1
spec:
  volumeSnapshotClassName: csi-snapshotter
  source:
    persistentVolumeClaimName: app-data
```

### Restore from Snapshot

```yaml
apiVersion: v1
kind: PersistentVolumeClaim
metadata:
  name: app-data-restored
  namespace: prod-tenant-1
spec:
  dataSource:
    name: app-data-snapshot
    kind: VolumeSnapshot
    apiGroup: snapshot.storage.k8s.io
  accessModes:
    - ReadWriteOnce
  storageClassName: fast-ssd
  resources:
    requests:
      storage: 100Gi
```

## Local Volumes

### Local Storage

```yaml
apiVersion: storage.k8s.io/v1
kind: StorageClass
metadata:
  name: local-storage
provisioner: kubernetes.io/no-provisioner
volumeBindingMode: WaitForFirstConsumer
---
apiVersion: v1
kind: PersistentVolume
metadata:
  name: local-pv-1
spec:
  capacity:
    storage: 100Gi
  accessModes:
    - ReadWriteOnce
  persistentVolumeReclaimPolicy: Delete
  storageClassName: local-storage
  local:
    path: /mnt/data
  nodeAffinity:
    required:
      nodeSelectorTerms:
        - matchExpressions:
            - key: kubernetes.io/hostname
              operator: In
              values:
                - node-1
```

## Ephemeral Storage

### EmptyDir

Temporary storage for pod lifetime:

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: app-pod
spec:
  containers:
    - name: app
      image: myapp:1.0.0
      volumeMounts:
        - name: cache
          mountPath: /tmp/cache
  volumes:
    - name: cache
      emptyDir:
        sizeLimit: 1Gi
```

### Ephemeral Containers

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: app-pod
spec:
  containers:
    - name: app
      image: myapp:1.0.0
  ephemeralContainers:
    - name: debugger
      image: debug-tools:1.0.0
      stdin: true
      tty: true
```

## Storage Monitoring

### Monitor PVC Usage

```bash
# Check PVC status
kubectl get pvc -n prod-tenant-1

# Describe PVC
kubectl describe pvc app-data -n prod-tenant-1

# Check PV status
kubectl get pv

# Monitor disk usage
kubectl exec -it app-pod -n prod-tenant-1 -- df -h /data
```

### Prometheus Metrics

```yaml
# PVC usage percentage
(kubelet_volume_stats_used_bytes / kubelet_volume_stats_capacity_bytes) * 100

# PVC available space
kubelet_volume_stats_available_bytes
```

### Alert on Storage

```yaml
groups:
  - name: storage
    rules:
      - alert: PVCAlmostFull
        expr: |
          (kubelet_volume_stats_used_bytes / kubelet_volume_stats_capacity_bytes) > 0.9
        for: 5m
        annotations:
          summary: "PVC {{ $labels.persistentvolumeclaim }} is {{ $value | humanizePercentage }} full"
```

## Storage Best Practices

1. **Use appropriate storage classes** for different workload types
2. **Set resource requests** for storage capacity planning
3. **Enable volume expansion** for flexibility
4. **Implement backup strategies** for data protection
5. **Use StatefulSets** for stateful applications
6. **Monitor storage usage** for capacity management
7. **Implement retention policies** for snapshots
8. **Use local volumes** for high-performance workloads
9. **Separate data and logs** into different volumes
10. **Document storage architecture** for team clarity

## References

- [Kubernetes Persistent Volumes](https://kubernetes.io/docs/concepts/storage/persistent-volumes/)
- [Storage Classes](https://kubernetes.io/docs/concepts/storage/storage-classes/)
- [StatefulSets](https://kubernetes.io/docs/concepts/workloads/controllers/statefulset/)
- [Volume Snapshots](https://kubernetes.io/docs/concepts/storage/volume-snapshots/)
- [CSI (Container Storage Interface)](https://kubernetes-csi.github.io/)
