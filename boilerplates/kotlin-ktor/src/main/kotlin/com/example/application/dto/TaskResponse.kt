package com.example.application.dto

import com.example.domain.entities.Task
import com.example.domain.valueobjects.TaskStatus
import kotlinx.serialization.Serializable

/**
 * DTO for task responses.
 * Represents the output boundary for task-related use cases.
 */
@Serializable
data class TaskResponse(
    val id: String,
    val title: String,
    val description: String?,
    val status: String,
    val createdAt: String,
    val updatedAt: String
) {
    companion object {
        fun fromDomain(task: Task): TaskResponse {
            return TaskResponse(
                id = task.id.toString(),
                title = task.title,
                description = task.description,
                status = task.status.name,
                createdAt = task.createdAt.toString(),
                updatedAt = task.updatedAt.toString()
            )
        }
    }
}
