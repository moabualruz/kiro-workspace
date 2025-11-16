package {{package}}.domain.events.publishers

import {{package}}.domain.events.DomainEvent
import {{package}}.domain.events.IntegrationEvent
import java.util.concurrent.CompletableFuture

/**
 * Interface for publishing domain events.
 *
 * Implementations:
 * - SpringEventPublisher: In-process event publishing using Spring's ApplicationEventPublisher
 * - KafkaEventPublisher: External event publishing to Kafka topics
 * - CompositeEventPublisher: Publishes to both Spring Events and Kafka
 *
 * Usage Pattern:
 * - Domain events without IntegrationEvent marker → Spring Events only (in-process)
 * - Domain events with IntegrationEvent marker → Both Spring Events and Kafka
 *
 * @see <a href="https://docs.spring.io/spring-modulith/reference/events.html">Spring Modulith Events</a>
 */
interface EventPublisher {
    /**
     * Publish a domain event synchronously.
     * Blocks until the event is published.
     *
     * @param event The domain event to publish
     * @throws EventPublishingException if publishing fails
     */
    fun publish(event: DomainEvent)

    /**
     * Publish a domain event asynchronously.
     * Returns immediately with a CompletableFuture.
     *
     * @param event The domain event to publish
     * @return CompletableFuture that completes when the event is published
     */
    fun publishAsync(event: DomainEvent): CompletableFuture<Void>

    /**
     * Publish multiple domain events in a batch.
     * More efficient than publishing events one by one.
     *
     * @param events The domain events to publish
     * @throws EventPublishingException if publishing fails
     */
    fun publishBatch(events: List<DomainEvent>)
}

/**
 * Exception thrown when event publishing fails.
 */
sealed class EventPublishingException(
    message: String,
    cause: Throwable? = null
) : RuntimeException(message, cause) {

    class KafkaUnavailable(cause: Throwable) :
        EventPublishingException("Kafka is unavailable", cause)

    class SerializationFailed(eventType: String, cause: Throwable) :
        EventPublishingException("Failed to serialize event: $eventType", cause)

    class PublishTimeout(eventType: String) :
        EventPublishingException("Timeout publishing event: $eventType")

    class UnknownError(message: String, cause: Throwable) :
        EventPublishingException(message, cause)
}

/**
 * Configuration for event publishing.
 */
data class EventPublisherConfig(
    val enableKafka: Boolean = true,
    val enableSpringEvents: Boolean = true,
    val kafkaTopicPrefix: String = "events",
    val publishTimeout: Long = 5000, // milliseconds
    val retryAttempts: Int = 3,
    val retryBackoffMs: Long = 1000
)

/**
 * Metrics for event publishing.
 * Can be integrated with Micrometer for monitoring.
 */
interface EventPublisherMetrics {
    fun recordPublishSuccess(eventType: String, durationMs: Long)
    fun recordPublishFailure(eventType: String, error: String)
    fun recordPublishRetry(eventType: String, attempt: Int)
}
