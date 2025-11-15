package com.example.domain.event;

import java.time.Instant;
import java.util.Objects;

/**
 * Base interface for domain events
 */
public interface DomainEvent {
    String getEventType();
    Instant getOccurredAt();
}

/**
 * {{EventName}} domain event
 * 
 * Represents that {{eventName}} occurred in the domain.
 * This event is immutable and contains all relevant context.
 */
public final class {{EventName}} implements DomainEvent {
    private static final String EVENT_TYPE = "{{EventName}}";

    private final {{property1Type}} {{property1}};
    private final {{property2Type}} {{property2}};
    private final Instant occurredAt;

    /**
     * Creates a new {{EventName}} event
     */
    public {{EventName}}(
            {{property1Type}} {{property1}},
            {{property2Type}} {{property2}}
    ) {
        this({{property1}}, {{property2}}, Instant.now());
    }

    /**
     * Creates a new {{EventName}} event with specific timestamp
     */
    public {{EventName}}(
            {{property1Type}} {{property1}},
            {{property2Type}} {{property2}},
            Instant occurredAt
    ) {
        this.{{property1}} = Objects.requireNonNull({{property1}}, "{{property1}} cannot be null");
        this.{{property2}} = Objects.requireNonNull({{property2}}, "{{property2}} cannot be null");
        this.occurredAt = Objects.requireNonNull(occurredAt, "occurredAt cannot be null");
    }

    public {{property1Type}} get{{Property1}}() {
        return {{property1}};
    }

    public {{property2Type}} get{{Property2}}() {
        return {{property2}};
    }

    @Override
    public String getEventType() {
        return EVENT_TYPE;
    }

    @Override
    public Instant getOccurredAt() {
        return occurredAt;
    }

    @Override
    public boolean equals(Object o) {
        if (this == o) return true;
        if (o == null || getClass() != o.getClass()) return false;
        {{EventName}} that = ({{EventName}}) o;
        return Objects.equals({{property1}}, that.{{property1}}) &&
               Objects.equals({{property2}}, that.{{property2}}) &&
               Objects.equals(occurredAt, that.occurredAt);
    }

    @Override
    public int hashCode() {
        return Objects.hash({{property1}}, {{property2}}, occurredAt);
    }

    @Override
    public String toString() {
        return "{{EventName}}{" +
                "{{property1}}=" + {{property1}} +
                ", {{property2}}=" + {{property2}} +
                ", occurredAt=" + occurredAt +
                '}';
    }
}
