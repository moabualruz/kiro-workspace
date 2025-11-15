package com.example.domain.repositories

import com.example.domain.entities.Task
import com.example.domain.valueobjects.TaskId

/**
 * Repository interface (port) for Task persistence.
 * Defines the contract for data access without implementation details.
 * This is a domain interface implemented by infrastructure layer.
 */
interface TaskRepository {
    /**
     * Save a task (create or update).
     */
    suspend fun save(task: Task): Task
    
    /**
     * Find a task by its unique identifier.
     * Returns null if not found.
     */
    suspend fun findById(id: TaskId): Task?
    
    /**
     * Find all tasks.
     */
    suspend fun findAll(): List<Task>
    
    /**
     * Delete a task by its identifier.
     * Returns true if deleted, false if not found.
     */
    suspend fun deleteById(id: TaskId): Boolean
    
    /**
     * Check if a task exists.
     */
    suspend fun existsById(id: TaskId): Boolean
}
