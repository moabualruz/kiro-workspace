package {{package}}.domain.events.publishers

import {{package}}.domain.events.DomainEvent
import {{package}}.domain.events.EventEnvelope
import {{package}}.domain.events.EventSerializer
import org.apache.kafka.clients.producer.ProducerRecord
import org.apache.kafka.common.header.internals.RecordHeader
import org.slf4j.LoggerFactory
import org.springframework.kafka.core.KafkaTemplate
import org.springframework.kafka.support.SendResult
import org.springframework.stereotype.Component
import java.util.concurrent.CompletableFuture
import java.util.concurrent.TimeUnit

/**
 * Event publisher using Apache Kafka.
 *
 * Characteristics:
 * - External event publishing (across services)
 * - Asynchronous by default
 * - Persistent (events stored in Kafka topics)
 * - Guaranteed delivery with retries
 * - Suitable for microservices mode
 * - Supports event replay and debugging
 *
 * Use Cases:
 * - Microservices mode
 * - Events that need to cross service boundaries
 * - Events that require guaranteed delivery
 * - Events that need to be replayed
 * - Integration events
 *
 * Topic Naming Convention:
 * - Pattern: {topicPrefix}.{tenantId}.{aggregateType}.{eventType}
 * - Example: events.tenant-123.User.UserCreated
 * - Alternative: {topicPrefix}.{aggregateType}.{eventType} (single topic per event type)
 *
 * Partitioning Strategy:
 * - Key: tenantId (ensures all events for a tenant go to same partition)
 * - Maintains event ordering per tenant
 * - Enables parallel processing across tenants
 *
 * @see <a href="https://docs.spring.io/spring-kafka/reference/kafka/sending-messages.html">Spring Kafka Sending Messages</a>
 */
@Component
class KafkaEventPublisher(
    private val kafkaTemplate: KafkaTemplate<String, String>,
    private val eventSerializer: EventSerializer,
    private val config: EventPublisherConfig = EventPublisherConfig()
) : EventPublisher {

    private val logger = LoggerFactory.getLogger(KafkaEventPublisher::class.java)

    override fun publish(event: DomainEvent) {
        try {
            val future = publishAsync(event)
            future.get(config.publishTimeout, TimeUnit.MILLISECONDS)
        } catch (e: Exception) {
            logger.error(
                "Failed to publish Kafka event: {} (eventId={})",
                event.eventType,
                event.eventId,
                e
            )
            throw EventPublishingException.UnknownError(
                "Failed to publish Kafka event: ${event.eventType}",
                e
            )
        }
    }

    override fun publishAsync(event: DomainEvent): CompletableFuture<Void> {
        return CompletableFuture.runAsync {
            try {
                val topic = buildTopicName(event)
                val key = event.tenantId.toString()
                val envelope = EventEnvelope.from(event, eventSerializer)
                val value = eventSerializer.serializeToString(envelope)

                val record = ProducerRecord(topic, key, value).apply {
                    headers().add(RecordHeader("eventType", event.eventType.toByteArray()))
                    headers().add(RecordHeader("eventVersion", event.version.toString().toByteArray()))
                    headers().add(RecordHeader("aggregateType", event.aggregateType.toByteArray()))
                    headers().add(RecordHeader("tenantId", event.tenantId.toString().toByteArray()))
                }

                logger.debug(
                    "Publishing Kafka event to topic {}: {} (eventId={}, tenantId={}, aggregateId={})",
                    topic,
                    event.eventType,
                    event.eventId,
                    event.tenantId,
                    event.aggregateId
                )

                val sendResult: CompletableFuture<SendResult<String, String>> = kafkaTemplate.send(record)

                sendResult.whenComplete { result, ex ->
                    if (ex != null) {
                        logger.error(
                            "Failed to publish Kafka event: {} (eventId={})",
                            event.eventType,
                            event.eventId,
                            ex
                        )
                    } else {
                        logger.info(
                            "Published Kafka event to topic {} partition {}: {} (eventId={}, offset={})",
                            result.recordMetadata.topic(),
                            result.recordMetadata.partition(),
                            event.eventType,
                            event.eventId,
                            result.recordMetadata.offset()
                        )
                    }
                }

                sendResult.get(config.publishTimeout, TimeUnit.MILLISECONDS)
            } catch (e: Exception) {
                logger.error(
                    "Failed to publish Kafka event: {} (eventId={})",
                    event.eventType,
                    event.eventId,
                    e
                )
                throw e
            }
        }
    }

    override fun publishBatch(events: List<DomainEvent>) {
        val futures = events.map { publishAsync(it) }
        CompletableFuture.allOf(*futures.toTypedArray()).join()
    }

    /**
     * Build Kafka topic name from event.
     *
     * Strategies:
     * 1. Single topic per event type: {prefix}.{aggregateType}.{eventType}
     * 2. Topic per tenant: {prefix}.{tenantId}.{aggregateType}.{eventType}
     * 3. Single topic for all events: {prefix}.domain-events
     *
     * Default: Strategy 1 (single topic per event type)
     */
    private fun buildTopicName(event: DomainEvent): String {
        return "${config.kafkaTopicPrefix}.${event.aggregateType}.${event.eventType}"
            .lowercase()
            .replace(" ", "-")
    }
}

/**
 * Example Kafka consumer for domain events.
 *
 * Usage:
 * ```kotlin
 * @Component
 * class UserEventConsumer(
 *     private val eventSerializer: EventSerializer,
 *     private val eventTypeRegistry: EventTypeRegistry
 * ) {
 *
 *     @KafkaListener(
 *         topics = ["events.user.usercreated"],
 *         groupId = "user-service"
 *     )
 *     fun consumeUserCreated(
 *         @Payload message: String,
 *         @Header("eventType") eventType: String,
 *         @Header("tenantId") tenantId: String
 *     ) {
 *         val envelope = eventSerializer.deserializeFromString(message, EventEnvelope::class.java)
 *         val eventClass = eventTypeRegistry.getEventClass(envelope.eventType)
 *         val event = eventSerializer.deserializeFromString(envelope.payload, eventClass)
 *
 *         when (event) {
 *             is UserCreatedEvent -> handleUserCreated(event)
 *             else -> logger.warn("Unknown event type: ${event.eventType}")
 *         }
 *     }
 *
 *     private fun handleUserCreated(event: UserCreatedEvent) {
 *         logger.info("Consumed UserCreated event: ${event.email}")
 *         // Handle event
 *     }
 * }
 * ```
 */
