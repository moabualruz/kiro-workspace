package {{package}}.domain.events.publishers

import {{package}}.domain.events.DomainEvent
import org.slf4j.LoggerFactory
import org.springframework.context.ApplicationEventPublisher
import org.springframework.stereotype.Component
import java.util.concurrent.CompletableFuture

/**
 * Event publisher using Spring's ApplicationEventPublisher.
 *
 * Characteristics:
 * - In-process event publishing (same JVM)
 * - Synchronous by default (can be made async with @Async on listeners)
 * - No persistence (events lost if application crashes)
 * - Fast and simple for monolith mode
 * - Suitable for intra-bounded-context communication
 *
 * Use Cases:
 * - Local development
 * - Monolith mode
 * - Events that don't need to cross service boundaries
 * - Events that don't require guaranteed delivery
 *
 * Spring Modulith Integration:
 * - Events are automatically persisted by Spring Modulith if configured
 * - Supports transactional event publishing
 * - Enables event replay and debugging
 *
 * @see <a href="https://docs.spring.io/spring-framework/docs/current/javadoc-api/org/springframework/context/ApplicationEventPublisher.html">ApplicationEventPublisher</a>
 */
@Component
class SpringEventPublisher(
    private val applicationEventPublisher: ApplicationEventPublisher
) : EventPublisher {

    private val logger = LoggerFactory.getLogger(SpringEventPublisher::class.java)

    override fun publish(event: DomainEvent) {
        try {
            logger.debug(
                "Publishing Spring event: {} (eventId={}, tenantId={}, aggregateId={})",
                event.eventType,
                event.eventId,
                event.tenantId,
                event.aggregateId
            )

            applicationEventPublisher.publishEvent(event)

            logger.info(
                "Published Spring event: {} (eventId={})",
                event.eventType,
                event.eventId
            )
        } catch (e: Exception) {
            logger.error(
                "Failed to publish Spring event: {} (eventId={})",
                event.eventType,
                event.eventId,
                e
            )
            throw EventPublishingException.UnknownError(
                "Failed to publish Spring event: ${event.eventType}",
                e
            )
        }
    }

    override fun publishAsync(event: DomainEvent): CompletableFuture<Void> {
        return CompletableFuture.runAsync {
            publish(event)
        }
    }

    override fun publishBatch(events: List<DomainEvent>) {
        events.forEach { publish(it) }
    }
}

/**
 * Example event listener using Spring's @EventListener.
 *
 * Usage:
 * ```kotlin
 * @Component
 * class UserEventListener {
 *
 *     @EventListener
 *     fun handleUserCreated(event: UserCreatedEvent) {
 *         // Handle event
 *         logger.info("User created: ${event.email}")
 *     }
 *
 *     @EventListener
 *     @Async // Make listener asynchronous
 *     fun handleUserCreatedAsync(event: UserCreatedEvent) {
 *         // Handle event asynchronously
 *     }
 *
 *     @TransactionalEventListener(phase = TransactionPhase.AFTER_COMMIT)
 *     fun handleUserCreatedAfterCommit(event: UserCreatedEvent) {
 *         // Handle event only after transaction commits
 *     }
 * }
 * ```
 */
