package com.example.application.usecase;

import com.example.application.dto.TaskDto;
import com.example.domain.port.TaskRepository;
import jakarta.inject.Singleton;

import java.util.List;
import java.util.Objects;
import java.util.stream.Collectors;

/**
 * Use case for listing all tasks.
 */
@Singleton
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
