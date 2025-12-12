# Dead Letter Queues (DLQ)

## Overview

Dead Letter Queues (DLQs) are a critical pattern for handling messages that cannot be processed successfully. Instead of losing failed messages or blocking the consumer, DLQs provide a way to isolate problematic messages for later analysis and reprocessing.

## When to Use DLQs

### Use Cases

- **Poison messages**: Messages that cause consumer crashes
- **Validation failures**: Messages that don't match expected schema
- **Business logic errors**: Messages that violate business rules
- **Transient failures**: Temporary issues that may resolve later
- **Data quality issues**: Malformed or incomplete data

### When NOT to Use DLQs

- **Transient network errors**: Use retries instead
- **Expected business exceptions**: Handle in normal flow
- **Rate limiting**: Use backpressure mechanisms

## DLQ Implementation Patterns

### Pattern 1: Simple DLQ

Send failed messages to a dedicated DLQ topic.

```kotlin
class KafkaConsumerWithDLQ(
    private val consumer: KafkaConsumer<String, DomainEvent>,
    private val producer: KafkaProducer<String, FailedMessage>,
    private val dlqTopic: String = "dlq.all-events"
) {
    
    fun poll() {
        val records = consumer.poll(Duration.ofMillis(100))
        
        records.forEach { record ->
            try {
                processMessage(record.value())
                consumer.commitSync(mapOf(
                    TopicPartition(record.topic(), record.partition()) to
                    OffsetAndMetadata(record.offset() + 1)
                ))
            } catch (e: Exception) {
                logger.error("Failed to process message at offset ${record.offset()}", e)
                sendToDLQ(record, e)
                // Commit offset to move past failed message
                consumer.commitSync(mapOf(
                    TopicPartition(record.topic(), record.partition()) to
                    OffsetAndMetadata(record.offset() + 1)
                ))
            }
        }
    }
    
    private fun sendToDLQ(record: ConsumerRecord<String, DomainEvent>, error: Exception) {
        val failedMessage = FailedMessage(
            originalTopic = record.topic(),
            originalPartition = record.partition(),
            originalOffset = record.offset(),
            originalKey = record.key(),
            originalValue = record.value(),
            errorMessage = error.message ?: "Unknown error",
            errorStackTrace = error.stackTraceToString(),
            failedAt = Instant.now(),
            retryCount = 0
        )
        
        producer.send(ProducerRecord(dlqTopic, record.key(), failedMessage))
    }
}

data class FailedMessage(
    val originalTopic: String,
    val originalPartition: Int,
    val originalOffset: Long,
    val originalKey: String?,
    val originalValue: DomainEvent,
    val errorMessage: String,
    val errorStackTrace: String,
    val failedAt: Instant,
    val retryCount: Int
)
```

### Pattern 2: Topic-Specific DLQ

Create separate DLQ topics for each source topic.

```kotlin
class TopicSpecificDLQ(
    private val consumer: KafkaConsumer<String, DomainEvent>,
    private val producer: KafkaProducer<String, FailedMessage>
) {
    
    private fun getDLQTopic(originalTopic: String): String {
        return "$originalTopic.dlq"
    }
    
    private fun sendToDLQ(record: ConsumerRecord<String, DomainEvent>, error: Exception) {
        val dlqTopic = getDLQTopic(record.topic())
        val failedMessage = FailedMessage(
            originalTopic = record.topic(),
            originalPartition = record.partition(),
            originalOffset = record.offset(),
            originalKey = record.key(),
            originalValue = record.value(),
            errorMessage = error.message ?: "Unknown error",
            errorStackTrace = error.stackTraceToString(),
            failedAt = Instant.now(),
            retryCount = 0
        )
        
        producer.send(ProducerRecord(dlqTopic, record.key(), failedMessage))
    }
}
```

### Pattern 3: Retry with Backoff Before DLQ

Retry failed messages with exponential backoff before sending to DLQ.

```kotlin
class RetryingConsumer(
    private val consumer: KafkaConsumer<String, DomainEvent>,
    private val producer: KafkaProducer<String, DomainEvent>,
    private val dlqProducer: KafkaProducer<String, FailedMessage>,
    private val maxRetries: Int = 3
) {
    
    fun poll() {
        val records = consumer.poll(Duration.ofMillis(100))
        
        records.forEach { record ->
            val retryCount = getRetryCount(record)
            
            try {
                processMessage(record.value())
                consumer.commitSync(mapOf(
                    TopicPartition(record.topic(), record.partition()) to
                    OffsetAndMetadata(record.offset() + 1)
                ))
            } catch (e: Exception) {
                if (retryCount < maxRetries) {
                    // Send to retry topic with delay
                    sendToRetryTopic(record, retryCount + 1, e)
                } else {
                    // Max retries exceeded, send to DLQ
                    sendToDLQ(record, e, retryCount)
                }
                
                // Commit offset
                consumer.commitSync(mapOf(
                    TopicPartition(record.topic(), record.partition()) to
                    OffsetAndMetadata(record.offset() + 1)
                ))
            }
        }
    }
    
    private fun sendToRetryTopic(
        record: ConsumerRecord<String, DomainEvent>,
        retryCount: Int,
        error: Exception
    ) {
        val retryTopic = "${record.topic()}.retry"
        val delayMs = calculateBackoff(retryCount)
        
        val headers = RecordHeaders().apply {
            add("retry-count", retryCount.toString().toByteArray())
            add("original-topic", record.topic().toByteArray())
            add("retry-at", (System.currentTimeMillis() + delayMs).toString().toByteArray())
            add("error-message", (error.message ?: "").toByteArray())
        }
        
        val retryRecord = ProducerRecord(
            retryTopic,
            null,
            record.key(),
            record.value(),
            headers
        )
        
        producer.send(retryRecord)
    }
    
    private fun calculateBackoff(retryCount: Int): Long {
        // Exponential backoff: 1s, 2s, 4s, 8s, ...
        return (1000 * Math.pow(2.0, (retryCount - 1).toDouble())).toLong()
    }
    
    private fun getRetryCount(record: ConsumerRecord<String, DomainEvent>): Int {
        val header = record.headers().lastHeader("retry-count")
        return header?.value()?.let { String(it).toInt() } ?: 0
    }
}
```

### Pattern 4: Error-Type-Specific DLQs

Route to different DLQs based on error type.

```kotlin
class ErrorTypeDLQ(
    private val consumer: KafkaConsumer<String, DomainEvent>,
    private val producer: KafkaProducer<String, FailedMessage>
) {
    
    private fun getDLQTopic(error: Exception): String {
        return when (error) {
            is ValidationException -> "dlq.validation-errors"
            is SerializationException -> "dlq.serialization-errors"
            is BusinessRuleException -> "dlq.business-errors"
            is TimeoutException -> "dlq.timeout-errors"
            else -> "dlq.unknown-errors"
        }
    }
    
    private fun sendToDLQ(record: ConsumerRecord<String, DomainEvent>, error: Exception) {
        val dlqTopic = getDLQTopic(error)
        val failedMessage = FailedMessage(
            originalTopic = record.topic(),
            originalPartition = record.partition(),
            originalOffset = record.offset(),
            originalKey = record.key(),
            originalValue = record.value(),
            errorMessage = error.message ?: "Unknown error",
            errorType = error::class.simpleName ?: "Unknown",
            errorStackTrace = error.stackTraceToString(),
            failedAt = Instant.now(),
            retryCount = 0
        )
        
        producer.send(ProducerRecord(dlqTopic, record.key(), failedMessage))
    }
}
```

## DLQ Message Format

### Comprehensive Failed Message Schema

```kotlin
data class FailedMessage(
    // Original message metadata
    val originalTopic: String,
    val originalPartition: Int,
    val originalOffset: Long,
    val originalKey: String?,
    val originalValue: Any, // Original event
    val originalHeaders: Map<String, String>,
    
    // Error information
    val errorMessage: String,
    val errorType: String,
    val errorStackTrace: String,
    val errorCode: String? = null,
    
    // Retry information
    val retryCount: Int,
    val failedAt: Instant,
    val firstFailedAt: Instant? = null,
    
    // Context
    val consumerGroup: String,
    val consumerId: String,
    val tenantId: UUID? = null,
    
    // Metadata
    val dlqId: UUID = UUID.randomUUID(),
    val tags: Map<String, String> = emptyMap()
)
```

## DLQ Processing and Reprocessing

### DLQ Monitor and Alerting

```kotlin
@Service
class DLQMonitor(
    private val consumer: KafkaConsumer<String, FailedMessage>,
    private val alertService: AlertService,
    private val metricsRegistry: MeterRegistry
) {
    
    @Scheduled(fixedDelay = 60000) // Every minute
    fun monitorDLQ() {
        val dlqTopics = listOf("dlq.all-events", "dlq.validation-errors", "dlq.business-errors")
        
        dlqTopics.forEach { topic ->
            val partitions = consumer.partitionsFor(topic).map { TopicPartition(topic, it.partition()) }
            consumer.assign(partitions)
            
            val endOffsets = consumer.endOffsets(partitions)
            val currentOffsets = consumer.committed(partitions.toSet())
            
            partitions.forEach { partition ->
                val lag = endOffsets[partition]!! - (currentOffsets[partition]?.offset() ?: 0)
                
                // Record metric
                Gauge.builder("kafka.dlq.lag", lag) { it.toDouble() }
                    .tag("topic", topic)
                    .tag("partition", partition.partition().toString())
                    .register(metricsRegistry)
                
                // Alert if lag is high
                if (lag > 100) {
                    alertService.sendAlert(
                        severity = AlertSeverity.WARNING,
                        message = "High DLQ lag: $lag messages in $topic partition ${partition.partition()}"
                    )
                }
            }
        }
    }
}
```

### DLQ Reprocessing Service

```kotlin
@Service
class DLQReprocessor(
    private val dlqConsumer: KafkaConsumer<String, FailedMessage>,
    private val producer: KafkaProducer<String, DomainEvent>,
    private val maxRetries: Int = 5
) {
    
    fun reprocessDLQ(dlqTopic: String, filter: (FailedMessage) -> Boolean = { true }) {
        dlqConsumer.subscribe(listOf(dlqTopic))
        
        var processedCount = 0
        var retriedCount = 0
        var skippedCount = 0
        
        while (true) {
            val records = dlqConsumer.poll(Duration.ofMillis(100))
            if (records.isEmpty) break
            
            records.forEach { record ->
                val failedMessage = record.value()
                
                if (!filter(failedMessage)) {
                    skippedCount++
                    return@forEach
                }
                
                if (failedMessage.retryCount >= maxRetries) {
                    logger.warn("Message ${failedMessage.dlqId} exceeded max retries, skipping")
                    skippedCount++
                    return@forEach
                }
                
                try {
                    // Retry sending to original topic
                    val originalRecord = ProducerRecord(
                        failedMessage.originalTopic,
                        failedMessage.originalKey,
                        failedMessage.originalValue as DomainEvent
                    )
                    
                    producer.send(originalRecord).get()
                    retriedCount++
                    
                } catch (e: Exception) {
                    logger.error("Failed to reprocess message ${failedMessage.dlqId}", e)
                    // Send back to DLQ with incremented retry count
                    val updatedFailedMessage = failedMessage.copy(
                        retryCount = failedMessage.retryCount + 1,
                        failedAt = Instant.now()
                    )
                    producer.send(ProducerRecord(dlqTopic, record.key(), updatedFailedMessage))
                }
                
                processedCount++
            }
            
            dlqConsumer.commitSync()
        }
        
        logger.info("DLQ reprocessing complete: processed=$processedCount, retried=$retriedCount, skipped=$skippedCount")
    }
    
    // Reprocess specific message by ID
    fun reprocessMessage(dlqId: UUID) {
        reprocessDLQ("dlq.all-events") { it.dlqId == dlqId }
    }
    
    // Reprocess messages by error type
    fun reprocessByErrorType(errorType: String) {
        reprocessDLQ("dlq.all-events") { it.errorType == errorType }
    }
    
    // Reprocess messages by tenant
    fun reprocessByTenant(tenantId: UUID) {
        reprocessDLQ("dlq.all-events") { it.tenantId == tenantId }
    }
}
```

## DLQ Best Practices

### 1. Include Comprehensive Metadata

```kotlin
private fun sendToDLQ(record: ConsumerRecord<String, DomainEvent>, error: Exception) {
    val headers = mutableMapOf<String, String>()
    record.headers().forEach { header ->
        headers[header.key()] = String(header.value())
    }
    
    val failedMessage = FailedMessage(
        originalTopic = record.topic(),
        originalPartition = record.partition(),
        originalOffset = record.offset(),
        originalKey = record.key(),
        originalValue = record.value(),
        originalHeaders = headers,
        errorMessage = error.message ?: "Unknown error",
        errorType = error::class.simpleName ?: "Unknown",
        errorStackTrace = error.stackTraceToString(),
        retryCount = getRetryCount(record),
        failedAt = Instant.now(),
        firstFailedAt = getFirstFailedAt(record) ?: Instant.now(),
        consumerGroup = "order-processor-group",
        consumerId = InetAddress.getLocalHost().hostName,
        tenantId = record.value().tenantId
    )
    
    dlqProducer.send(ProducerRecord(dlqTopic, record.key(), failedMessage))
}
```

### 2. Set Appropriate Retention

```properties
# DLQ topics should have longer retention
log.retention.hours=720  # 30 days for DLQ
log.retention.bytes=-1   # Unlimited size
```

### 3. Monitor DLQ Metrics

```kotlin
@Component
class DLQMetrics(private val meterRegistry: MeterRegistry) {
    
    fun recordDLQMessage(topic: String, errorType: String) {
        Counter.builder("kafka.dlq.messages")
            .tag("topic", topic)
            .tag("error_type", errorType)
            .register(meterRegistry)
            .increment()
    }
    
    fun recordDLQReprocessing(topic: String, success: Boolean) {
        Counter.builder("kafka.dlq.reprocessing")
            .tag("topic", topic)
            .tag("success", success.toString())
            .register(meterRegistry)
            .increment()
    }
}
```

### 4. Implement Alerting

```yaml
# Prometheus alerting rules
groups:
  - name: dlq_alerts
    rules:
      - alert: HighDLQRate
        expr: rate(kafka_dlq_messages[5m]) > 10
        for: 5m
        labels:
          severity: warning
        annotations:
          summary: "High DLQ rate detected"
          description: "DLQ receiving {{ $value }} messages/sec"
      
      - alert: DLQBacklog
        expr: kafka_dlq_lag > 1000
        for: 10m
        labels:
          severity: critical
        annotations:
          summary: "Large DLQ backlog"
          description: "DLQ has {{ $value }} unprocessed messages"
```

## DLQ Anti-Patterns

1. **No DLQ**: Losing failed messages or blocking consumers
2. **Infinite retries**: Retrying forever without DLQ
3. **No monitoring**: Not tracking DLQ size and growth
4. **No reprocessing**: Never attempting to fix and retry
5. **Missing metadata**: Not capturing enough context
6. **Short retention**: Deleting DLQ messages too quickly
7. **No alerting**: Not notifying on DLQ issues

## Related Topics

- [Kafka Fundamentals](./kafka-fundamentals.md)
- [Idempotency and Exactly-Once](./idempotency-exactly-once.md)
- [Kafka Monitoring](./kafka-monitoring.md)
- [Event Schema Design](./event-schema-design.md)
