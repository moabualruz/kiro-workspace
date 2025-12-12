package com.example.demo.domain.model.valueobject;

import java.util.Objects;

/**
 * Value object representing a Task title.
 * Immutable and validated.
 */
public class TaskTitle {
    
    private static final int MAX_LENGTH = 200;
    private final String value;

    private TaskTitle(String value) {
        this.value = validate(value);
    }

    public static TaskTitle of(String value) {
        return new TaskTitle(value);
    }

    private String validate(String value) {
        if (value == null || value.trim().isEmpty()) {
            throw new IllegalArgumentException("Task title cannot be empty");
        }
        if (value.length() > MAX_LENGTH) {
            throw new IllegalArgumentException(
                "Task title cannot exceed " + MAX_LENGTH + " characters"
            );
        }
        return value.trim();
    }

    public String getValue() {
        return value;
    }

    @Override
    public boolean equals(Object o) {
        if (this == o) return true;
        if (o == null || getClass() != o.getClass()) return false;
        TaskTitle taskTitle = (TaskTitle) o;
        return Objects.equals(value, taskTitle.value);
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
