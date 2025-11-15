package com.example.application.usecases

import com.example.application.dto.TaskResponse
import com.example.domain.repositories.TaskRepository
import com.example.domain.valueobjects.TaskId

/**
 * Use case for completing a task.
 */
class CompleteTaskUseCase(
    private val taskRepository: TaskRepository
) {
    suspend fun execute(taskId: String): TaskResponse? {
        val id = TaskId.fromString(taskId)
        val task = taskRepository.findById(id) ?: return null
        
        // Apply business logic
        val completedTask = task.complete()
        
        // Persist changes
        val savedTask = taskRepository.save(completedTask)
        
        return TaskResponse.fromDomain(savedTask)
    }
}
