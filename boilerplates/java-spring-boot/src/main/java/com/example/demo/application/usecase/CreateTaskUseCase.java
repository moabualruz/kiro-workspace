package com.example.demo.application.usecase;

import com.example.demo.application.command.CreateTaskCommand;
import com.example.demo.application.dto.TaskDto;
import com.example.demo.domain.model.entity.Task;
import com.example.demo.domain.model.valueobject.TaskDescription;
import com.example.demo.domain.model.valueobject.TaskTitle;
import com.example.demo.domain.port.TaskRepository;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;

import java.util.Objects;

/**
 * Use case for creating a new task.
 * Orchestrates domain logic and persistence.
 */
@Service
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
