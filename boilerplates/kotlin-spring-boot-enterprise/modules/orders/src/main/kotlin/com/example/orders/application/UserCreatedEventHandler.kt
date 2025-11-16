package com.example.orders.application

import org.slf4j.LoggerFactory
import org.springframework.context.event.EventListener
import org.springframework.stereotype.Component

/**
 * Event handler that listens to UserCreatedEvent from identity module.
 * Demonstrates inter-module communication via domain events.
 * 
 * Note: This uses Spring Events in monolith mode.
 * In microservices mode, this would consume from Kafka.
 */
@Component
class UserCreatedEventHandler {
    private val logger = LoggerFactory.getLogger(javaClass)

    @EventListener
    fun handleUserCreated(event: Any) {
        // In a real implementation, we would:
        // 1. Check if this is a UserCreatedEvent
        // 2. Initialize order-related data for the new user
        // 3. Send welcome notifications, etc.
        
        logger.info("Orders module received user created event: $event")
    }
}
