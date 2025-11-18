# MinIO High Availability

## Overview

MinIO provides enterprise-grade high availability through erasure coding, distributed architecture, and replication strategies. This guide covers deployment patterns, disaster recovery, and fault tolerance.

## Erasure Coding

Erasure coding is MinIO's core data protection mechanism, providing redundancy without the storage overhead of traditional replication.

### How Erasure Coding Works

Erasure coding splits objects into data and parity shards distributed across multiple drives:

```
Original Object (10MB)
    ↓
Split into shards
    ↓
┌────┬────┬────┬────┬────┬────┐
│ D1 │ D2 │ D3 │ D4 │ P1 │ P2 │  (Data + Parity shards)
└────┴────┴────┴────┴────┴────┘
    ↓
Distributed across drives
```

**Key Concepts**:

- **Data Shards**: Original data split into N parts
- **Parity Shards**: Calculated redundancy information
- **Erasure Set**: Group of drives storing shards
- **Parity Ratio**: Number of parity shards (e.g., EC:4 = 4 parity shards)

### Erasure Coding Configurations

MinIO supports various EC configurations:

| Configuration | Data Shards | Parity Shards | Total Drives | Fault Tolerance | Storage Efficiency |
|--------------|-------------|---------------|--------------|-----------------|-------------------|
| EC:1         | N-1         | 1             | N            | 1 drive         | ~90%              |
| EC:2         | N-2         | 2             | N            | 2 drives        | ~80%              |
| EC:3         | N-3         | 3             | N            | 3 drives        | ~70%              |
| EC:4         | N-4         | 4             | N            | 4 drives        | ~60%              |

**Example**: 16-drive deployment with EC:4

- 12 data shards + 4 parity shards
- Can lose any 4 drives without data loss
- 75% storage efficiency (12/16)

### Configuring Erasure Coding

**Environment Variable**:

```bash
# Set storage class for standard objects (EC:4)
export MINIO_STORAGE_CLASS_STANDARD="EC:4"

# Set storage class for reduced redundancy (EC:2)
export MINIO_STORAGE_CLASS_RRS="EC:2"

# Start MinIO
minio server /data{1...16}
```

**Using mc**:

```bash
# Set bucket storage class
mc admin config set myminio storage_class \
  standard="EC:4" \
  rrs="EC:2"

# Restart MinIO
mc admin service restart myminio
```

## Distributed Deployment

### Multi-Node Deployment

Deploy MinIO across multiple nodes for high availability:

**4-Node Deployment (16 drives total)**:

```bash
# On each node, run:
minio server \
  http://node{1...4}/data{1...4} \
  --console-address ":9001"
```

**Directory Structure**:

```
node1: /data1, /data2, /data3, /data4
node2: /data1, /data2, /data3, /data4
node3: /data1, /data2, /data3, /data4
node4: /data1, /data2, /data3, /data4
```

### Docker Compose Deployment

```yaml
version: '3.8'

services:
  minio1:
    image: minio/minio:latest
    hostname: minio1
    volumes:
      - data1-1:/data1
      - data1-2:/data2
    environment:
      MINIO_ROOT_USER: minioadmin
      MINIO_ROOT_PASSWORD: minioadmin
      MINIO_STORAGE_CLASS_STANDARD: "EC:2"
    command: server http://minio{1...4}/data{1...2} --console-address ":9001"
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:9000/minio/health/live"]
      interval: 30s
      timeout: 20s
      retries: 3

  minio2:
    image: minio/minio:latest
    hostname: minio2
    volumes:
      - data2-1:/data1
      - data2-2:/data2
    environment:
      MINIO_ROOT_USER: minioadmin
      MINIO_ROOT_PASSWORD: minioadmin
      MINIO_STORAGE_CLASS_STANDARD: "EC:2"
    command: server http://minio{1...4}/data{1...2} --console-address ":9001"

  minio3:
    image: minio/minio:latest
    hostname: minio3
    volumes:
      - data3-1:/data1
      - data3-2:/data2
    environment:
      MINIO_ROOT_USER: minioadmin
      MINIO_ROOT_PASSWORD: minioadmin
      MINIO_STORAGE_CLASS_STANDARD: "EC:2"
    command: server http://minio{1...4}/data{1...2} --console-address ":9001"

  minio4:
    image: minio/minio:latest
    hostname: minio4
    volumes:
      - data4-1:/data1
      - data4-2:/data2
    environment:
      MINIO_ROOT_USER: minioadmin
      MINIO_ROOT_PASSWORD: minioadmin
      MINIO_STORAGE_CLASS_STANDARD: "EC:2"
    command: server http://minio{1...4}/data{1...2} --console-address ":9001"

  nginx:
    image: nginx:alpine
    ports:
      - "9000:9000"
      - "9001:9001"
    volumes:
      - ./nginx.conf:/etc/nginx/nginx.conf:ro
    depends_on:
      - minio1
      - minio2
      - minio3
      - minio4

volumes:
  data1-1:
  data1-2:
  data2-1:
  data2-2:
  data3-1:
  data3-2:
  data4-1:
  data4-2:
```

**nginx.conf**:

```nginx
events {
    worker_connections 1024;
}

http {
    upstream minio_servers {
        least_conn;
        server minio1:9000;
        server minio2:9000;
        server minio3:9000;
        server minio4:9000;
    }

    upstream minio_console {
        least_conn;
        server minio1:9001;
        server minio2:9001;
        server minio3:9001;
        server minio4:9001;
    }

    server {
        listen 9000;
        
        location / {
            proxy_pass http://minio_servers;
            proxy_set_header Host $host;
            proxy_set_header X-Real-IP $remote_addr;
            proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
            proxy_set_header X-Forwarded-Proto $scheme;
            
            # Timeouts
            proxy_connect_timeout 300;
            proxy_send_timeout 300;
            proxy_read_timeout 300;
            send_timeout 300;
        }
    }

    server {
        listen 9001;
        
        location / {
            proxy_pass http://minio_console;
            proxy_set_header Host $host;
            proxy_set_header X-Real-IP $remote_addr;
            proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
            proxy_set_header X-Forwarded-Proto $scheme;
        }
    }
}
```

## Replication

### Bucket Replication

Replicate data between MinIO deployments for disaster recovery:

**Configure Replication**:

```bash
# Add remote target
mc admin bucket remote add myminio/source-bucket \
  https://remote-minio.example.com/target-bucket \
  --service "replication" \
  --access-key "remote-access-key" \
  --secret-key "remote-secret-key"

# Enable replication
mc replicate add myminio/source-bucket \
  --remote-bucket "arn:minio:replication::remote-id:target-bucket" \
  --replicate "delete,delete-marker,existing-objects"

# Check replication status
mc replicate status myminio/source-bucket
```

**Replication Types**:

1. **One-way replication**: Source → Target
2. **Two-way replication**: Bidirectional sync
3. **Multi-site replication**: Multiple targets

### Site Replication

Synchronize entire MinIO deployments:

```bash
# On primary site
mc admin replicate add site1 \
  https://site1.example.com \
  --access-key "site1-key" \
  --secret-key "site1-secret"

# Add secondary site
mc admin replicate add site2 \
  https://site2.example.com \
  --access-key "site2-key" \
  --secret-key "site2-secret"

# Enable site replication
mc admin replicate enable site1 site2

# Check status
mc admin replicate status site1
```

## Disaster Recovery

### Backup Strategies

**1. Bucket Replication**:

- Continuous replication to secondary site
- Near real-time recovery
- Automatic failover capability

**2. Periodic Snapshots**:

```bash
# Create snapshot using mc mirror
mc mirror --preserve myminio/production-bucket /backup/snapshot-$(date +%Y%m%d)

# Restore from snapshot
mc mirror /backup/snapshot-20241116 myminio/production-bucket
```

**3. Versioning + Lifecycle**:

- Enable versioning for point-in-time recovery
- Use lifecycle policies to manage old versions

### Recovery Procedures

**Scenario 1: Single Drive Failure**:

```bash
# MinIO automatically heals using erasure coding
# Monitor healing progress
mc admin heal myminio/

# Check drive status
mc admin info myminio
```

**Scenario 2: Node Failure**:

```bash
# MinIO continues operating with remaining nodes
# Replace failed node and restart
minio server http://node{1...4}/data{1...4}

# MinIO automatically rebalances data
```

**Scenario 3: Site Failure**:

```bash
# Failover to secondary site
# Update DNS or load balancer to point to secondary site

# Verify data integrity
mc admin heal --recursive secondary-minio/

# When primary site recovers, resync
mc replicate resync primary-minio/bucket
```

### Disaster Recovery Testing

```kotlin
class DisasterRecoveryTester(
    private val primaryS3Client: S3Client,
    private val secondaryS3Client: S3Client
) {
    
    fun testFailover(bucketName: String): FailoverTestResult {
        val startTime = Instant.now()
        
        // 1. Write test object to primary
        val testKey = "dr-test-${System.currentTimeMillis()}"
        val testData = "Disaster Recovery Test".toByteArray()
        
        primaryS3Client.putObject(
            { it.bucket(bucketName).key(testKey) },
            RequestBody.fromBytes(testData)
        )
        
        // 2. Wait for replication
        Thread.sleep(5000)
        
        // 3. Verify object exists on secondary
        val secondaryExists = try {
            secondaryS3Client.headObject { it.bucket(bucketName).key(testKey) }
            true
        } catch (e: Exception) {
            false
        }
        
        // 4. Simulate primary failure and read from secondary
        val secondaryData = if (secondaryExists) {
            secondaryS3Client.getObjectAsBytes { 
                it.bucket(bucketName).key(testKey) 
            }.asByteArray()
        } else {
            null
        }
        
        // 5. Cleanup
        primaryS3Client.deleteObject { it.bucket(bucketName).key(testKey) }
        
        val duration = Duration.between(startTime, Instant.now())
        
        return FailoverTestResult(
            success = secondaryExists && secondaryData?.contentEquals(testData) == true,
            replicationTime = duration,
            dataIntegrity = secondaryData?.contentEquals(testData) ?: false
        )
    }
    
    fun testRecoveryPointObjective(bucketName: String): Duration {
        // Measure time between write and replication
        val testKey = "rpo-test-${System.currentTimeMillis()}"
        val testData = "RPO Test".toByteArray()
        
        val writeTime = Instant.now()
        primaryS3Client.putObject(
            { it.bucket(bucketName).key(testKey) },
            RequestBody.fromBytes(testData)
        )
        
        // Poll secondary until object appears
        var replicatedTime: Instant? = null
        for (i in 1..60) {
            try {
                secondaryS3Client.headObject { it.bucket(bucketName).key(testKey) }
                replicatedTime = Instant.now()
                break
            } catch (e: Exception) {
                Thread.sleep(1000)
            }
        }
        
        // Cleanup
        primaryS3Client.deleteObject { it.bucket(bucketName).key(testKey) }
        
        return if (replicatedTime != null) {
            Duration.between(writeTime, replicatedTime)
        } else {
            Duration.ofSeconds(Long.MAX_VALUE)
        }
    }
}

data class FailoverTestResult(
    val success: Boolean,
    val replicationTime: Duration,
    val dataIntegrity: Boolean
)
```

## Load Balancing

### NGINX Load Balancer

See nginx.conf example above for basic load balancing.

**Advanced Configuration**:

```nginx
upstream minio_servers {
    least_conn;
    server minio1:9000 max_fails=3 fail_timeout=30s;
    server minio2:9000 max_fails=3 fail_timeout=30s;
    server minio3:9000 max_fails=3 fail_timeout=30s;
    server minio4:9000 max_fails=3 fail_timeout=30s;
    
    keepalive 32;
}

server {
    listen 9000;
    
    # Health check endpoint
    location /minio/health/live {
        proxy_pass http://minio_servers;
    }
    
    location / {
        proxy_pass http://minio_servers;
        proxy_http_version 1.1;
        proxy_set_header Connection "";
        
        # Timeouts
        proxy_connect_timeout 300;
        proxy_send_timeout 300;
        proxy_read_timeout 300;
        
        # Buffer settings
        proxy_buffering off;
        proxy_request_buffering off;
    }
}
```

### HAProxy Load Balancer

```haproxy
global
    maxconn 4096

defaults
    mode http
    timeout connect 5s
    timeout client 50s
    timeout server 50s

frontend minio_frontend
    bind *:9000
    default_backend minio_backend

backend minio_backend
    balance leastconn
    option httpchk GET /minio/health/live
    server minio1 minio1:9000 check
    server minio2 minio2:9000 check
    server minio3 minio3:9000 check
    server minio4 minio4:9000 check
```

## Monitoring and Alerts

### Health Checks

```kotlin
class MinIOHealthChecker(private val endpoints: List<String>) {
    
    fun checkClusterHealth(): ClusterHealthStatus {
        val nodeStatuses = endpoints.map { endpoint ->
            checkNodeHealth(endpoint)
        }
        
        val healthyNodes = nodeStatuses.count { it.healthy }
        val totalNodes = nodeStatuses.size
        
        return ClusterHealthStatus(
            healthy = healthyNodes >= (totalNodes / 2 + 1), // Quorum
            healthyNodes = healthyNodes,
            totalNodes = totalNodes,
            nodeStatuses = nodeStatuses
        )
    }
    
    private fun checkNodeHealth(endpoint: String): NodeHealthStatus {
        return try {
            val url = URL("$endpoint/minio/health/live")
            val connection = url.openConnection() as HttpURLConnection
            connection.requestMethod = "GET"
            connection.connectTimeout = 5000
            connection.readTimeout = 5000
            
            val responseCode = connection.responseCode
            
            NodeHealthStatus(
                endpoint = endpoint,
                healthy = responseCode == 200,
                responseCode = responseCode
            )
        } catch (e: Exception) {
            NodeHealthStatus(
                endpoint = endpoint,
                healthy = false,
                responseCode = null,
                error = e.message
            )
        }
    }
}

data class ClusterHealthStatus(
    val healthy: Boolean,
    val healthyNodes: Int,
    val totalNodes: Int,
    val nodeStatuses: List<NodeHealthStatus>
)

data class NodeHealthStatus(
    val endpoint: String,
    val healthy: Boolean,
    val responseCode: Int?,
    val error: String? = null
)
```

## Best Practices

### Deployment

1. **Use erasure coding**: Minimum EC:2 for production
2. **Distribute across failure domains**: Spread nodes across racks/zones
3. **Use load balancer**: Distribute traffic evenly
4. **Monitor drive health**: Replace failing drives promptly
5. **Plan capacity**: Account for erasure coding overhead

### Replication

1. **Enable versioning**: Protect against accidental deletion
2. **Test failover**: Regular DR drills
3. **Monitor replication lag**: Alert on delays
4. **Secure replication**: Use TLS for cross-site replication
5. **Document procedures**: Clear failover and recovery steps

### Performance

1. **Use NVMe drives**: For best performance
2. **Dedicated network**: Separate storage network
3. **Tune OS**: Optimize file system and network settings
4. **Connection pooling**: Reuse connections
5. **Monitor metrics**: Track throughput and latency

## References

- [MinIO Erasure Coding](https://min.io/docs/minio/linux/operations/concepts/erasure-coding.html)
- [MinIO Distributed Deployment](https://min.io/docs/minio/linux/operations/install-deploy-manage/deploy-minio-multi-node-multi-drive.html)
- [MinIO Replication](https://min.io/docs/minio/linux/administration/bucket-replication.html)
- [MinIO Site Replication](https://min.io/docs/minio/linux/operations/install-deploy-manage/multi-site-replication.html)
