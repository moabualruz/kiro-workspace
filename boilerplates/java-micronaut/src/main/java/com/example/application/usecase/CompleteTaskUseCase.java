package com.example.application.usecase;

import com.example.application.dto.TaskDto;
import com.example.domain.model.entity.Task;
import com.example.domain.model.valueobject.TaskId;
import com.example.domain.port.TaskRepository;
import jakarta.inject.Singleton;
import jakarta.transaction.Transactional;

import java.util.Objects;
import java.util.UUID;

/**
 * Use case for marking a task as completed.
 */
@Singleton
public class CompleteTaskUseCase {
    
    private final TaskRepository taskRepository;

    public CompleteTaskUseCase(TaskRepository taskRepository) {
        this.taskRepository = Objects.requireNonNull(taskRepository);
    }

    @Transactional
    public TaskDto execute(UUID id) {
        Objects.requireNonNull(id, "Task ID cannot be null");
        
        Task task = taskRepository.findById(TaskId.of(id))
            .orElseThrow(() -> new TaskNotFoundException(id));
        
        task.complete();
        Task updatedTask = taskRepository.save(task);
        
        return TaskDto.fromDomain(updatedTask);
    }
}
