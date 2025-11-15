package com.example.demo.interfaces.rest;

import com.example.demo.application.command.CreateTaskCommand;
import com.example.demo.application.dto.TaskDto;
import com.example.demo.application.usecase.*;
import org.springframework.http.HttpStatus;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.*;

import java.util.List;
import java.util.Objects;
import java.util.UUID;

/**
 * REST controller for Task operations.
 * Entry point for HTTP requests.
 * Delegates to use cases for business logic.
 */
@RestController
@RequestMapping("/api/tasks")
public class TaskController {
    
    private final CreateTaskUseCase createTaskUseCase;
    private final GetTaskUseCase getTaskUseCase;
    private final ListTasksUseCase listTasksUseCase;
    private final CompleteTaskUseCase completeTaskUseCase;
    private final DeleteTaskUseCase deleteTaskUseCase;

    public TaskController(CreateTaskUseCase createTaskUseCase,
                         GetTaskUseCase getTaskUseCase,
                         ListTasksUseCase listTasksUseCase,
                         CompleteTaskUseCase completeTaskUseCase,
                         DeleteTaskUseCase deleteTaskUseCase) {
        this.createTaskUseCase = Objects.requireNonNull(createTaskUseCase);
        this.getTaskUseCase = Objects.requireNonNull(getTaskUseCase);
        this.listTasksUseCase = Objects.requireNonNull(listTasksUseCase);
        this.completeTaskUseCase = Objects.requireNonNull(completeTaskUseCase);
        this.deleteTaskUseCase = Objects.requireNonNull(deleteTaskUseCase);
    }

    /**
     * Create a new task.
     */
    @PostMapping
    public ResponseEntity<TaskDto> createTask(@RequestBody CreateTaskRequest request) {
        CreateTaskCommand command = new CreateTaskCommand(
            request.title(),
            request.description()
        );
        TaskDto task = createTaskUseCase.execute(command);
        return ResponseEntity.status(HttpStatus.CREATED).body(task);
    }

    /**
     * Get a task by ID.
     */
    @GetMapping("/{id}")
    public ResponseEntity<TaskDto> getTask(@PathVariable UUID id) {
        TaskDto task = getTaskUseCase.execute(id);
        return ResponseEntity.ok(task);
    }

    /**
     * List all tasks.
     */
    @GetMapping
    public ResponseEntity<List<TaskDto>> listTasks() {
        List<TaskDto> tasks = listTasksUseCase.execute();
        return ResponseEntity.ok(tasks);
    }

    /**
     * Mark a task as completed.
     */
    @PutMapping("/{id}/complete")
    public ResponseEntity<TaskDto> completeTask(@PathVariable UUID id) {
        TaskDto task = completeTaskUseCase.execute(id);
        return ResponseEntity.ok(task);
    }

    /**
     * Delete a task.
     */
    @DeleteMapping("/{id}")
    public ResponseEntity<Void> deleteTask(@PathVariable UUID id) {
        deleteTaskUseCase.execute(id);
        return ResponseEntity.noContent().build();
    }
}
