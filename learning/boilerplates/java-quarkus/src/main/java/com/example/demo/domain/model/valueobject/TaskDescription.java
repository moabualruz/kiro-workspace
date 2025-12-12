package com.example.demo.domain.model.valueobject;

import java.util.Objects;

/**
 * Value object representing a Task description.
 * Immutable and validated.
 */
public class TaskDescription {
    
    private static final int MAX_LENGTH = 2000;
    private final String value;

    private TaskDescription(String value) {
        this.value = validate(value);
    }

    /**
     * Create a Task description from a string.
     */
    public static TaskDescription of(String value) {
        return new TaskDescription(value);
    }

    /**
     * Create an empty Task description.
     */
    public static TaskDescription empty() {
        return new TaskDescription("");
    }

    private String validate(String value) {
        if (value == null) {
            return "";
        }
        
        String trimmed = value.trim();
        if (trimmed.length() > MAX_LENGTH) {
            throw new IllegalArgumentException(
                "Task description cannot exceed " + MAX_LENGTH + " characters"
            );
        }
        
        return trimmed;
    }

    public String getValue() {
        return value;
    }

    public boolean isEmpty() {
        return value.isEmpty();
    }

    @Override
    public boolean equals(Object o) {
        if (this == o) return true;
        if (o == null || getClass() != o.getClass()) return false;
        TaskDescription that = (TaskDescription) o;
        return Objects.equals(value, that.value);
    }

    @Override
    public int hashCode() {
        return Objects.hash(value);
    }

    @Override
    public String toString() {
        return value;
    }
}
