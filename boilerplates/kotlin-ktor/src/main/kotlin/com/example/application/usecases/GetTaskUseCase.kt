package com.example.application.usecases

import com.example.application.dto.TaskResponse
import com.example.domain.repositories.TaskRepository
import com.example.domain.valueobjects.TaskId

/**
 * Use case for retrieving a task by ID.
 */
class GetTaskUseCase(
    private val taskRepository: TaskRepository
) {
    suspend fun execute(taskId: String): TaskResponse? {
        val id = TaskId.fromString(taskId)
        val task = taskRepository.findById(id) ?: return null
        return TaskResponse.fromDomain(task)
    }
}
