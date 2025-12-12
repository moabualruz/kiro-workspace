package com.example.demo.infrastructure.persistence.mapper;

import com.example.demo.domain.model.entity.Task;
import com.example.demo.domain.model.valueobject.TaskDescription;
import com.example.demo.domain.model.valueobject.TaskId;
import com.example.demo.domain.model.valueobject.TaskTitle;
import com.example.demo.infrastructure.persistence.entity.TaskJpaEntity;
import org.springframework.stereotype.Component;

/**
 * Mapper between domain Task and JPA TaskJpaEntity.
 * Keeps domain and persistence models separate.
 */
@Component
public class TaskMapper {
    
    /**
     * Convert domain entity to JPA entity.
     */
    public TaskJpaEntity toJpaEntity(Task task) {
        return new TaskJpaEntity(
            task.getId().getValue(),
            task.getTitle().getValue(),
            task.getDescription().getValue(),
            task.isCompleted(),
            task.getCreatedAt(),
            task.getUpdatedAt()
        );
    }
    
    /**
     * Convert JPA entity to domain entity.
     */
    public Task toDomain(TaskJpaEntity entity) {
        return new Task.Builder()
            .id(TaskId.of(entity.getId()))
            .title(TaskTitle.of(entity.getTitle()))
            .description(TaskDescription.of(entity.getDescription()))
            .completed(entity.isCompleted())
            .createdAt(entity.getCreatedAt())
            .updatedAt(entity.getUpdatedAt())
            .build();
    }
}
