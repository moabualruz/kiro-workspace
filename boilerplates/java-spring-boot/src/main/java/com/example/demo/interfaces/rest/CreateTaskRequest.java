package com.example.demo.interfaces.rest;

/**
 * Request object for creating a task.
 * Separate from command to keep REST layer independent.
 */
public record CreateTaskRequest(
    String title,
    String description
) {
}
