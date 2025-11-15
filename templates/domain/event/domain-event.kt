package com.example.domain.events

import java.time.Instant

/**
 * Base interface for domain events
 */
interface DomainEvent {
    val occurredAt: Instant
}

/**
 * {{EventName}} domain event
 * 
 * Represents that {{eventName}} occurred in the domain.
 * This event is immutable and contains all relevant context.
 */
data class {{EventName}}(
    val {{property1}}: {{property1Type}},
    val {{property2}}: {{property2Type}},
    override val occurredAt: Instant = Instant.now()
) : DomainEvent {
    
    companion object {
        const val EVENT_TYPE = "{{EventName}}"
    }

    fun getEventType(): String = EVENT_TYPE
}
