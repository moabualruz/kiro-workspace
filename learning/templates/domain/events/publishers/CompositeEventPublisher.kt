package {{package}}.domain.events.publishers

import {{package}}.domain.events.DomainEvent
import {{package}}.domain.events.IntegrationEvent
import org.slf4j.LoggerFactory
import org.springframework.stereotype.Component
import java.util.concurrent.CompletableFuture

/**
 * Composite event publisher that publishes to both Spring Events and Kafka.
 *
 * Publishing Strategy:
 * - Domain events WITHOUT IntegrationEvent marker → Spring Events only (in-process)
 * - Domain events WITH IntegrationEvent marker → Both Spring Events AND Kafka
 *
 * This allows:
 * - Local listeners to react immediately via Spring Events
 * - External services to consume via Kafka
 * - Gradual migration from monolith to microservices
 *
 * Mode-Aware Publishing:
 * - Monolith mode: Only Spring Events (Kafka disabled)
 * - Microservices mode: Both Spring Events and Kafka
 * - Hybrid mode: Configurable per event type
 *
 * @see <a href="https://docs.spring.io/spring-modulith/reference/events.html">Spring Modulith Events</a>
 */
@Component
class CompositeEventPublisher(
    private val springEventPublisher: SpringEventPublisher,
    private val kafkaEventPublisher: KafkaEventPublisher,
    private val config: EventPublisherConfig = EventPublisherConfig()
) : EventPublisher {

    private val logger = LoggerFactory.getLogger(CompositeEventPublisher::class.java)

    override fun publish(event: DomainEvent) {
        // Always publish to Spring Events for local listeners
        if (config.enableSpringEvents) {
            springEventPublisher.publish(event)
        }

        // Publish to Kafka only for integration events
        if (config.enableKafka && event is IntegrationEvent) {
            kafkaEventPublisher.publish(event)
        }
    }

    override fun publishAsync(event: DomainEvent): CompletableFuture<Void> {
        val futures = mutableListOf<CompletableFuture<Void>>()

        // Always publish to Spring Events for local listeners
        if (config.enableSpringEvents) {
            futures.add(springEventPublisher.publishAsync(event))
        }

        // Publish to Kafka only for integration events
        if (config.enableKafka && event is IntegrationEvent) {
            futures.add(kafkaEventPublisher.publishAsync(event))
        }

        return CompletableFuture.allOf(*futures.toTypedArray())
    }

    override fun publishBatch(events: List<DomainEvent>) {
        // Separate events into Spring-only and integration events
        val springEvents = events.filter { config.enableSpringEvents }
        val integrationEvents = events.filterIsInstance<IntegrationEvent>()
            .filter { config.enableKafka }

        // Publish Spring events
        if (springEvents.isNotEmpty()) {
            springEventPublisher.publishBatch(springEvents)
        }

        // Publish integration events to Kafka
        if (integrationEvents.isNotEmpty()) {
            kafkaEventPublisher.publishBatch(integrationEvents)
        }
    }
}

/**
 * Configuration for mode-aware event publishing.
 *
 * Usage in application.yml:
 * ```yaml
 * event-publisher:
 *   mode: monolith  # or microservices
 *   enable-kafka: false  # true for microservices mode
 *   enable-spring-events: true
 *   kafka-topic-prefix: events
 * ```
 */
