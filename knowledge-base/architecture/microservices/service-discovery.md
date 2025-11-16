# Service Discovery

## Overview

Service discovery enables microservices to dynamically locate and communicate with each other without hardcoded addresses. Services register themselves, and clients query a registry to find available instances.

## Patterns

### Client-Side Discovery

Client queries service registry and selects an instance:

```kotlin
@Service
class ClientSideDiscoveryClient(
    private val discoveryClient: DiscoveryClient,
    private val restTemplate: RestTemplate
) {
    fun getUser(id: String): UserDto {
        // Query registry for user-service instances
        val instances = discoveryClient.getInstances("user-service")
        if (instances.isEmpty()) {
            throw ServiceUnavailableException("No user-service instances available")
        }
        
        // Select instance (round-robin)
        val instance = instances[Random.nextInt(instances.size)]
        val url = "http://${instance.host}:${instance.port}/api/v1/users/$id"
        
        return restTemplate.getForObject(url, UserDto::class.java)
            ?: throw UserNotFoundException(id)
    }
}
```

### Server-Side Discovery

Load balancer queries registry and routes requests:

```
Client -> Load Balancer -> Service Registry
                              |
                              v
                        [Service Instance 1]
                        [Service Instance 2]
                        [Service Instance 3]
```

## Eureka (Netflix)

### Server Configuration

```kotlin
@SpringBootApplication
@EnableEurekaServer
class EurekaServerApplication

fun main(args: Array<String>) {
    runApplication<EurekaServerApplication>(*args)
}
```

### Client Configuration

```kotlin
@SpringBootApplication
@EnableDiscoveryClient
class UserServiceApplication

fun main(args: Array<String>) {
    runApplication<UserServiceApplication>(*args)
}

@Configuration
class EurekaConfig {
    @Bean
    fun restTemplate(): RestTemplate {
        return RestTemplate()
    }
}
```

### Application Properties

```yaml
spring:
  application:
    name: user-service
  cloud:
    discovery:
      client:
        simple:
          instances:
            user-service:
            - uri: http://localhost:8081
            - uri: http://localhost:8082

eureka:
  client:
    serviceUrl:
      defaultZone: http://localhost:8761/eureka/
  instance:
    preferIpAddress: true
    leaseRenewalIntervalInSeconds: 10
    leaseExpirationDurationInSeconds: 30
```

## Consul (HashiCorp)

### Service Registration

```kotlin
@Configuration
class ConsulConfig {
    @Bean
    fun consulClient(): ConsulClient {
        return ConsulClient("localhost", 8500)
    }
}

@Service
class ConsulServiceRegistry(
    private val consulClient: ConsulClient
) {
    fun registerService(serviceName: String, port: Int) {
        val serviceId = "$serviceName-${UUID.randomUUID()}"
        
        val service = NewService().apply {
            id = serviceId
            name = serviceName
            address = InetAddress.getLocalHost().hostAddress
            this.port = port
            
            // Health check
            check = NewService.Check().apply {
                http = "http://${address}:${port}/health"
                interval = "10s"
                timeout = "5s"
            }
        }
        
        consulClient.agentServiceRegister(service)
    }
}
```

### Service Discovery

```kotlin
@Service
class ConsulServiceDiscovery(
    private val consulClient: ConsulClient
) {
    fun discoverService(serviceName: String): String {
        val services = consulClient.getHealthServices(serviceName, true, null).value
        if (services.isEmpty()) {
            throw ServiceUnavailableException("No $serviceName instances available")
        }
        
        val service = services[Random.nextInt(services.size)]
        val address = service.service.address
        val port = service.service.port
        
        return "http://$address:$port"
    }
}
```

## Kubernetes DNS

### Service Definition

```yaml
apiVersion: v1
kind: Service
metadata:
  name: user-service
spec:
  selector:
    app: user-service
  ports:
  - protocol: TCP
    port: 80
    targetPort: 8080
  type: ClusterIP
```

### Service Discovery

```kotlin
@Service
class KubernetesServiceDiscovery {
    fun discoverService(serviceName: String, namespace: String = "default"): String {
        // Kubernetes DNS: serviceName.namespace.svc.cluster.local
        return "http://$serviceName.$namespace.svc.cluster.local"
    }
}

@Service
class UserServiceClient(
    private val restTemplate: RestTemplate
) {
    fun getUser(id: String): UserDto {
        // Kubernetes handles load balancing and service discovery
        return restTemplate.getForObject(
            "http://user-service/api/v1/users/$id",
            UserDto::class.java
        ) ?: throw UserNotFoundException(id)
    }
}
```

## Load Balancing Strategies

### Round Robin

```kotlin
@Service
class RoundRobinLoadBalancer(
    private val discoveryClient: DiscoveryClient
) {
    private var currentIndex = 0
    
    fun selectInstance(serviceName: String): ServiceInstance {
        val instances = discoveryClient.getInstances(serviceName)
        if (instances.isEmpty()) {
            throw ServiceUnavailableException("No instances available")
        }
        
        val instance = instances[currentIndex % instances.size]
        currentIndex++
        return instance
    }
}
```

### Least Connections

```kotlin
@Service
class LeastConnectionsLoadBalancer(
    private val discoveryClient: DiscoveryClient
) {
    private val connectionCounts = ConcurrentHashMap<String, Int>()
    
    fun selectInstance(serviceName: String): ServiceInstance {
        val instances = discoveryClient.getInstances(serviceName)
        if (instances.isEmpty()) {
            throw ServiceUnavailableException("No instances available")
        }
        
        return instances.minByOrNull { instance ->
            connectionCounts.getOrDefault(instance.instanceId, 0)
        } ?: instances[0]
    }
    
    fun recordConnection(instanceId: String) {
        connectionCounts.merge(instanceId, 1, Int::plus)
    }
    
    fun releaseConnection(instanceId: String) {
        connectionCounts.merge(instanceId, -1, Int::plus)
    }
}
```

### Random

```kotlin
@Service
class RandomLoadBalancer(
    private val discoveryClient: DiscoveryClient
) {
    fun selectInstance(serviceName: String): ServiceInstance {
        val instances = discoveryClient.getInstances(serviceName)
        if (instances.isEmpty()) {
            throw ServiceUnavailableException("No instances available")
        }
        
        return instances[Random.nextInt(instances.size)]
    }
}
```

## Health Checks

### Liveness Probe

```kotlin
@RestController
@RequestMapping("/health")
class HealthController {
    @GetMapping("/live")
    fun liveness(): ResponseEntity<Map<String, String>> {
        return ResponseEntity.ok(mapOf("status" to "UP"))
    }
}
```

### Readiness Probe

```kotlin
@RestController
@RequestMapping("/health")
class HealthController(
    private val databaseHealthIndicator: DatabaseHealthIndicator
) {
    @GetMapping("/ready")
    fun readiness(): ResponseEntity<Map<String, String>> {
        val dbHealth = databaseHealthIndicator.health()
        
        return if (dbHealth.status == Status.UP) {
            ResponseEntity.ok(mapOf("status" to "READY"))
        } else {
            ResponseEntity.status(HttpStatus.SERVICE_UNAVAILABLE)
                .body(mapOf("status" to "NOT_READY"))
        }
    }
}
```

## Kotlin Code Example: Complete Service Discovery

```kotlin
@Configuration
class ServiceDiscoveryConfig {
    @Bean
    fun discoveryClient(): DiscoveryClient {
        return EurekaDiscoveryClient()
    }
    
    @Bean
    fun loadBalancer(discoveryClient: DiscoveryClient): LoadBalancer {
        return RoundRobinLoadBalancer(discoveryClient)
    }
}

@Service
class ResilientServiceClient(
    private val discoveryClient: DiscoveryClient,
    private val loadBalancer: LoadBalancer,
    private val restTemplate: RestTemplate
) {
    fun callService(serviceName: String, path: String): String {
        val instances = discoveryClient.getInstances(serviceName)
        if (instances.isEmpty()) {
            throw ServiceUnavailableException("No $serviceName instances available")
        }
        
        var lastException: Exception? = null
        
        // Try each instance
        for (instance in instances) {
            try {
                val url = "http://${instance.host}:${instance.port}$path"
                return restTemplate.getForObject(url, String::class.java)
                    ?: throw ServiceException("Empty response")
            } catch (ex: Exception) {
                lastException = ex
                logger.warn("Failed to call $serviceName at ${instance.host}:${instance.port}", ex)
            }
        }
        
        throw ServiceUnavailableException(
            "All $serviceName instances failed",
            lastException
        )
    }
}

@RestController
@RequestMapping("/health")
class HealthController(
    private val databaseHealthIndicator: DatabaseHealthIndicator,
    private val cacheHealthIndicator: CacheHealthIndicator
) {
    @GetMapping("/live")
    fun liveness(): ResponseEntity<Map<String, String>> {
        return ResponseEntity.ok(mapOf("status" to "UP"))
    }
    
    @GetMapping("/ready")
    fun readiness(): ResponseEntity<Map<String, String>> {
        val dbHealth = databaseHealthIndicator.health()
        val cacheHealth = cacheHealthIndicator.health()
        
        return if (dbHealth.status == Status.UP && cacheHealth.status == Status.UP) {
            ResponseEntity.ok(mapOf("status" to "READY"))
        } else {
            ResponseEntity.status(HttpStatus.SERVICE_UNAVAILABLE)
                .body(mapOf("status" to "NOT_READY"))
        }
    }
}

@Service
class ServiceRegistry(
    private val discoveryClient: DiscoveryClient
) {
    fun registerService(serviceName: String, port: Int) {
        logger.info("Registering service: $serviceName on port $port")
        // Registration handled by Spring Cloud Discovery
    }
    
    fun deregisterService(serviceName: String) {
        logger.info("Deregistering service: $serviceName")
        // Deregistration handled by Spring Cloud Discovery
    }
}
```

## Monitoring Service Discovery

### Key Metrics

- Service instance count
- Service registration/deregistration rate
- Service discovery latency
- Health check failures
- Load balancer distribution

### Example Monitoring

```kotlin
@Component
class ServiceDiscoveryMetrics(
    private val meterRegistry: MeterRegistry,
    private val discoveryClient: DiscoveryClient
) {
    @Scheduled(fixedDelay = 30000)
    fun recordMetrics() {
        val services = discoveryClient.services
        
        services.forEach { serviceName ->
            val instances = discoveryClient.getInstances(serviceName)
            
            Gauge.builder("service.instances") { instances.size.toDouble() }
                .tag("service", serviceName)
                .register(meterRegistry)
        }
    }
}
```

## Common Pitfalls

1. **No Health Checks**: Services not removed when unhealthy
2. **Stale Registrations**: Services not deregistered on shutdown
3. **Network Partitions**: Discovery client can't reach registry
4. **Load Balancer Bias**: Uneven distribution across instances
5. **No Caching**: Every request queries registry
6. **Slow Discovery**: High latency in service discovery
7. **No Monitoring**: Can't detect discovery issues

## Related Patterns

- [API Gateway Patterns](./api-gateway-patterns.md)
- [Circuit Breakers & Retries](./circuit-breakers-retries.md)
- [Service Mesh Integration](./service-mesh-integration.md)
- [Kubernetes Deployment](../../../operations/kubernetes/)
