package com.example.demo.domain.model.entity;

import com.example.demo.domain.model.valueobject.TaskDescription;
import com.example.demo.domain.model.valueobject.TaskId;
import com.example.demo.domain.model.valueobject.TaskTitle;

import java.time.Instant;
import java.util.Objects;

/**
 * Task entity - represents a task in the domain.
 * Contains business logic and validation.
 * Immutable after creation (use builder pattern for modifications).
 */
public class Task {
    
    private final TaskId id;
    private final TaskTitle title;
    private final TaskDescription description;
    private final boolean completed;
    private final Instant createdAt;
    private final Instant updatedAt;

    private Task(Builder builder) {
        this.id = Objects.requireNonNull(builder.id, "Task ID cannot be null");
        this.title = Objects.requireNonNull(builder.title, "Task title cannot be null");
        this.description = builder.description;
        this.completed = builder.completed;
        this.createdAt = Objects.requireNonNull(builder.createdAt, "Created at cannot be null");
        this.updatedAt = Objects.requireNonNull(builder.updatedAt, "Updated at cannot be null");
    }

    /**
     * Factory method to create a new task.
     */
    public static Task create(TaskTitle title, TaskDescription description) {
        Instant now = Instant.now();
        return new Builder()
                .id(TaskId.generate())
                .title(title)
                .description(description)
                .completed(false)
                .createdAt(now)
                .updatedAt(now)
                .build();
    }

    /**
     * Business logic: Mark task as completed.
     */
    public Task complete() {
        if (this.completed) {
            throw new IllegalStateException("Task is already completed");
        }
        return new Builder()
                .id(this.id)
                .title(this.title)
                .description(this.description)
                .completed(true)
                .createdAt(this.createdAt)
                .updatedAt(Instant.now())
                .build();
    }

    /**
     * Business logic: Update task details.
     */
    public Task update(TaskTitle newTitle, TaskDescription newDescription) {
        return new Builder()
                .id(this.id)
                .title(newTitle)
                .description(newDescription)
                .completed(this.completed)
                .createdAt(this.createdAt)
                .updatedAt(Instant.now())
                .build();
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

    /**
     * Builder for creating Task instances.
     */
    public static class Builder {
        private TaskId id;
        private TaskTitle title;
        private TaskDescription description;
        private boolean completed;
        private Instant createdAt;
        private Instant updatedAt;

        public Builder id(TaskId id) {
            this.id = id;
            return this;
        }

        public Builder title(TaskTitle title) {
            this.title = title;
            return this;
        }

        public Builder description(TaskDescription description) {
            this.description = description;
            return this;
        }

        public Builder completed(boolean completed) {
            this.completed = completed;
            return this;
        }

        public Builder createdAt(Instant createdAt) {
            this.createdAt = createdAt;
            return this;
        }

        public Builder updatedAt(Instant updatedAt) {
            this.updatedAt = updatedAt;
            return this;
        }

        public Task build() {
            return new Task(this);
        }
    }
}
