package com.example.demo.application.usecase;

import com.example.demo.application.dto.TaskDto;
import com.example.demo.domain.model.entity.Task;
import com.example.demo.domain.model.valueobject.TaskId;
import com.example.demo.domain.port.TaskRepository;
import jakarta.enterprise.context.ApplicationScoped;

import java.util.Objects;
import java.util.UUID;

/**
 * Use case for retrieving a task by ID.
 */
@ApplicationScoped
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
