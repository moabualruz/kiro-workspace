package com.example.domain.entities

import com.example.domain.valueobjects.TaskId
import com.example.domain.valueobjects.TaskStatus
import kotlinx.datetime.Clock
import kotlinx.datetime.Instant

/**
 * Task entity representing a unit of work.
 * Contains business logic and enforces invariants.
 */
data class Task(
    val id: TaskId,
    val title: String,
    val description: String?,
    val status: TaskStatus,
    val createdAt: Instant,
    val updatedAt: Instant
) {
    init {
        require(title.isNotBlank()) { "Task title cannot be blank" }
        require(title.length <= 200) { "Task title cannot exceed 200 characters" }
        description?.let {
            require(it.length <= 1000) { "Task description cannot exceed 1000 characters" }
        }
    }
    
    /**
     * Mark the task as completed.
     * Business rule: Can only complete tasks that are pending or in progress.
     */
    fun complete(): Task {
        require(status.canTransitionTo(TaskStatus.COMPLETED)) {
            "Cannot complete task with status $status"
        }
        return copy(
            status = TaskStatus.COMPLETED,
            updatedAt = Clock.System.now()
        )
    }
    
    /**
     * Start working on the task.
     * Business rule: Can only start pending tasks.
     */
    fun start(): Task {
        require(status.canTransitionTo(TaskStatus.IN_PROGRESS)) {
            "Cannot start task with status $status"
        }
        return copy(
            status = TaskStatus.IN_PROGRESS,
            updatedAt = Clock.System.now()
        )
    }
    
    /**
     * Cancel the task.
     * Business rule: Cannot cancel already completed tasks.
     */
    fun cancel(): Task {
        require(status.canTransitionTo(TaskStatus.CANCELLED)) {
            "Cannot cancel task with status $status"
        }
        return copy(
            status = TaskStatus.CANCELLED,
            updatedAt = Clock.System.now()
        )
    }
    
    /**
     * Update task details.
     * Business rule: Cannot update completed or cancelled tasks.
     */
    fun update(newTitle: String? = null, newDescription: String? = null): Task {
        require(status !in setOf(TaskStatus.COMPLETED, TaskStatus.CANCELLED)) {
            "Cannot update task with status $status"
        }
        
        val updatedTitle = newTitle ?: title
        val updatedDescription = newDescription ?: description
        
        require(updatedTitle.isNotBlank()) { "Task title cannot be blank" }
        require(updatedTitle.length <= 200) { "Task title cannot exceed 200 characters" }
        updatedDescription?.let {
            require(it.length <= 1000) { "Task description cannot exceed 1000 characters" }
        }
        
        return copy(
            title = updatedTitle,
            description = updatedDescription,
            updatedAt = Clock.System.now()
        )
    }
    
    companion object {
        /**
         * Factory method to create a new task.
         */
        fun create(
            title: String,
            description: String? = null
        ): Task {
            val now = Clock.System.now()
            return Task(
                id = TaskId.generate(),
                title = title,
                description = description,
                status = TaskStatus.PENDING,
                createdAt = now,
                updatedAt = now
            )
        }
    }
}
