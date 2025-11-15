package com.example.application.usecase;

import com.example.application.command.CreateTaskCommand;
import com.example.application.dto.TaskDto;
import com.example.domain.model.entity.Task;
import com.example.domain.model.valueobject.TaskDescription;
import com.example.domain.model.valueobject.TaskTitle;
import com.example.domain.port.TaskRepository;
import jakarta.inject.Singleton;
import jakarta.transaction.Transactional;

import java.util.Objects;

/**
 * Use case for creating a new task.
 * Orchestrates domain logic and persistence.
 */
@Singleton
public class CreateTaskUseCase {
    
    private final TaskRepository taskRepository;

    public CreateTaskUseCase(TaskRepository taskRepository) {
        this.taskRepository = Objects.requireNonNull(taskRepository);
    }

    @Transactional
    public TaskDto execute(CreateTaskCommand command) {
        // Validate command
        Objects.requireNonNull(command, "Command cannot be null");
        
        // Create domain entity
        Task task = Task.create(
            TaskTitle.of(command.title()),
            TaskDescription.of(command.description())
        );
        
        // Persist
        Task savedTask = taskRepository.save(task);
        
        // Return DTO
        return TaskDto.fromDomain(savedTask);
    }
}
