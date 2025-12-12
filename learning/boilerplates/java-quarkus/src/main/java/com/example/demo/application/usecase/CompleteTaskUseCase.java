package com.example.demo.application.usecase;

import com.example.demo.application.dto.TaskDto;
import com.example.demo.domain.model.entity.Task;
import com.example.demo.domain.model.valueobject.TaskId;
import com.example.demo.domain.port.TaskRepository;
import jakarta.enterprise.context.ApplicationScoped;
import jakarta.transaction.Transactional;

import java.util.Objects;
import java.util.UUID;

/**
 * Use case for marking a task as completed.
 */
@ApplicationScoped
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
