package com.example.application.usecases

import com.example.domain.repositories.TaskRepository
import com.example.domain.valueobjects.TaskId

/**
 * Use case for deleting a task.
 */
class DeleteTaskUseCase(
    private val taskRepository: TaskRepository
) {
    suspend fun execute(taskId: String): Boolean {
        val id = TaskId.fromString(taskId)
        return taskRepository.deleteById(id)
    }
}
