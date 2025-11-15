package com.example.demo.application.usecase;

import com.example.demo.domain.model.valueobject.TaskId;
import com.example.demo.domain.port.TaskRepository;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;

import java.util.Objects;
import java.util.UUID;

/**
 * Use case for deleting a task.
 */
@Service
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
            throw new TaskNotFoundException(taskId);
        }
        
        taskRepository.deleteById(taskId);
    }
}
