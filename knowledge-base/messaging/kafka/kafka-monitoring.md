# Kafka Monitoring

## Overview

Effective monitoring is essential for maintaining healthy Kafka clusters and ensuring reliable event-driven systems. This guide covers key metrics, monitoring tools, and alerting strategies.

## Key Metrics

### Broker Metrics

**UnderReplicatedPartitions**

- Number of partitions not fully replicated
- Should be 0 in healthy cluster
- Alert if > 0 for more than 5 minutes

**OfflinePartitionsCount**

- Partitions without a leader
- Critical metric - should always be 0
- Immediate alert if > 0

**ActiveControllerCount**

- Should be exactly 1 across cluster
- Alert if 0 or > 1

**RequestHandlerAvgIdlePercent**

- Percentage of time request handlers are idle
- Low values indicate high load
- Alert if < 20%

### Producer Metrics

**record-send-rate**

- Messages sent per second
- Track throughput trends

**record-error-rate**

- Failed sends per second
- Alert if > 1% of send rate

**request-latency-avg**

- Average request latency
- Alert if > 100ms

**buffer-available-bytes**

- Available buffer space
- Alert if consistently low

### Consumer Metrics

**records-lag-max**

- Maximum lag across all partitions
- Critical for real-time processing
- Alert based on SLA requirements

**records-consumed-rate**

- Messages consumed per second
- Track processing throughput

**fetch-latency-avg**

- Average fetch latency
- Alert if > 100ms

**commit-latency-avg**

- Average commit latency
- Alert if > 500ms

## Prometheus Configuration

### JMX Exporter

```yaml
# jmx_exporter_config.yml
lowercaseOutputName: true
lowercaseOutputLabelNames: true
rules:
  # Broker metrics
  - pattern: kafka.server<type=(.+), name=(.+)><>Value
    name: kafka_server_$1_$2
  
  # Producer metrics
  - pattern: kafka.producer<type=(.+), client-id=(.+), topic=(.+)><>(.+)
    name: kafka_producer_$1_$4
    labels:
      client_id: "$2"
      topic: "$3"
  
  # Consumer metrics
  - pattern: kafka.consumer<type=(.+), client-id=(.+), topic=(.+), partition=(.+)><>(.+)
    name: kafka_consumer_$1_$5
    labels:
      client_id: "$2"
      topic: "$3"
      partition: "$4"
```

### Prometheus Scrape Config

```yaml
# prometheus.yml
scrape_configs:
  - job_name: 'kafka-brokers'
    static_configs:
      - targets:
          - 'kafka-1:7071'
          - 'kafka-2:7071'
          - 'kafka-3:7071'
  
  - job_name: 'kafka-producers'
    static_configs:
      - targets:
          - 'order-service:8080'
          - 'payment-service:8080'
  
  - job_name: 'kafka-consumers'
    static_configs:
      - targets:
          - 'order-processor:8080'
          - 'notification-service:8080'
```

## Alerting Rules

```yaml
# kafka_alerts.yml
groups:
  - name: kafka_broker_alerts
    rules:
      - alert: KafkaUnderReplicatedPartitions
        expr: kafka_server_replicamanager_underreplicatedpartitions > 0
        for: 5m
        labels:
          severity: warning
        annotations:
          summary: "Kafka has under-replicated partitions"
          description: "{{ $value }} partitions are under-replicated"
      
      - alert: KafkaOfflinePartitions
        expr: kafka_controller_kafkacontroller_offlinepartitionscount > 0
        for: 1m
        labels:
          severity: critical
        annotations:
          summary: "Kafka has offline partitions"
          description: "{{ $value }} partitions are offline"
      
      - alert: KafkaNoActiveController
        expr: sum(kafka_controller_kafkacontroller_activecontrollercount) != 1
        for: 1m
        labels:
          severity: critical
        annotations:
          summary: "Kafka cluster has no active controller"
      
      - alert: KafkaBrokerHighLoad
        expr: kafka_server_kafkarequesthandlerpool_requesthandleravgidlepercent < 20
        for: 10m
        labels:
          severity: warning
        annotations:
          summary: "Kafka broker is under high load"
          description: "Request handler idle percent is {{ $value }}%"
  
  - name: kafka_consumer_alerts
    rules:
      - alert: KafkaConsumerLagHigh
        expr: kafka_consumer_fetch_manager_records_lag_max > 10000
        for: 5m
        labels:
          severity: warning
        annotations:
          summary: "Kafka consumer lag is high"
          description: "Consumer {{ $labels.client_id }} has lag of {{ $value }} messages"
      
      - alert: KafkaConsumerLagCritical
        expr: kafka_consumer_fetch_manager_records_lag_max > 100000
        for: 5m
        labels:
          severity: critical
        annotations:
          summary: "Kafka consumer lag is critical"
          description: "Consumer {{ $labels.client_id }} has lag of {{ $value }} messages"
      
      - alert: KafkaConsumerGroupNotConsuming
        expr: rate(kafka_consumer_fetch_manager_records_consumed_total[5m]) == 0
        for: 10m
        labels:
          severity: warning
        annotations:
          summary: "Kafka consumer group stopped consuming"
          description: "Consumer {{ $labels.client_id }} has not consumed messages for 10 minutes"
  
  - name: kafka_producer_alerts
    rules:
      - alert: KafkaProducerHighErrorRate
        expr: rate(kafka_producer_record_error_rate[5m]) > 0.01
        for: 5m
        labels:
          severity: warning
        annotations:
          summary: "Kafka producer has high error rate"
          description: "Producer {{ $labels.client_id }} error rate is {{ $value }}"
      
      - alert: KafkaProducerHighLatency
        expr: kafka_producer_request_latency_avg > 100
        for: 5m
        labels:
          severity: warning
        annotations:
          summary: "Kafka producer has high latency"
          description: "Producer {{ $labels.client_id }} latency is {{ $value }}ms"
```

## Grafana Dashboards

### Broker Dashboard

```json
{
  "dashboard": {
    "title": "Kafka Broker Metrics",
    "panels": [
      {
        "title": "Under-Replicated Partitions",
        "targets": [
          {
            "expr": "kafka_server_replicamanager_underreplicatedpartitions"
          }
        ]
      },
      {
        "title": "Messages In Per Second",
        "targets": [
          {
            "expr": "rate(kafka_server_brokertopicmetrics_messagesinpersec[5m])"
          }
        ]
      },
      {
        "title": "Bytes In Per Second",
        "targets": [
          {
            "expr": "rate(kafka_server_brokertopicmetrics_bytesinpersec[5m])"
          }
        ]
      },
      {
        "title": "Request Handler Idle %",
        "targets": [
          {
            "expr": "kafka_server_kafkarequesthandlerpool_requesthandleravgidlepercent"
          }
        ]
      }
    ]
  }
}
```

### Consumer Lag Dashboard

```json
{
  "dashboard": {
    "title": "Kafka Consumer Lag",
    "panels": [
      {
        "title": "Consumer Lag by Group",
        "targets": [
          {
            "expr": "kafka_consumer_fetch_manager_records_lag_max"
          }
        ]
      },
      {
        "title": "Records Consumed Rate",
        "targets": [
          {
            "expr": "rate(kafka_consumer_fetch_manager_records_consumed_total[5m])"
          }
        ]
      },
      {
        "title": "Fetch Latency",
        "targets": [
          {
            "expr": "kafka_consumer_fetch_manager_fetch_latency_avg"
          }
        ]
      }
    ]
  }
}
```

## Application Metrics

### Custom Metrics in Spring Boot

```kotlin
@Component
class KafkaMetrics(private val meterRegistry: MeterRegistry) {
    
    fun recordMessagePublished(topic: String, tenantId: UUID) {
        Counter.builder("kafka.messages.published")
            .tag("topic", topic)
            .tag("tenant_id", tenantId.toString())
            .register(meterRegistry)
            .increment()
    }
    
    fun recordMessageConsumed(topic: String, tenantId: UUID, processingTimeMs: Long) {
        Counter.builder("kafka.messages.consumed")
            .tag("topic", topic)
            .tag("tenant_id", tenantId.toString())
            .register(meterRegistry)
            .increment()
        
        Timer.builder("kafka.message.processing.time")
            .tag("topic", topic)
            .tag("tenant_id", tenantId.toString())
            .register(meterRegistry)
            .record(processingTimeMs, TimeUnit.MILLISECONDS)
    }
    
    fun recordProcessingError(topic: String, errorType: String) {
        Counter.builder("kafka.processing.errors")
            .tag("topic", topic)
            .tag("error_type", errorType)
            .register(meterRegistry)
            .increment()
    }
    
    fun recordDLQMessage(topic: String) {
        Counter.builder("kafka.dlq.messages")
            .tag("topic", topic)
            .register(meterRegistry)
            .increment()
    }
}
```

## Logging Best Practices

### Structured Logging

```kotlin
@Service
class OrderEventConsumer(
    private val logger: Logger = LoggerFactory.getLogger(javaClass)
) {
    
    @KafkaListener(topics = ["orders.order.created"])
    fun handleOrderCreated(
        @Payload event: OrderCreatedEvent,
        @Header(KafkaHeaders.RECEIVED_TOPIC) topic: String,
        @Header(KafkaHeaders.RECEIVED_PARTITION_ID) partition: Int,
        @Header(KafkaHeaders.OFFSET) offset: Long
    ) {
        MDC.put("tenant_id", event.tenantId.toString())
        MDC.put("event_id", event.eventId.toString())
        MDC.put("event_type", event.eventType)
        MDC.put("kafka_topic", topic)
        MDC.put("kafka_partition", partition.toString())
        MDC.put("kafka_offset", offset.toString())
        
        try {
            logger.info("Processing order created event")
            processOrder(event)
            logger.info("Successfully processed order created event")
        } catch (e: Exception) {
            logger.error("Failed to process order created event", e)
            throw e
        } finally {
            MDC.clear()
        }
    }
}
```

## Health Checks

### Kafka Health Indicator

```kotlin
@Component
class KafkaHealthIndicator(
    private val kafkaAdmin: AdminClient
) : HealthIndicator {
    
    override fun health(): Health {
        return try {
            val nodes = kafkaAdmin.describeCluster().nodes().get(5, TimeUnit.SECONDS)
            
            if (nodes.isEmpty()) {
                Health.down()
                    .withDetail("reason", "No Kafka brokers available")
                    .build()
            } else {
                Health.up()
                    .withDetail("brokers", nodes.size)
                    .withDetail("nodes", nodes.map { "${it.host()}:${it.port()}" })
                    .build()
            }
        } catch (e: Exception) {
            Health.down()
                .withDetail("reason", "Failed to connect to Kafka")
                .withException(e)
                .build()
        }
    }
}
```

## Best Practices

1. **Monitor consumer lag**: Critical for real-time systems
2. **Set up alerts**: Don't wait for users to report issues
3. **Track error rates**: Monitor DLQ and processing errors
4. **Use structured logging**: Include correlation IDs
5. **Monitor broker health**: Track under-replicated partitions
6. **Set SLAs**: Define acceptable lag thresholds
7. **Dashboard for each service**: Service-specific metrics
8. **Test alerts**: Verify alerting works
9. **Document runbooks**: How to respond to alerts
10. **Regular reviews**: Adjust thresholds based on patterns

## Related Topics

- [Kafka Fundamentals](./kafka-fundamentals.md)
- [Dead Letter Queues](./dead-letter-queues.md)
- [Tenant-Aware Topics](./tenant-aware-topics.md)
- [Idempotency and Exactly-Once](./idempotency-exactly-once.md)
