package com.example.application.usecase;

import com.example.domain.model.valueobject.TaskId;
import com.example.domain.port.TaskRepository;
import jakarta.inject.Singleton;
import jakarta.transaction.Transactional;

import java.util.Objects;
import java.util.UUID;

/**
 * Use case for deleting a task.
 */
@Singleton
public class DeleteTaskUseCase {
    
    private final TaskRepository taskRepository;

    public DeleteTaskUseCase(TaskRepository taskRepository) {
        this.taskRepository = Objects.requireNonNull(taskRepository);
    }

    @Transactional
    public void execute(UUID id) {
        Objects.requireNonNull(id, "Task ID cannot be null");
        
        TaskId taskId = TaskId.of(id);
        if (!taskRepository.existsById(taskId)) {
            throw new TaskNotFoundException(id);
        }
        
        taskRepository.deleteById(taskId);
    }
}
