package com.example.domain.valueobjects

/**
 * Value object representing the status of a task.
 * Defines valid task states and transitions.
 */
enum class TaskStatus {
    PENDING,
    IN_PROGRESS,
    COMPLETED,
    CANCELLED;
    
    fun canTransitionTo(newStatus: TaskStatus): Boolean {
        return when (this) {
            PENDING -> newStatus in setOf(IN_PROGRESS, CANCELLED)
            IN_PROGRESS -> newStatus in setOf(COMPLETED, CANCELLED)
            COMPLETED -> false
            CANCELLED -> false
        }
    }
}
