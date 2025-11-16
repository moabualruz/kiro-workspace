package {{package}}.domain.events.handlers

import {{package}}.domain.events.DomainEvent
import org.slf4j.LoggerFactory
import org.springframework.context.event.EventListener
import org.springframework.scheduling.annotation.Async
import org.springframework.stereotype.Component
import org.springframework.transaction.event.TransactionPhase
import org.springframework.transaction.event.TransactionalEventListener

/**
 * Base interface for event handlers.
 *
 * Event handlers are responsible for:
 * - Reacting to domain events
 * - Executing side effects (sending emails, updating read models, etc.)
 * - Maintaining eventual consistency
 * - Triggering workflows
 *
 * Handler Types:
 * - Synchronous: Blocks event publisher until handler completes
 * - Asynchronous: Returns immediately, handler runs in background
 * - Transactional: Runs only after transaction commits
 *
 * Best Practices:
 * - Keep handlers idempotent (safe to execute multiple times)
 * - Keep handlers fast (offload heavy work to async handlers)
 * - Keep handlers focused (single responsibility)
 * - Handle errors gracefully (don't crash the application)
 */
interface EventHandler<T : DomainEvent> {
    /**
     * Handle the domain event.
     *
     * @param event The domain event to handle
     */
    fun handle(event: T)
}

/**
 * Example synchronous event handler.
 *
 * Characteristics:
 * - Blocks event publisher until handler completes
 * - Runs in same transaction as event publisher
 * - Suitable for critical operations that must complete immediately
 * - Use sparingly to avoid slowing down event publishing
 *
 * Usage:
 * ```kotlin
 * @Component
 * class UserCreatedHandler : EventHandler<UserCreatedEvent> {
 *
 *     @EventListener
 *     override fun handle(event: UserCreatedEvent) {
 *         // Handle event synchronously
 *         logger.info("User created: ${event.email}")
 *     }
 * }
 * ```
 */
@Component
class SynchronousEventHandlerExample : EventHandler<DomainEvent> {

    private val logger = LoggerFactory.getLogger(SynchronousEventHandlerExample::class.java)

    @EventListener
    override fun handle(event: DomainEvent) {
        logger.info(
            "Handling event synchronously: {} (eventId={}, tenantId={})",
            event.eventType,
            event.eventId,
            event.tenantId
        )

        // Handle event
        // This blocks the event publisher until complete
    }
}

/**
 * Example asynchronous event handler.
 *
 * Characteristics:
 * - Returns immediately, handler runs in background thread
 * - Does not block event publisher
 * - Suitable for non-critical operations (sending emails, updating analytics)
 * - Requires @EnableAsync on configuration class
 *
 * Configuration:
 * ```kotlin
 * @Configuration
 * @EnableAsync
 * class AsyncConfig {
 *     @Bean
 *     fun taskExecutor(): Executor {
 *         return ThreadPoolTaskExecutor().apply {
 *             corePoolSize = 5
 *             maxPoolSize = 10
 *             queueCapacity = 100
 *             setThreadNamePrefix("event-handler-")
 *             initialize()
 *         }
 *     }
 * }
 * ```
 *
 * Usage:
 * ```kotlin
 * @Component
 * class UserCreatedEmailHandler : EventHandler<UserCreatedEvent> {
 *
 *     @Async
 *     @EventListener
 *     override fun handle(event: UserCreatedEvent) {
 *         // Handle event asynchronously
 *         sendWelcomeEmail(event.email)
 *     }
 * }
 * ```
 */
@Component
class AsynchronousEventHandlerExample : EventHandler<DomainEvent> {

    private val logger = LoggerFactory.getLogger(AsynchronousEventHandlerExample::class.java)

    @Async
    @EventListener
    override fun handle(event: DomainEvent) {
        logger.info(
            "Handling event asynchronously: {} (eventId={}, tenantId={})",
            event.eventType,
            event.eventId,
            event.tenantId
        )

        // Handle event in background thread
        // Does not block event publisher
    }
}

/**
 * Example transactional event handler.
 *
 * Characteristics:
 * - Runs only after transaction commits successfully
 * - Does not run if transaction rolls back
 * - Suitable for operations that should only happen after data is persisted
 * - Prevents inconsistent state if transaction fails
 *
 * Transaction Phases:
 * - BEFORE_COMMIT: Before transaction commits (default for @TransactionalEventListener)
 * - AFTER_COMMIT: After transaction commits successfully (most common)
 * - AFTER_ROLLBACK: After transaction rolls back
 * - AFTER_COMPLETION: After transaction completes (commit or rollback)
 *
 * Usage:
 * ```kotlin
 * @Component
 * class UserCreatedNotificationHandler : EventHandler<UserCreatedEvent> {
 *
 *     @TransactionalEventListener(phase = TransactionPhase.AFTER_COMMIT)
 *     override fun handle(event: UserCreatedEvent) {
 *         // Handle event only after transaction commits
 *         sendNotification(event.email)
 *     }
 * }
 * ```
 */
@Component
class TransactionalEventHandlerExample : EventHandler<DomainEvent> {

    private val logger = LoggerFactory.getLogger(TransactionalEventHandlerExample::class.java)

    @TransactionalEventListener(phase = TransactionPhase.AFTER_COMMIT)
    override fun handle(event: DomainEvent) {
        logger.info(
            "Handling event after transaction commit: {} (eventId={}, tenantId={})",
            event.eventType,
            event.eventId,
            event.tenantId
        )

        // Handle event only after transaction commits
        // Safe to trigger external side effects here
    }
}

/**
 * Example event handler with error handling.
 *
 * Best Practices:
 * - Catch and log exceptions (don't crash the application)
 * - Implement retry logic for transient failures
 * - Use dead letter queue for permanent failures
 * - Monitor handler failures with metrics
 *
 * Usage:
 * ```kotlin
 * @Component
 * class ResilientEventHandler : EventHandler<UserCreatedEvent> {
 *
 *     @Async
 *     @EventListener
 *     override fun handle(event: UserCreatedEvent) {
 *         try {
 *             // Handle event
 *             processEvent(event)
 *         } catch (e: Exception) {
 *             logger.error("Failed to handle event: ${event.eventId}", e)
 *             // Optionally: send to dead letter queue
 *             // Optionally: trigger retry
 *         }
 *     }
 * }
 * ```
 */
@Component
class ResilientEventHandlerExample : EventHandler<DomainEvent> {

    private val logger = LoggerFactory.getLogger(ResilientEventHandlerExample::class.java)

    @Async
    @EventListener
    override fun handle(event: DomainEvent) {
        try {
            logger.info(
                "Handling event with error handling: {} (eventId={}, tenantId={})",
                event.eventType,
                event.eventId,
                event.tenantId
            )

            // Handle event
            // This might throw an exception

        } catch (e: Exception) {
            logger.error(
                "Failed to handle event: {} (eventId={}, tenantId={})",
                event.eventType,
                event.eventId,
                event.tenantId,
                e
            )

            // Optionally: send to dead letter queue
            // Optionally: trigger retry with exponential backoff
            // Optionally: send alert/notification
        }
    }
}
