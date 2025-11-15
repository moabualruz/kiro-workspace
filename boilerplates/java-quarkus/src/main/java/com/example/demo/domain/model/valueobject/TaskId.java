package com.example.demo.domain.model.valueobject;

import java.util.Objects;
import java.util.UUID;

/**
 * Value object representing a Task ID.
 * Immutable and validated.
 */
public class TaskId {
    
    private final UUID value;

    private TaskId(UUID value) {
        this.value = Objects.requireNonNull(value, "Task ID value cannot be null");
    }

    /**
     * Generate a new unique Task ID.
     */
    public static TaskId generate() {
        return new TaskId(UUID.randomUUID());
    }

    /**
     * Create a Task ID from an existing UUID.
     */
    public static TaskId of(UUID value) {
        return new TaskId(value);
    }

    /**
     * Create a Task ID from a string representation.
     */
    public static TaskId of(String value) {
        try {
            return new TaskId(UUID.fromString(value));
        } catch (IllegalArgumentException e) {
            throw new IllegalArgumentException("Invalid Task ID format: " + value, e);
        }
    }

    public UUID getValue() {
        return value;
    }

    @Override
    public boolean equals(Object o) {
        if (this == o) return true;
        if (o == null || getClass() != o.getClass()) return false;
        TaskId taskId = (TaskId) o;
        return Objects.equals(value, taskId.value);
    }

    @Override
    public int hashCode() {
        return Objects.hash(value);
    }

    @Override
    public String toString() {
        return value.toString();
    }
}
