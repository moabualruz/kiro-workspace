# Scaling and High Availability for Real-Time Communication

This guide covers horizontal scaling strategies, load balancing, session affinity, and distributed messaging for real-time systems.

## Scaling Challenges

### Stateful vs Stateless

**Stateful Protocols** (WebSocket, WebRTC):

- Maintain connection state on server
- Require sticky sessions
- Memory usage grows with connections
- Horizontal scaling challenging

**Stateless Protocols** (gRPC, MQTT, SSE):

- No connection state on server
- Easy horizontal scaling
- Load balancing straightforward
- Better resource utilization

---

## Load Balancing Strategies

### Sticky Sessions (Session Affinity)

```nginx
# nginx.conf
upstream websocket_backend {
    least_conn;
    server backend1:8080;
    server backend2:8080;
    server backend3:8080;
}

server {
    listen 80;
    
    location /ws {
        proxy_pass http://websocket_backend;
        proxy_http_version 1.1;
        proxy_set_header Upgrade $http_upgrade;
        proxy_set_header Connection "upgrade";
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        
        # Enable sticky sessions
        proxy_cookie_path / "/";
        proxy_cookie_flags ~ secure httponly samesite=lax;
    }
}
```

### ALB (AWS Application Load Balancer)

```hcl
# Terraform configuration
resource "aws_lb_target_group" "websocket" {
  name        = "websocket-tg"
  port        = 8080
  protocol    = "HTTP"
  vpc_id      = aws_vpc.main.id
  
  stickiness {
    type            = "lb_cookie"
    enabled         = true
    cookie_duration = 86400
  }
  
  health_check {
    healthy_threshold   = 2
    unhealthy_threshold = 2
    timeout             = 3
    interval            = 30
    path                = "/health"
    matcher             = "200"
  }
}
```

---

## Redis Pub/Sub for Scaling

### Redis Pub/Sub Architecture

```
Server 1 ──┐
           ├─→ Redis Pub/Sub ──→ Server 1
Server 2 ──┤                  ──→ Server 2
           ├─→ Redis Pub/Sub ──→ Server 3
Server 3 ──┘
```

### Spring Boot Redis Integration

```kotlin
// RedisMessagePublisher.kt
import org.springframework.data.redis.core.RedisTemplate
import org.springframework.stereotype.Service

@Service
class RedisMessagePublisher(
    private val redisTemplate: RedisTemplate<String, String>
) {
    
    fun publishMessage(channel: String, message: String) {
        redisTemplate.convertAndSend(channel, message)
    }
    
    fun broadcastToTenant(tenantId: String, message: String) {
        val channel = "tenant:$tenantId:messages"
        redisTemplate.convertAndSend(channel, message)
    }
}

// RedisMessageSubscriber.kt
import org.springframework.data.redis.connection.Message
import org.springframework.data.redis.connection.MessageListener
import org.springframework.stereotype.Service

@Service
class RedisMessageSubscriber : MessageListener {
    
    override fun onMessage(message: Message, pattern: ByteArray?) {
        val channel = String(message.channel)
        val payload = String(message.body)
        
        println("Received on $channel: $payload")
        
        // Broadcast to connected WebSocket clients
        broadcastToClients(channel, payload)
    }
    
    private fun broadcastToClients(channel: String, payload: String) {
        // Implementation
    }
}

// Redis Configuration
@Configuration
class RedisConfig {
    
    @Bean
    fun messageListenerContainer(
        connectionFactory: RedisConnectionFactory,
        subscriber: RedisMessageSubscriber
    ): RedisMessageListenerContainer {
        val container = RedisMessageListenerContainer()
        container.setConnectionFactory(connectionFactory)
        container.addMessageListener(subscriber, PatternTopic("tenant:*:messages"))
        return container
    }
}
```

---

## Kafka Backplane for Scaling

### Kafka Architecture

```
Server 1 ──┐
           ├─→ Kafka Topic ──→ Server 1
Server 2 ──┤                ──→ Server 2
           ├─→ Kafka Topic ──→ Server 3
Server 3 ──┘
```

### Spring Boot Kafka Integration

```kotlin
// KafkaMessageProducer.kt
import org.springframework.kafka.core.KafkaTemplate
import org.springframework.stereotype.Service

@Service
class KafkaMessageProducer(
    private val kafkaTemplate: KafkaTemplate<String, String>
) {
    
    fun sendMessage(topic: String, message: String) {
        kafkaTemplate.send(topic, message)
    }
    
    fun broadcastToTenant(tenantId: String, message: String) {
        val topic = "tenant-$tenantId-messages"
        kafkaTemplate.send(topic, message)
    }
}

// KafkaMessageConsumer.kt
import org.springframework.kafka.annotation.KafkaListener
import org.springframework.stereotype.Service

@Service
class KafkaMessageConsumer {
    
    @KafkaListener(topics = ["tenant-*-messages"], groupId = "websocket-group")
    fun consumeMessage(message: String) {
        println("Received: $message")
        
        // Broadcast to connected WebSocket clients
        broadcastToClients(message)
    }
    
    private fun broadcastToClients(message: String) {
        // Implementation
    }
}

// Kafka Configuration
@Configuration
class KafkaConfig {
    
    @Bean
    fun kafkaTemplate(producerFactory: ProducerFactory<String, String>): KafkaTemplate<String, String> {
        return KafkaTemplate(producerFactory)
    }
}
```

---

## Connection State Management

### Distributed Session Store

```kotlin
// DistributedSessionStore.kt
import org.springframework.data.redis.core.RedisTemplate
import org.springframework.stereotype.Service

@Service
class DistributedSessionStore(
    private val redisTemplate: RedisTemplate<String, String>
) {
    
    fun storeConnection(
        sessionId: String,
        tenantId: String,
        userId: String,
        serverId: String
    ) {
        val key = "session:$sessionId"
        val value = """{"tenantId": "$tenantId", "userId": "$userId", "serverId": "$serverId"}"""
        
        redisTemplate.opsForValue().set(key, value, Duration.ofHours(1))
    }
    
    fun getConnection(sessionId: String): ConnectionInfo? {
        val value = redisTemplate.opsForValue().get("session:$sessionId")
        return value?.let { parseConnectionInfo(it) }
    }
    
    fun removeConnection(sessionId: String) {
        redisTemplate.delete("session:$sessionId")
    }
    
    private fun parseConnectionInfo(json: String): ConnectionInfo {
        // Parse JSON and return ConnectionInfo
        return ConnectionInfo("", "", "")
    }
}

data class ConnectionInfo(
    val tenantId: String,
    val userId: String,
    val serverId: String
)
```

---

## Horizontal Scaling Patterns

### Service Discovery

```kotlin
// ServiceRegistry.kt
import org.springframework.cloud.client.discovery.DiscoveryClient
import org.springframework.stereotype.Service

@Service
class ServiceRegistry(
    private val discoveryClient: DiscoveryClient
) {
    
    fun getAvailableServers(serviceName: String): List<String> {
        return discoveryClient.getInstances(serviceName)
            .map { "${it.host}:${it.port}" }
    }
    
    fun getServerForTenant(tenantId: String): String {
        val servers = getAvailableServers("websocket-service")
        
        // Consistent hashing to route same tenant to same server
        val hash = tenantId.hashCode() % servers.size
        return servers[hash.coerceAtLeast(0)]
    }
}
```

### Consistent Hashing

```kotlin
// ConsistentHashRing.kt
import java.security.MessageDigest

class ConsistentHashRing(private val servers: List<String>) {
    
    private val ring = mutableMapOf<Long, String>()
    private val virtualNodes = 150
    
    init {
        servers.forEach { server ->
            repeat(virtualNodes) { i ->
                val hash = hash("$server:$i")
                ring[hash] = server
            }
        }
    }
    
    fun getServer(key: String): String {
        val hash = hash(key)
        val sortedHashes = ring.keys.sorted()
        
        val targetHash = sortedHashes.firstOrNull { it >= hash }
            ?: sortedHashes.first()
        
        return ring[targetHash] ?: servers.first()
    }
    
    private fun hash(key: String): Long {
        val md = MessageDigest.getInstance("MD5")
        val digest = md.digest(key.toByteArray())
        return digest.take(8).fold(0L) { acc, byte ->
            (acc shl 8) or (byte.toLong() and 0xFF)
        }
    }
}
```

---

## Auto-Scaling

### Kubernetes HPA Configuration

```yaml
# hpa.yaml
apiVersion: autoscaling/v2
kind: HorizontalPodAutoscaler
metadata:
  name: websocket-hpa
spec:
  scaleTargetRef:
    apiVersion: apps/v1
    kind: Deployment
    name: websocket-service
  minReplicas: 3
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
  - type: Pods
    pods:
      metric:
        name: websocket_connections
      target:
        type: AverageValue
        averageValue: "1000"
```

---

## Connection Pooling

### Connection Pool Management

```kotlin
// ConnectionPoolManager.kt
import java.util.concurrent.ConcurrentHashMap

class ConnectionPoolManager(
    private val maxConnectionsPerServer: Int = 10000
) {
    
    private val pools = ConcurrentHashMap<String, ConnectionPool>()
    
    fun getPool(serverId: String): ConnectionPool {
        return pools.computeIfAbsent(serverId) {
            ConnectionPool(maxConnectionsPerServer)
        }
    }
    
    fun addConnection(serverId: String, connection: Connection): Boolean {
        return getPool(serverId).add(connection)
    }
    
    fun removeConnection(serverId: String, connection: Connection) {
        getPool(serverId).remove(connection)
    }
    
    fun getPoolStats(): Map<String, PoolStats> {
        return pools.mapValues { (_, pool) -> pool.getStats() }
    }
}

class ConnectionPool(private val maxSize: Int) {
    
    private val connections = mutableListOf<Connection>()
    
    fun add(connection: Connection): Boolean {
        return if (connections.size < maxSize) {
            connections.add(connection)
            true
        } else {
            false
        }
    }
    
    fun remove(connection: Connection) {
        connections.remove(connection)
    }
    
    fun getStats(): PoolStats {
        return PoolStats(
            activeConnections = connections.size,
            maxConnections = maxSize,
            utilizationPercent = (connections.size * 100) / maxSize
        )
    }
}

data class PoolStats(
    val activeConnections: Int,
    val maxConnections: Int,
    val utilizationPercent: Int
)

data class Connection(
    val id: String,
    val tenantId: String,
    val userId: String
)
```

---

## Best Practices

1. **Use Sticky Sessions**: For stateful protocols
2. **Implement Service Discovery**: For dynamic scaling
3. **Use Consistent Hashing**: For tenant routing
4. **Monitor Connection Pools**: Track utilization
5. **Implement Circuit Breakers**: For resilience
6. **Use Distributed Caching**: For session state
7. **Implement Graceful Shutdown**: For zero-downtime deployments
8. **Monitor Metrics**: Track connections, latency, errors

---

## Related Guides

- [WebSocket Patterns](./websocket-patterns.md)
- [Security Patterns](./security-patterns.md)
- [Observability & Metrics](./observability-metrics.md)

---

**Last Updated**: November 2025
