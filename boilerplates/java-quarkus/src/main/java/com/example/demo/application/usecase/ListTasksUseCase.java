package com.example.demo.application.usecase;

import com.example.demo.application.dto.TaskDto;
import com.example.demo.domain.port.TaskRepository;
import jakarta.enterprise.context.ApplicationScoped;

import java.util.List;
import java.util.Objects;
import java.util.stream.Collectors;

/**
 * Use case for listing all tasks.
 */
@ApplicationScoped
public class ListTasksUseCase {
    
    private final TaskRepository taskRepository;

    public ListTasksUseCase(TaskRepository taskRepository) {
        this.taskRepository = Objects.requireNonNull(taskRepository);
    }

    public List<TaskDto> execute() {
        return taskRepository.findAll()
            .stream()
            .map(TaskDto::fromDomain)
            .collect(Collectors.toList());
    }
}
