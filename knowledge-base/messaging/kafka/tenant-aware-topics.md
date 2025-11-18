# Tenant-Aware Topics

## Overview

In multi-tenant SaaS systems, proper tenant isolation in Kafka is critical for security, performance, and compliance. This guide covers strategies for implementing tenant-aware Kafka topics with proper isolation, routing, and monitoring.

## Tenant Isolation Strategies

### Strategy 1: Tenant Prefix in Topic Name (Recommended)

Create separate topics for each tenant using a naming convention.

**Pattern**: `<tenant-id>.<domain>.<entity>.<event-type>`

```
tenant-123e4567.orders.order.created
tenant-123e4567.payments.payment.processed
tenant-789abc12.orders.order.created
tenant-789abc12.payments.payment.processed
```

**Pros**:

- Complete isolation (separate topics per tenant)
- Easy to apply tenant-specific configurations
- Simple ACL management
- Clear audit trail
- Easy to delete tenant data (delete topics)

**Cons**:

- Topic proliferation (many tenants = many topics)
- Higher broker overhead
- More complex consumer management
- Harder to implement cross-tenant analytics

**When to Use**:

- High-security requirements (healthcare, finance)
- Compliance requirements (GDPR, HIPAA)
- Tenants with different SLAs
- Small to medium number of tenants (< 1000)

**Implementation**:

```kotlin
class TenantAwareProducer(
    private val tenantContext: TenantContext,
    private val producer: KafkaProducer<String, DomainEvent>
) {
    fun send(eventType: String, event: DomainEvent) {
        val topic = "${tenantContext.tenantId}.$eventType"
        val record = ProducerRecord(topic, event.aggregateId.toString(), event)
        producer.send(record)
    }
}

// Usage
val producer = TenantAwareProducer(tenantContext, kafkaProducer)
producer.send("orders.order.created", orderCreatedEvent)
```

### Strategy 2: Shared Topic with Tenant ID in Message Key

Use shared topics with tenant ID as the partition key.

**Pattern**: `<domain>.<entity>.<event-type>`

```
orders.order.created  (all tenants)
payments.payment.processed  (all tenants)
```

**Message Key**: `<tenant-id>:<aggregate-id>`

**Pros**:

- Fewer topics to manage
- Lower broker overhead
- Easier cross-tenant analytics
- Simpler consumer management
- Better for large number of tenants

**Cons**:

- Shared resources (noisy neighbor problem)
- More complex ACL management
- Harder to apply tenant-specific configurations
- Cannot easily delete tenant data

**When to Use**:

- Large number of tenants (> 1000)
- Similar SLAs across tenants
- Lower security requirements
- Need for cross-tenant analytics

**Implementation**:

```kotlin
class SharedTopicProducer(
    private val tenantContext: TenantContext,
    private val producer: KafkaProducer<String, DomainEvent>
) {
    fun send(topic: String, event: DomainEvent) {
        // Use tenant ID as partition key for isolation
        val key = "${tenantContext.tenantId}:${event.aggregateId}"
        val record = ProducerRecord(topic, key, event)
        producer.send(record)
    }
}

// Consumer filters by tenant
class SharedTopicConsumer(
    private val tenantContext: TenantContext,
    private val consumer: KafkaConsumer<String, DomainEvent>
) {
    fun poll(): List<DomainEvent> {
        val records = consumer.poll(Duration.ofMillis(100))
        return records
            .filter { it.value().tenantId == tenantContext.tenantId }
            .map { it.value() }
    }
}
```

### Strategy 3: Hybrid Approach

Use tenant-specific topics for high-value tenants and shared topics for others.

```
// Premium tenants
tenant-premium-123.orders.order.created
tenant-premium-456.orders.order.created

// Standard tenants (shared)
standard.orders.order.created
```

**When to Use**:

- Mixed tenant tiers (enterprise vs. standard)
- Different SLA requirements
- Cost optimization

## Tenant Context Propagation

### In Event Payload

Include tenant ID in every event.

```kotlin
interface DomainEvent {
    val eventId: UUID
    val tenantId: UUID  // Required for all events
    val aggregateId: UUID
    // ... other fields
}

data class OrderCreatedEvent(
    override val eventId: UUID = UUID.randomUUID(),
    override val tenantId: UUID,
    override val aggregateId: UUID,
    val order: OrderData
) : DomainEvent
```

### In Message Headers

Add tenant ID as a Kafka header for filtering.

```kotlin
fun sendWithTenantHeader(event: DomainEvent) {
    val headers = RecordHeaders().apply {
        add("tenantId", event.tenantId.toString().toByteArray())
        add("tenantSchema", tenantContext.schema.toByteArray())
    }
    
    val record = ProducerRecord(
        topic = "orders.order.created",
        partition = null,
        key = event.aggregateId.toString(),
        value = event,
        headers = headers
    )
    
    producer.send(record)
}

// Consumer filters by header
fun consumeForTenant(tenantId: UUID): List<DomainEvent> {
    val records = consumer.poll(Duration.ofMillis(100))
    return records
        .filter { record ->
            val tenantHeader = record.headers().lastHeader("tenantId")
            tenantHeader?.value()?.let { String(it) } == tenantId.toString()
        }
        .map { it.value() }
}
```

## Topic Configuration Per Tenant

### Retention Policies

Different tenants may have different retention requirements.

```kotlin
// Premium tenant: 90 days retention
val premiumConfig = mapOf(
    "retention.ms" to (90 * 24 * 60 * 60 * 1000).toString(),
    "retention.bytes" to "10737418240" // 10GB
)

// Standard tenant: 7 days retention
val standardConfig = mapOf(
    "retention.ms" to (7 * 24 * 60 * 60 * 1000).toString(),
    "retention.bytes" to "1073741824" // 1GB
)

adminClient.createTopics(listOf(
    NewTopic("tenant-premium-123.orders.order.created", 6, 3)
        .configs(premiumConfig),
    NewTopic("tenant-standard-456.orders.order.created", 3, 3)
        .configs(standardConfig)
))
```

### Partition Count

Adjust partitions based on tenant throughput.

```kotlin
fun calculatePartitions(tenantTier: TenantTier): Int {
    return when (tenantTier) {
        TenantTier.ENTERPRISE -> 12  // High throughput
        TenantTier.PREMIUM -> 6      // Medium throughput
        TenantTier.STANDARD -> 3     // Low throughput
    }
}

val partitions = calculatePartitions(tenant.tier)
adminClient.createTopics(listOf(
    NewTopic("tenant-${tenant.id}.orders.order.created", partitions, 3)
))
```

## Access Control (ACLs)

### Tenant-Specific ACLs

Restrict access to tenant-specific topics.

```bash
# Grant producer access to tenant topics
kafka-acls --bootstrap-server localhost:9092 \
  --add \
  --allow-principal User:tenant-123-producer \
  --operation Write \
  --topic tenant-123.*

# Grant consumer access to tenant topics
kafka-acls --bootstrap-server localhost:9092 \
  --add \
  --allow-principal User:tenant-123-consumer \
  --operation Read \
  --topic tenant-123.* \
  --group tenant-123-consumer-group
```

### Programmatic ACL Management

```kotlin
class TenantAclManager(private val adminClient: AdminClient) {
    
    fun grantProducerAccess(tenantId: UUID, principal: String) {
        val acl = AclBinding(
            ResourcePattern(ResourceType.TOPIC, "tenant-$tenantId.*", PatternType.PREFIXED),
            AccessControlEntry(principal, "*", AclOperation.WRITE, AclPermissionType.ALLOW)
        )
        adminClient.createAcls(listOf(acl))
    }
    
    fun grantConsumerAccess(tenantId: UUID, principal: String, groupId: String) {
        val topicAcl = AclBinding(
            ResourcePattern(ResourceType.TOPIC, "tenant-$tenantId.*", PatternType.PREFIXED),
            AccessControlEntry(principal, "*", AclOperation.READ, AclPermissionType.ALLOW)
        )
        
        val groupAcl = AclBinding(
            ResourcePattern(ResourceType.GROUP, groupId, PatternType.LITERAL),
            AccessControlEntry(principal, "*", AclOperation.READ, AclPermissionType.ALLOW)
        )
        
        adminClient.createAcls(listOf(topicAcl, groupAcl))
    }
    
    fun revokeAllAccess(tenantId: UUID) {
        val filter = AclBindingFilter(
            ResourcePatternFilter(ResourceType.TOPIC, "tenant-$tenantId.*", PatternType.PREFIXED),
            AccessControlEntryFilter.ANY
        )
        adminClient.deleteAcls(listOf(filter))
    }
}
```

## Tenant Onboarding

### Automated Topic Provisioning

```kotlin
class TenantOnboardingService(
    private val adminClient: AdminClient,
    private val aclManager: TenantAclManager
) {
    
    fun provisionTenant(tenant: Tenant) {
        // 1. Create topics
        val topics = listOf(
            "orders.order.created",
            "orders.order.updated",
            "payments.payment.processed",
            "users.user.registered"
        ).map { eventType ->
            val topicName = "tenant-${tenant.id}.$eventType"
            val partitions = calculatePartitions(tenant.tier)
            val config = getTenantConfig(tenant.tier)
            NewTopic(topicName, partitions, 3).configs(config)
        }
        
        adminClient.createTopics(topics).all().get()
        
        // 2. Set up ACLs
        aclManager.grantProducerAccess(tenant.id, "User:tenant-${tenant.id}-producer")
        aclManager.grantConsumerAccess(tenant.id, "User:tenant-${tenant.id}-consumer", "tenant-${tenant.id}-group")
        
        // 3. Initialize monitoring
        setupTenantMonitoring(tenant.id)
        
        logger.info("Provisioned Kafka topics for tenant ${tenant.id}")
    }
    
    private fun getTenantConfig(tier: TenantTier): Map<String, String> {
        return when (tier) {
            TenantTier.ENTERPRISE -> mapOf(
                "retention.ms" to (90 * 24 * 60 * 60 * 1000).toString(),
                "retention.bytes" to "10737418240",
                "min.insync.replicas" to "2"
            )
            TenantTier.PREMIUM -> mapOf(
                "retention.ms" to (30 * 24 * 60 * 60 * 1000).toString(),
                "retention.bytes" to "5368709120",
                "min.insync.replicas" to "2"
            )
            TenantTier.STANDARD -> mapOf(
                "retention.ms" to (7 * 24 * 60 * 60 * 1000).toString(),
                "retention.bytes" to "1073741824",
                "min.insync.replicas" to "1"
            )
        }
    }
}
```

## Tenant Offboarding

### Data Deletion

```kotlin
class TenantOffboardingService(
    private val adminClient: AdminClient,
    private val aclManager: TenantAclManager
) {
    
    fun offboardTenant(tenantId: UUID, archiveData: Boolean = true) {
        // 1. Archive data if required
        if (archiveData) {
            archiveTenantData(tenantId)
        }
        
        // 2. Revoke ACLs
        aclManager.revokeAllAccess(tenantId)
        
        // 3. Delete topics
        val topics = adminClient.listTopics().names().get()
            .filter { it.startsWith("tenant-$tenantId.") }
        
        adminClient.deleteTopics(topics).all().get()
        
        // 4. Clean up monitoring
        removeTenantMonitoring(tenantId)
        
        logger.info("Offboarded tenant $tenantId from Kafka")
    }
    
    private fun archiveTenantData(tenantId: UUID) {
        // Export to S3/MinIO for compliance
        val topics = adminClient.listTopics().names().get()
            .filter { it.startsWith("tenant-$tenantId.") }
        
        topics.forEach { topic ->
            exportTopicToArchive(topic, tenantId)
        }
    }
}
```

## Monitoring and Alerting

### Per-Tenant Metrics

```kotlin
class TenantMetricsCollector(
    private val meterRegistry: MeterRegistry
) {
    
    fun recordMessageSent(tenantId: UUID, topic: String) {
        Counter.builder("kafka.messages.sent")
            .tag("tenant_id", tenantId.toString())
            .tag("topic", topic)
            .register(meterRegistry)
            .increment()
    }
    
    fun recordMessageConsumed(tenantId: UUID, topic: String, lagMs: Long) {
        Counter.builder("kafka.messages.consumed")
            .tag("tenant_id", tenantId.toString())
            .tag("topic", topic)
            .register(meterRegistry)
            .increment()
        
        Gauge.builder("kafka.consumer.lag.ms", lagMs) { it.toDouble() }
            .tag("tenant_id", tenantId.toString())
            .tag("topic", topic)
            .register(meterRegistry)
    }
    
    fun recordProcessingError(tenantId: UUID, topic: String, error: String) {
        Counter.builder("kafka.processing.errors")
            .tag("tenant_id", tenantId.toString())
            .tag("topic", topic)
            .tag("error_type", error)
            .register(meterRegistry)
            .increment()
    }
}
```

### Tenant-Specific Alerts

```yaml
# Prometheus alerting rules
groups:
  - name: tenant_kafka_alerts
    rules:
      - alert: TenantHighConsumerLag
        expr: kafka_consumer_lag_ms{tenant_id="123e4567"} > 60000
        for: 5m
        labels:
          severity: warning
          tenant_id: "123e4567"
        annotations:
          summary: "High consumer lag for tenant {{ $labels.tenant_id }}"
          description: "Consumer lag is {{ $value }}ms for tenant {{ $labels.tenant_id }}"
      
      - alert: TenantHighErrorRate
        expr: rate(kafka_processing_errors{tenant_id="123e4567"}[5m]) > 0.1
        for: 5m
        labels:
          severity: critical
          tenant_id: "123e4567"
        annotations:
          summary: "High error rate for tenant {{ $labels.tenant_id }}"
          description: "Error rate is {{ $value }} for tenant {{ $labels.tenant_id }}"
```

## Cross-Tenant Analytics

### Aggregation Across Tenants

```kotlin
class CrossTenantAnalytics(
    private val consumer: KafkaConsumer<String, DomainEvent>
) {
    
    fun aggregateOrdersByTenant(): Map<UUID, Int> {
        val orderCounts = mutableMapOf<UUID, Int>()
        
        // Subscribe to all tenant topics
        val topics = listOf("tenant-*.orders.order.created")
        consumer.subscribe(Pattern.compile("tenant-.*\\.orders\\.order\\.created"))
        
        while (true) {
            val records = consumer.poll(Duration.ofMillis(100))
            records.forEach { record ->
                val tenantId = record.value().tenantId
                orderCounts.merge(tenantId, 1, Int::plus)
            }
        }
        
        return orderCounts
    }
}
```

## Best Practices

1. **Choose the right strategy**: Tenant-specific topics for high security, shared topics for scale
2. **Include tenant ID everywhere**: In event payload, message key, and headers
3. **Automate provisioning**: Use scripts or services for tenant onboarding
4. **Monitor per tenant**: Track metrics and set alerts for each tenant
5. **Plan for growth**: Consider topic proliferation with tenant-specific topics
6. **Implement ACLs**: Restrict access to tenant data
7. **Test isolation**: Verify tenants cannot access each other's data
8. **Document topology**: Maintain a registry of tenant topics
9. **Plan for offboarding**: Have a process to delete or archive tenant data
10. **Use consistent naming**: Follow a standard naming convention

## Anti-Patterns to Avoid

1. **No tenant isolation**: Sharing topics without tenant ID in key/payload
2. **Hardcoded tenant IDs**: Use configuration or service discovery
3. **Manual provisioning**: Automate topic creation and ACL management
4. **No monitoring**: Track tenant-specific metrics
5. **Ignoring compliance**: Consider data residency and retention requirements
6. **Over-provisioning**: Don't create topics for inactive tenants
7. **No cleanup**: Delete topics when tenants are offboarded

## Related Topics

- [Kafka Fundamentals](./kafka-fundamentals.md)
- [Event Schema Design](./event-schema-design.md)
- [Kafka Monitoring](./kafka-monitoring.md)
- [Idempotency and Exactly-Once](./idempotency-exactly-once.md)
