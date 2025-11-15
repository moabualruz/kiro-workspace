package com.example.demo.application.usecase;

import com.example.demo.domain.model.valueobject.TaskId;

/**
 * Exception thrown when a task is not found.
 */
public class TaskNotFoundException extends RuntimeException {
    
    private final TaskId taskId;

    public TaskNotFoundException(TaskId taskId) {
        super("Task not found with ID: " + taskId);
        this.taskId = taskId;
    }

    public TaskId getTaskId() {
        return taskId;
    }
}
