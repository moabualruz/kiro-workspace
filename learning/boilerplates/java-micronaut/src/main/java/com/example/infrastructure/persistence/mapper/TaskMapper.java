package com.example.infrastructure.persistence.mapper;

import com.example.domain.model.entity.Task;
import com.example.domain.model.valueobject.TaskDescription;
import com.example.domain.model.valueobject.TaskId;
import com.example.domain.model.valueobject.TaskTitle;
import com.example.infrastructure.persistence.entity.TaskEntity;
import jakarta.inject.Singleton;

/**
 * Mapper between domain Task and Micronaut Data entity.
 * Handles translation between domain and persistence models.
 */
@Singleton
public class TaskMapper {
    
    /**
     * Convert domain Task to Micronaut Data entity.
     */
    public TaskEntity toEntity(Task task) {
        return new TaskEntity(
            task.getId().getValue(),
            task.getTitle().getValue(),
            task.getDescription().getValue(),
            task.isCompleted(),
            task.getCreatedAt(),
            task.getUpdatedAt()
        );
    }
    
    /**
     * Convert Micronaut Data entity to domain Task.
     */
    public Task toDomain(TaskEntity entity) {
        return Task.reconstitute(
            TaskId.of(entity.getId()),
            TaskTitle.of(entity.getTitle()),
            TaskDescription.of(entity.getDescription()),
            entity.isCompleted(),
            entity.getCreatedAt(),
            entity.getUpdatedAt()
        );
    }
}
