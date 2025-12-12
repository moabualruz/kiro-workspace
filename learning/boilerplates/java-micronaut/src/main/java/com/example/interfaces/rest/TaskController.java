package com.example.interfaces.rest;

import com.example.application.command.CreateTaskCommand;
import com.example.application.dto.TaskDto;
import com.example.application.usecase.*;
import io.micronaut.http.HttpResponse;
import io.micronaut.http.annotation.*;
import io.micronaut.validation.Validated;
import jakarta.validation.Valid;

import java.util.List;
import java.util.Objects;
import java.util.UUID;

/**
 * REST controller for Task operations.
 * Entry point for HTTP requests.
 * Delegates to use cases for business logic.
 */
@Controller("/api/tasks")
@Validated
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
    @Post
    public HttpResponse<TaskDto> createTask(@Valid @Body CreateTaskRequest request) {
        CreateTaskCommand command = new CreateTaskCommand(
            request.title(),
            request.description()
        );
        TaskDto task = createTaskUseCase.execute(command);
        return HttpResponse.created(task);
    }

    /**
     * Get a task by ID.
     */
    @Get("/{id}")
    public HttpResponse<TaskDto> getTask(@PathVariable UUID id) {
        TaskDto task = getTaskUseCase.execute(id);
        return HttpResponse.ok(task);
    }

    /**
     * List all tasks.
     */
    @Get
    public HttpResponse<List<TaskDto>> listTasks() {
        List<TaskDto> tasks = listTasksUseCase.execute();
        return HttpResponse.ok(tasks);
    }

    /**
     * Mark a task as completed.
     */
    @Put("/{id}/complete")
    public HttpResponse<TaskDto> completeTask(@PathVariable UUID id) {
        TaskDto task = completeTaskUseCase.execute(id);
        return HttpResponse.ok(task);
    }

    /**
     * Delete a task.
     */
    @Delete("/{id}")
    public HttpResponse<Void> deleteTask(@PathVariable UUID id) {
        deleteTaskUseCase.execute(id);
        return HttpResponse.noContent();
    }
}
