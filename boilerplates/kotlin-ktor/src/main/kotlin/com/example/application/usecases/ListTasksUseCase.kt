package com.example.application.usecases

import com.example.application.dto.TaskResponse
import com.example.domain.repositories.TaskRepository

/**
 * Use case for listing all tasks.
 */
class ListTasksUseCase(
    private val taskRepository: TaskRepository
) {
    suspend fun execute(): List<TaskResponse> {
        val tasks = taskRepository.findAll()
        return tasks.map { TaskResponse.fromDomain(it) }
    }
}
