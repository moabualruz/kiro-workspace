package com.example.demo.infrastructure.persistence.mapper;

import com.example.demo.domain.model.entity.Task;
import com.example.demo.domain.model.valueobject.TaskDescription;
import com.example.demo.domain.model.valueobject.TaskId;
import com.example.demo.domain.model.valueobject.TaskTitle;
import com.example.demo.infrastructure.persistence.entity.TaskPanacheEntity;
import jakarta.enterprise.context.ApplicationScoped;

/**
 * Mapper between domain Task and Panache entity.
 * Handles translation between domain and persistence models.
 */
@ApplicationScoped
public class TaskMapper {
    
    /**
     * Convert domain Task to Panache entity.
     */
    public TaskPanacheEntity toPanacheEntity(Task task) {
        TaskPanacheEntity entity = new TaskPanacheEntity();
        entity.id = task.getId().getValue();
        entity.title = task.getTitle().getValue();
        entity.description = task.getDescription().getValue();
        entity.completed = task.isCompleted();
        entity.createdAt = task.getCreatedAt();
        entity.updatedAt = task.getUpdatedAt();
        return entity;
    }
    
    /**
     * Convert Panache entity to domain Task.
     */
    public Task toDomain(TaskPanacheEntity entity) {
        return Task.reconstitute(
            TaskId.of(entity.id),
            TaskTitle.of(entity.title),
            TaskDescription.of(entity.description),
            entity.completed,
            entity.createdAt,
            entity.updatedAt
        );
    }
}
