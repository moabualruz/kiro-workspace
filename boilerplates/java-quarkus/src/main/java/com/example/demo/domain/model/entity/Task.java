package com.example.demo.domain.model.entity;

import com.example.demo.domain.model.valueobject.TaskDescription;
import com.example.demo.domain.model.valueobject.TaskId;
import com.example.demo.domain.model.valueobject.TaskTitle;

import java.time.Instant;
import java.util.Objects;

/**
 * Task domain entity.
 * Contains business logic and invariants.
 */
public class Task {
    
    private final TaskId id;
    private TaskTitle title;
    private TaskDescription description;
    private boolean completed;
    private final Instant createdAt;
    private Instant updatedAt;

    private Task(TaskId id, TaskTitle title, TaskDescription description, 
                 boolean completed, Instant createdAt, Instant updatedAt) {
        this.id = Objects.requireNonNull(id, "Task ID cannot be null");
        this.title = Objects.requireNonNull(title, "Task title cannot be null");
        this.description = Objects.requireNonNull(description, "Task description cannot be null");
        this.completed = completed;
        this.createdAt = Objects.requireNonNull(createdAt, "Created at cannot be null");
        this.updatedAt = Objects.requireNonNull(updatedAt, "Updated at cannot be null");
    }

    /**
     * Factory method to create a new task.
     */
    public static Task create(TaskTitle title, TaskDescription description) {
        Instant now = Instant.now();
        return new Task(
            TaskId.generate(),
            title,
            description,
            false,
            now,
            now
        );
    }

    /**
     * Factory method to reconstitute a task from persistence.
     */
    public static Task reconstitute(TaskId id, TaskTitle title, TaskDescription description,
                                    boolean completed, Instant createdAt, Instant updatedAt) {
        return new Task(id, title, description, completed, createdAt, updatedAt);
    }

    /**
     * Mark the task as completed.
     */
    public void complete() {
        if (this.completed) {
            throw new IllegalStateException("Task is already completed");
        }
        this.completed = true;
        this.updatedAt = Instant.now();
    }

    /**
     * Update task details.
     */
    public void update(TaskTitle title, TaskDescription description) {
        this.title = Objects.requireNonNull(title, "Task title cannot be null");
        this.description = Objects.requireNonNull(description, "Task description cannot be null");
        this.updatedAt = Instant.now();
    }

    // Getters
    public TaskId getId() {
        return id;
    }

    public TaskTitle getTitle() {
        return title;
    }

    public TaskDescription getDescription() {
        return description;
    }

    public boolean isCompleted() {
        return completed;
    }

    public Instant getCreatedAt() {
        return createdAt;
    }

    public Instant getUpdatedAt() {
        return updatedAt;
    }

    @Override
    public boolean equals(Object o) {
        if (this == o) return true;
        if (o == null || getClass() != o.getClass()) return false;
        Task task = (Task) o;
        return Objects.equals(id, task.id);
    }

    @Override
    public int hashCode() {
        return Objects.hash(id);
    }

    @Override
    public String toString() {
        return "Task{" +
                "id=" + id +
                ", title=" + title +
                ", completed=" + completed +
                '}';
    }
}
