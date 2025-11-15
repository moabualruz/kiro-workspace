package com.example.domain.entity;

import com.example.domain.valueobject.{{IdType}};
import com.example.domain.event.DomainEvent;

import java.time.Instant;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Objects;

/**
 * {{EntityName}} entity
 * 
 * Represents a {{EntityName}} in the domain with unique identity and business logic.
 */
public class {{EntityName}} {
    private final {{IdType}} id;
    private {{property1Type}} {{property1}};
    private {{property2Type}} {{property2}};
    private final Instant createdAt;
    private Instant updatedAt;
    private final List<DomainEvent> domainEvents;

    /**
     * Creates a new {{EntityName}} entity
     */
    public {{EntityName}}(
            {{IdType}} id,
            {{property1Type}} {{property1}},
            {{property2Type}} {{property2}}
    ) {
        this.id = Objects.requireNonNull(id, "ID cannot be null");
        this.{{property1}} = {{property1}};
        this.{{property2}} = {{property2}};
        this.createdAt = Instant.now();
        this.updatedAt = Instant.now();
        this.domainEvents = new ArrayList<>();
        
        validate();
    }

    /**
     * Creates a {{EntityName}} with specific timestamps (for reconstruction from persistence)
     */
    public {{EntityName}}(
            {{IdType}} id,
            {{property1Type}} {{property1}},
            {{property2Type}} {{property2}},
            Instant createdAt,
            Instant updatedAt
    ) {
        this.id = Objects.requireNonNull(id, "ID cannot be null");
        this.{{property1}} = {{property1}};
        this.{{property2}} = {{property2}};
        this.createdAt = createdAt;
        this.updatedAt = updatedAt;
        this.domainEvents = new ArrayList<>();
        
        validate();
    }

    /**
     * Validates the entity's invariants
     */
    private void validate() {
        if ({{property1}} == null || {{property1}}.trim().isEmpty()) {
            throw new IllegalArgumentException("{{Property1}} cannot be empty");
        }
        // Add more validation rules here
    }

    /**
     * Gets the entity ID
     */
    public {{IdType}} getId() {
        return id;
    }

    /**
     * Gets {{property1}}
     */
    public {{property1Type}} get{{Property1}}() {
        return {{property1}};
    }

    /**
     * Gets {{property2}}
     */
    public {{property2Type}} get{{Property2}}() {
        return {{property2}};
    }

    /**
     * Gets created at timestamp
     */
    public Instant getCreatedAt() {
        return createdAt;
    }

    /**
     * Gets updated at timestamp
     */
    public Instant getUpdatedAt() {
        return updatedAt;
    }

    /**
     * Example business logic method
     * Updates {{property1}} and emits a domain event
     */
    public void update{{Property1}}({{property1Type}} new{{Property1}}) {
        if (new{{Property1}} == null || new{{Property1}}.trim().isEmpty()) {
            throw new IllegalArgumentException("{{Property1}} cannot be empty");
        }

        this.{{property1}} = new{{Property1}};
        this.updatedAt = Instant.now();

        // Emit domain event
        addDomainEvent(new {{EntityName}}{{Property1}}Updated(
                this.id,
                new{{Property1}},
                this.updatedAt
        ));
    }

    /**
     * Example business logic method
     * Updates {{property2}} and emits a domain event
     */
    public void update{{Property2}}({{property2Type}} new{{Property2}}) {
        this.{{property2}} = new{{Property2}};
        this.updatedAt = Instant.now();

        // Emit domain event
        addDomainEvent(new {{EntityName}}{{Property2}}Updated(
                this.id,
                new{{Property2}},
                this.updatedAt
        ));
    }

    /**
     * Adds a domain event to the entity
     */
    private void addDomainEvent(DomainEvent event) {
        this.domainEvents.add(event);
    }

    /**
     * Gets all domain events
     */
    public List<DomainEvent> getDomainEvents() {
        return Collections.unmodifiableList(domainEvents);
    }

    /**
     * Clears all domain events
     */
    public void clearDomainEvents() {
        this.domainEvents.clear();
    }

    /**
     * Equality is based on identity (ID), not attributes
     */
    @Override
    public boolean equals(Object o) {
        if (this == o) return true;
        if (o == null || getClass() != o.getClass()) return false;
        {{EntityName}} that = ({{EntityName}}) o;
        return Objects.equals(id, that.id);
    }

    @Override
    public int hashCode() {
        return Objects.hash(id);
    }

    @Override
    public String toString() {
        return "{{EntityName}}{" +
                "id=" + id +
                ", {{property1}}='" + {{property1}} + '\'' +
                ", {{property2}}=" + {{property2}} +
                ", createdAt=" + createdAt +
                ", updatedAt=" + updatedAt +
                '}';
    }
}

// Domain Events

/**
 * Event emitted when {{property1}} is updated
 */
class {{EntityName}}{{Property1}}Updated implements DomainEvent {
    private final {{IdType}} {{entityName}}Id;
    private final {{property1Type}} new{{Property1}};
    private final Instant occurredAt;

    public {{EntityName}}{{Property1}}Updated(
            {{IdType}} {{entityName}}Id,
            {{property1Type}} new{{Property1}},
            Instant occurredAt
    ) {
        this.{{entityName}}Id = {{entityName}}Id;
        this.new{{Property1}} = new{{Property1}};
        this.occurredAt = occurredAt;
    }

    @Override
    public String getEventType() {
        return "{{EntityName}}{{Property1}}Updated";
    }

    @Override
    public Instant getOccurredAt() {
        return occurredAt;
    }

    public {{IdType}} get{{EntityName}}Id() {
        return {{entityName}}Id;
    }

    public {{property1Type}} getNew{{Property1}}() {
        return new{{Property1}};
    }
}

/**
 * Event emitted when {{property2}} is updated
 */
class {{EntityName}}{{Property2}}Updated implements DomainEvent {
    private final {{IdType}} {{entityName}}Id;
    private final {{property2Type}} new{{Property2}};
    private final Instant occurredAt;

    public {{EntityName}}{{Property2}}Updated(
            {{IdType}} {{entityName}}Id,
            {{property2Type}} new{{Property2}},
            Instant occurredAt
    ) {
        this.{{entityName}}Id = {{entityName}}Id;
        this.new{{Property2}} = new{{Property2}};
        this.occurredAt = occurredAt;
    }

    @Override
    public String getEventType() {
        return "{{EntityName}}{{Property2}}Updated";
    }

    @Override
    public Instant getOccurredAt() {
        return occurredAt;
    }

    public {{IdType}} get{{EntityName}}Id() {
        return {{entityName}}Id;
    }

    public {{property2Type}} getNew{{Property2}}() {
        return new{{Property2}};
    }
}
