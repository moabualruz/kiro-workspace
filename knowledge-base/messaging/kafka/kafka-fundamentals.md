# Kafka Fundamentals

## Overview

Apache Kafka is a distributed event streaming platform designed for high-throughput, fault-tolerant, and scalable data pipelines. It serves as the backbone for event-driven architectures, enabling real-time data processing and communication between microservices.

## Core Concepts

### Topics

A **topic** is a category or feed name to which records are published. Topics in Kafka are multi-subscriber; a topic can have zero, one, or many consumers that subscribe to the data written to it.

**Key Characteristics**:

- Topics are split into partitions for parallelism
- Each partition is an ordered, immutable sequence of records
- Records are assigned a sequential ID called an **offset**
- Topics can be configured with retention policies (time-based or size-based)

**Naming Conventions**:

```
<domain>.<entity>.<event-type>
Examples:
- orders.order.created
- payments.payment.processed
- users.user.registered
```

### Partitions

**Partitions** enable Kafka to scale horizontally by distributing data across multiple brokers.

**Key Points**:

- Each partition is an ordered log of messages
- Messages within a partition are ordered by offset
- Partitions enable parallel processing by multiple consumers
- The number of partitions determines the maximum parallelism
- Partition key determines which partition a message goes to

**Partition Selection**:

```kotlin
// Explicit partition key (e.g., tenant ID, user ID)
val record = ProducerRecord(
    topic = "orders.order.created",
    key = tenantId.toString(), // Ensures all events for same tenant go to same partition
    value = orderCreatedEvent
)

// Round-robin if no key provided
val record = ProducerRecord(
    topic = "orders.order.created",
    value = orderCreatedEvent
)
```

**Best Practices**:

- Use partition keys for related events (e.g., all events for a tenant)
- Choose partition count based on expected throughput and consumer parallelism
- Start with 3-6 partitions per topic, scale as needed
- Avoid too many partitions (increases overhead)

### Replicas

**Replication** provides fault tolerance by maintaining copies of partitions across multiple brokers.

**Replication Factor**:

- Determines how many copies of each partition exist
- Recommended: 3 for production (tolerates 2 broker failures)
- One replica is the **leader** (handles reads/writes)
- Other replicas are **followers** (sync from leader)

**In-Sync Replicas (ISR)**:

- Replicas that are fully caught up with the leader
- Only ISR replicas can become the new leader
- `min.insync.replicas` setting ensures durability

```kotlin
// Producer configuration for durability
props[ProducerConfig.ACKS_CONFIG] = "all" // Wait for all ISR replicas
props["min.insync.replicas"] = "2" // At least 2 replicas must acknowledge
```

### Producers

**Producers** publish records to Kafka topics.

**Key Configuration**:

```kotlin
val props = Properties().apply {
    put(ProducerConfig.BOOTSTRAP_SERVERS_CONFIG, "localhost:9092")
    put(ProducerConfig.KEY_SERIALIZER_CLASS_CONFIG, StringSerializer::class.java.name)
    put(ProducerConfig.VALUE_SERIALIZER_CLASS_CONFIG, JsonSerializer::class.java.name)
    
    // Idempotence (exactly-once within partition)
    put(ProducerConfig.ENABLE_IDEMPOTENCE_CONFIG, true)
    
    // Durability
    put(ProducerConfig.ACKS_CONFIG, "all")
    
    // Retry configuration
    put(ProducerConfig.RETRIES_CONFIG, Int.MAX_VALUE)
    put(ProducerConfig.MAX_IN_FLIGHT_REQUESTS_PER_CONNECTION, 5)
    
    // Compression
    put(ProducerConfig.COMPRESSION_TYPE_CONFIG, "snappy")
}

val producer = KafkaProducer<String, OrderCreatedEvent>(props)
```

**Sending Messages**:

```kotlin
// Fire-and-forget (fastest, least reliable)
producer.send(record)

// Synchronous send (slowest, most reliable)
val metadata = producer.send(record).get()
println("Sent to partition ${metadata.partition()} at offset ${metadata.offset()}")

// Asynchronous send with callback (recommended)
producer.send(record) { metadata, exception ->
    if (exception != null) {
        logger.error("Failed to send message", exception)
        // Handle error (retry, DLQ, alert)
    } else {
        logger.info("Sent to partition ${metadata.partition()} at offset ${metadata.offset()}")
    }
}
```

### Consumers

**Consumers** read records from Kafka topics.

**Key Configuration**:

```kotlin
val props = Properties().apply {
    put(ConsumerConfig.BOOTSTRAP_SERVERS_CONFIG, "localhost:9092")
    put(ConsumerConfig.GROUP_ID_CONFIG, "order-processor-group")
    put(ConsumerConfig.KEY_DESERIALIZER_CLASS_CONFIG, StringDeserializer::class.java.name)
    put(ConsumerConfig.VALUE_DESERIALIZER_CLASS_CONFIG, JsonDeserializer::class.java.name)
    
    // Offset management
    put(ConsumerConfig.ENABLE_AUTO_COMMIT_CONFIG, false) // Manual commit for reliability
    put(ConsumerConfig.AUTO_OFFSET_RESET_CONFIG, "earliest") // Start from beginning if no offset
    
    // Fetch configuration
    put(ConsumerConfig.MAX_POLL_RECORDS_CONFIG, 500)
    put(ConsumerConfig.MAX_POLL_INTERVAL_MS_CONFIG, 300000) // 5 minutes
}

val consumer = KafkaConsumer<String, OrderCreatedEvent>(props)
consumer.subscribe(listOf("orders.order.created"))
```

**Consuming Messages**:

```kotlin
try {
    while (true) {
        val records = consumer.poll(Duration.ofMillis(100))
        
        for (record in records) {
            try {
                // Process message
                processOrder(record.value())
                
                // Commit offset after successful processing
                consumer.commitSync(mapOf(
                    TopicPartition(record.topic(), record.partition()) to 
                    OffsetAndMetadata(record.offset() + 1)
                ))
            } catch (e: Exception) {
                logger.error("Failed to process message at offset ${record.offset()}", e)
                // Handle error (retry, DLQ, skip)
            }
        }
    }
} finally {
    consumer.close()
}
```

### Consumer Groups

**Consumer groups** enable parallel processing and load balancing.

**Key Concepts**:

- Each consumer in a group is assigned a subset of partitions
- Each partition is consumed by exactly one consumer in the group
- If a consumer fails, its partitions are reassigned to other consumers
- Multiple consumer groups can read from the same topic independently

**Rebalancing**:

- Occurs when consumers join or leave the group
- Partitions are redistributed among active consumers
- Can cause temporary processing delays

```kotlin
// Consumer 1 in group "order-processor-group"
val consumer1 = KafkaConsumer<String, OrderCreatedEvent>(props)
consumer1.subscribe(listOf("orders.order.created"))

// Consumer 2 in same group (will get different partitions)
val consumer2 = KafkaConsumer<String, OrderCreatedEvent>(props)
consumer2.subscribe(listOf("orders.order.created"))

// Consumer in different group (will get all messages)
val propsAudit = props.clone() as Properties
propsAudit[ConsumerConfig.GROUP_ID_CONFIG] = "audit-group"
val consumerAudit = KafkaConsumer<String, OrderCreatedEvent>(propsAudit)
consumerAudit.subscribe(listOf("orders.order.created"))
```

## Message Ordering Guarantees

### Within a Partition

- Messages are **strictly ordered** within a partition
- Consumers read messages in the order they were written
- Use partition keys to ensure related messages go to the same partition

### Across Partitions

- **No ordering guarantee** across different partitions
- If global ordering is required, use a single partition (limits throughput)

```kotlin
// Ensure all orders for a tenant are ordered
val record = ProducerRecord(
    topic = "orders.order.created",
    key = tenantId.toString(), // Same tenant always goes to same partition
    value = orderCreatedEvent
)
```

## Retention Policies

### Time-Based Retention

```properties
# Keep messages for 7 days
log.retention.hours=168
```

### Size-Based Retention

```properties
# Keep up to 1GB per partition
log.retention.bytes=1073741824
```

### Compaction

```properties
# Keep only the latest value for each key
log.cleanup.policy=compact
```

**Use Cases for Compaction**:

- User profiles (keep latest state)
- Configuration data
- Reference data

## Performance Considerations

### Producer Performance

- **Batching**: Group multiple messages into a single request
- **Compression**: Reduce network bandwidth (snappy, lz4, gzip)
- **Async sends**: Don't wait for acknowledgment
- **Partition count**: More partitions = more parallelism

```kotlin
props[ProducerConfig.BATCH_SIZE_CONFIG] = 16384 // 16KB batches
props[ProducerConfig.LINGER_MS_CONFIG] = 10 // Wait 10ms to batch
props[ProducerConfig.COMPRESSION_TYPE_CONFIG] = "snappy"
```

### Consumer Performance

- **Fetch size**: Larger fetches reduce round trips
- **Poll interval**: Balance between throughput and latency
- **Parallel processing**: Use multiple consumers in a group
- **Commit strategy**: Batch commits for better performance

```kotlin
props[ConsumerConfig.FETCH_MIN_BYTES_CONFIG] = 1024 // Wait for 1KB
props[ConsumerConfig.FETCH_MAX_WAIT_MS_CONFIG] = 500 // Or 500ms
props[ConsumerConfig.MAX_POLL_RECORDS_CONFIG] = 500 // Process 500 records per poll
```

## Monitoring Metrics

### Producer Metrics

- `record-send-rate`: Messages sent per second
- `record-error-rate`: Failed sends per second
- `request-latency-avg`: Average request latency
- `buffer-available-bytes`: Available buffer space

### Consumer Metrics

- `records-consumed-rate`: Messages consumed per second
- `fetch-latency-avg`: Average fetch latency
- `records-lag-max`: Maximum lag across partitions
- `commit-latency-avg`: Average commit latency

### Broker Metrics

- `UnderReplicatedPartitions`: Partitions not fully replicated
- `OfflinePartitionsCount`: Partitions without a leader
- `ActiveControllerCount`: Should be 1 (leader election)
- `RequestHandlerAvgIdlePercent`: Broker utilization

## Common Patterns

### Request-Reply Pattern

```kotlin
// Producer sends request with reply topic
val replyTopic = "replies.${UUID.randomUUID()}"
val record = ProducerRecord(
    topic = "requests",
    value = Request(replyTopic = replyTopic, data = "...")
)
producer.send(record)

// Consumer listens on reply topic
val consumer = KafkaConsumer<String, Response>(props)
consumer.subscribe(listOf(replyTopic))
val response = consumer.poll(Duration.ofSeconds(30)).first()
```

### Fan-Out Pattern

```kotlin
// Single producer sends to multiple topics
val topics = listOf("topic1", "topic2", "topic3")
topics.forEach { topic ->
    producer.send(ProducerRecord(topic, event))
}
```

### Aggregation Pattern

```kotlin
// Multiple consumers aggregate data
val consumer = KafkaConsumer<String, Event>(props)
consumer.subscribe(listOf("events"))

val aggregator = mutableMapOf<String, Int>()
while (true) {
    val records = consumer.poll(Duration.ofMillis(100))
    records.forEach { record ->
        aggregator.merge(record.key(), 1, Int::plus)
    }
}
```

## Best Practices

1. **Use meaningful topic names**: Follow a consistent naming convention
2. **Set appropriate retention**: Balance storage costs with data needs
3. **Enable idempotence**: Prevent duplicate messages
4. **Use consumer groups**: Enable parallel processing
5. **Monitor consumer lag**: Detect processing bottlenecks
6. **Handle errors gracefully**: Implement retry logic and DLQs
7. **Use schema registry**: Enforce schema evolution
8. **Secure your cluster**: Enable authentication and encryption
9. **Test failure scenarios**: Simulate broker failures, network issues
10. **Document your topics**: Maintain a topic registry

## Related Topics

- [Event Schema Design](./event-schema-design.md)
- [Tenant-Aware Topics](./tenant-aware-topics.md)
- [Idempotency and Exactly-Once](./idempotency-exactly-once.md)
- [Dead Letter Queues](./dead-letter-queues.md)
- [Kafka Monitoring](./kafka-monitoring.md)
