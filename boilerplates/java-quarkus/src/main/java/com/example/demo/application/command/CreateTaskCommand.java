package com.example.demo.application.command;

/**
 * Command to create a new task.
 * Immutable command object following CQRS pattern.
 */
public record CreateTaskCommand(
    String title,
    String description
) {
}
