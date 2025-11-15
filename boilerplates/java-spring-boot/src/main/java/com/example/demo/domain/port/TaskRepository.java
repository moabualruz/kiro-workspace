package com.example.demo.domain.port;

import com.example.demo.domain.model.entity.Task;
import com.example.demo.domain.model.valueobject.TaskId;

import java.util.List;
import java.util.Optional;

/**
 * Repository port (interface) for Task entity.
 * Defines the contract for persistence operations.
 * Implementations are in the infrastructure layer.
 */
public interface TaskRepository {
    
    /**
     * Save a task (create or update).
     */
    Task save(Task task);
    
    /**
     * Find a task by its ID.
     */
    Optional<Task> findById(TaskId id);
    
    /**
     * Find all tasks.
     */
    List<Task> findAll();
    
    /**
     * Delete a task by its ID.
     */
    void deleteById(TaskId id);
    
    /**
     * Check if a task exists by its ID.
     */
    boolean existsById(TaskId id);
}
