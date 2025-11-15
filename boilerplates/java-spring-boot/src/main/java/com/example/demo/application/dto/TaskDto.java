package com.example.demo.application.dto;

import com.example.demo.domain.model.entity.Task;

import java.time.Instant;
import java.util.UUID;

/**
 * Data Transfer Object for Task.
 * Used to transfer data between layers without exposing domain entities.
 */
public record TaskDto(
    UUID id,
    String title,
    String description,
    boolean completed,
    Instant createdAt,
    Instant updatedAt
) {
    /**
     * Create DTO from domain entity.
     */
    public static TaskDto fromDomain(Task task) {
        return new TaskDto(
            task.getId().getValue(),
            task.getTitle().getValue(),
            task.getDescription().getValue(),
            task.isCompleted(),
            task.getCreatedAt(),
            task.getUpdatedAt()
        );
    }
}
