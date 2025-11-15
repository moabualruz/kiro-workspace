package com.example.application.usecase;

import com.example.application.dto.TaskDto;
import com.example.domain.model.entity.Task;
import com.example.domain.model.valueobject.TaskId;
import com.example.domain.port.TaskRepository;
import jakarta.inject.Singleton;

import java.util.Objects;
import java.util.UUID;

/**
 * Use case for retrieving a task by ID.
 */
@Singleton
public class GetTaskUseCase {
    
    private final TaskRepository taskRepository;

    public GetTaskUseCase(TaskRepository taskRepository) {
        this.taskRepository = Objects.requireNonNull(taskRepository);
    }

    public TaskDto execute(UUID id) {
        Objects.requireNonNull(id, "Task ID cannot be null");
        
        Task task = taskRepository.findById(TaskId.of(id))
            .orElseThrow(() -> new TaskNotFoundException(id));
        
        return TaskDto.fromDomain(task);
    }
}
