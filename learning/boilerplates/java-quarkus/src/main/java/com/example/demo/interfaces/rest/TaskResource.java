package com.example.demo.interfaces.rest;

import com.example.demo.application.command.CreateTaskCommand;
import com.example.demo.application.dto.TaskDto;
import com.example.demo.application.usecase.*;
import jakarta.validation.Valid;
import jakarta.ws.rs.*;
import jakarta.ws.rs.core.MediaType;
import jakarta.ws.rs.core.Response;

import java.util.List;
import java.util.Objects;
import java.util.UUID;

/**
 * REST resource for Task operations.
 * Entry point for HTTP requests.
 * Delegates to use cases for business logic.
 */
@Path("/api/tasks")
@Produces(MediaType.APPLICATION_JSON)
@Consumes(MediaType.APPLICATION_JSON)
public class TaskResource {
    
    private final CreateTaskUseCase createTaskUseCase;
    private final GetTaskUseCase getTaskUseCase;
    private final ListTasksUseCase listTasksUseCase;
    private final CompleteTaskUseCase completeTaskUseCase;
    private final DeleteTaskUseCase deleteTaskUseCase;

    public TaskResource(CreateTaskUseCase createTaskUseCase,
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
    @POST
    public Response createTask(@Valid CreateTaskRequest request) {
        CreateTaskCommand command = new CreateTaskCommand(
            request.title(),
            request.description()
        );
        TaskDto task = createTaskUseCase.execute(command);
        return Response.status(Response.Status.CREATED).entity(task).build();
    }

    /**
     * Get a task by ID.
     */
    @GET
    @Path("/{id}")
    public Response getTask(@PathParam("id") UUID id) {
        TaskDto task = getTaskUseCase.execute(id);
        return Response.ok(task).build();
    }

    /**
     * List all tasks.
     */
    @GET
    public Response listTasks() {
        List<TaskDto> tasks = listTasksUseCase.execute();
        return Response.ok(tasks).build();
    }

    /**
     * Mark a task as completed.
     */
    @PUT
    @Path("/{id}/complete")
    public Response completeTask(@PathParam("id") UUID id) {
        TaskDto task = completeTaskUseCase.execute(id);
        return Response.ok(task).build();
    }

    /**
     * Delete a task.
     */
    @DELETE
    @Path("/{id}")
    public Response deleteTask(@PathParam("id") UUID id) {
        deleteTaskUseCase.execute(id);
        return Response.noContent().build();
    }
}
