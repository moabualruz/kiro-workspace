package com.example.demo.application.usecase;

import java.util.UUID;

/**
 * Exception thrown when a task is not found.
 */
public class TaskNotFoundException extends RuntimeException {
    
    private final UUID taskId;

    public TaskNotFoundException(UUID taskId) {
        super("Task not found with ID: " + taskId);
        this.taskId = taskId;
    }

    public UUID getTaskId() {
        return taskId;
    }
}
