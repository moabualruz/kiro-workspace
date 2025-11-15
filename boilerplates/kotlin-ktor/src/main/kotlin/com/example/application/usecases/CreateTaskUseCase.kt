package com.example.application.usecases

import com.example.application.dto.CreateTaskRequest
import com.example.application.dto.TaskResponse
import com.example.domain.entities.Task
import com.example.domain.repositories.TaskRepository

/**
 * Use case for creating a new task.
 * Orchestrates domain logic and repository operations.
 */
class CreateTaskUseCase(
    private val taskRepository: TaskRepository
) {
    suspend fun execute(request: CreateTaskRequest): TaskResponse {
        // Create domain entity with business rules
        val task = Task.create(
            title = request.title,
            description = request.description
        )
        
        // Persist through repository port
        val savedTask = taskRepository.save(task)
        
        // Map to response DTO
        return TaskResponse.fromDomain(savedTask)
    }
}
