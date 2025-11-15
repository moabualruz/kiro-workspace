package com.example.demo.application.command;

/**
 * Command for creating a new task.
 * Immutable record representing the input data.
 */
public record CreateTaskCommand(
    String title,
    String description
) {
    public CreateTaskCommand {
        // Compact constructor for validation
        if (title == null || title.trim().isEmpty()) {
            throw new IllegalArgumentException("Title cannot be empty");
        }
    }
}
