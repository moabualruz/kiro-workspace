package com.example.application.dto;

import com.example.domain.model.entity.Task;
import io.micronaut.serde.annotation.Serdeable;

import java.time.Instant;
import java.util.UUID;

/**
 * Data Transfer Object for Task.
 * Used to transfer task data across application boundaries.
 */
@Serdeable
public record TaskDto(
    UUID id,
    String title,
    String description,
    boolean completed,
    Instant createdAt,
    Instant updatedAt
) {
    
    /**
     * Create a DTO from a domain entity.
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
