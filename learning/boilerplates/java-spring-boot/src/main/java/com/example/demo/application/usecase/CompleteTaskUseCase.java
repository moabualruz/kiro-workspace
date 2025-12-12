package com.example.demo.application.usecase;

import com.example.demo.application.dto.TaskDto;
import com.example.demo.domain.model.entity.Task;
import com.example.demo.domain.model.valueobject.TaskId;
import com.example.demo.domain.port.TaskRepository;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;

import java.util.Objects;
import java.util.UUID;

/**
 * Use case for marking a task as completed.
 */
@Service
public class CompleteTaskUseCase {
    
    private final TaskRepository taskRepository;

    public CompleteTaskUseCase(TaskRepository taskRepository) {
        this.taskRepository = Objects.requireNonNull(taskRepository);
    }

    @Transactional
    public TaskDto execute(UUID id) {
        Objects.requireNonNull(id, "Task ID cannot be null");
        
        TaskId taskId = TaskId.of(id);
        Task task = taskRepository.findById(taskId)
            .orElseThrow(() -> new TaskNotFoundException(taskId));
        
        // Domain logic handles completion
        Task completedTask = task.complete();
        
        // Persist changes
        Task savedTask = taskRepository.save(completedTask);
        
        return TaskDto.fromDomain(savedTask);
    }
}
