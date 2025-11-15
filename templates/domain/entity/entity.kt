package com.example.domain.entities

import com.example.domain.valueobjects.{{IdType}}
import com.example.domain.events.DomainEvent
import java.time.Instant

/**
 * {{EntityName}} entity
 * 
 * Represents a {{EntityName}} in the domain with unique identity and business logic.
 */
data class {{EntityName}}(
    val id: {{IdType}},
    var {{property1}}: {{property1Type}},
    var {{property2}}: {{property2Type}},
    val createdAt: Instant = Instant.now(),
    var updatedAt: Instant = Instant.now()
) {
    private val domainEvents: MutableList<DomainEvent> = mutableListOf()

    init {
        validate()
    }

    /**
     * Validates the entity's invariants
     */
    private fun validate() {
        require({{property1}}.isNotBlank()) { "{{Property1}} cannot be empty" }
        // Add more validation rules here
    }

    /**
     * Example business logic method
     * Updates {{property1}} and emits a domain event
     */
    fun update{{Property1}}(new{{Property1}}: {{property1Type}}) {
        require(new{{Property1}}.isNotBlank()) { "{{Property1}} cannot be empty" }
        
        {{property1}} = new{{Property1}}
        updatedAt = Instant.now()
        
        // Emit domain event
        addDomainEvent({{EntityName}}{{Property1}}Updated(id, new{{Property1}}, updatedAt))
    }

    /**
     * Example business logic method
     * Updates {{property2}} and emits a domain event
     */
    fun update{{Property2}}(new{{Property2}}: {{property2Type}}) {
        {{property2}} = new{{Property2}}
        updatedAt = Instant.now()
        
        // Emit domain event
        addDomainEvent({{EntityName}}{{Property2}}Updated(id, new{{Property2}}, updatedAt))
    }

    /**
     * Adds a domain event to the entity
     */
    private fun addDomainEvent(event: DomainEvent) {
        domainEvents.add(event)
    }

    /**
     * Gets all domain events
     */
    fun getDomainEvents(): List<DomainEvent> = domainEvents.toList()

    /**
     * Clears all domain events
     */
    fun clearDomainEvents() {
        domainEvents.clear()
    }

    /**
     * Equality is based on identity (ID), not attributes
     */
    override fun equals(other: Any?): Boolean {
        if (this === other) return true
        if (other !is {{EntityName}}) return false
        return id == other.id
    }

    override fun hashCode(): Int = id.hashCode()

    override fun toString(): String {
        return "{{EntityName}}(id=$id, {{property1}}=${{property1}}, {{property2}}=${{property2}})"
    }
}

// Domain Events
data class {{EntityName}}{{Property1}}Updated(
    val {{entityName}}Id: {{IdType}},
    val new{{Property1}}: {{property1Type}},
    val occurredAt: Instant
) : DomainEvent

data class {{EntityName}}{{Property2}}Updated(
    val {{entityName}}Id: {{IdType}},
    val new{{Property2}}: {{property2Type}},
    val occurredAt: Instant
) : DomainEvent
