package com.example.demo.domain.model.entity;

import com.example.demo.domain.model.valueobject.TaskDescription;
import com.example.demo.domain.model.valueobject.TaskTitle;
import org.junit.jupiter.api.Test;

import static org.junit.jupiter.api.Assertions.*;

/**
 * Unit tests for Task entity.
 * Tests business logic without external dependencies.
 */
class TaskTest {

    @Test
    void shouldCreateTask() {
        // Given
        TaskTitle title = TaskTitle.of("Test Task");
        TaskDescription description = TaskDescription.of("Test Description");

        // When
        Task task = Task.create(title, description);

        // Then
        assertNotNull(task);
        assertNotNull(task.getId());
        assertEquals(title, task.getTitle());
        assertEquals(description, task.getDescription());
        assertFalse(task.isCompleted());
        assertNotNull(task.getCreatedAt());
        assertNotNull(task.getUpdatedAt());
    }

    @Test
    void shouldCompleteTask() {
        // Given
        Task task = Task.create(
            TaskTitle.of("Test Task"),
            TaskDescription.of("Test Description")
        );

        // When
        Task completedTask = task.complete();

        // Then
        assertTrue(completedTask.isCompleted());
        assertEquals(task.getId(), completedTask.getId());
        assertEquals(task.getTitle(), completedTask.getTitle());
    }

    @Test
    void shouldThrowExceptionWhenCompletingAlreadyCompletedTask() {
        // Given
        Task task = Task.create(
            TaskTitle.of("Test Task"),
            TaskDescription.of("Test Description")
        );
        Task completedTask = task.complete();

        // When & Then
        assertThrows(IllegalStateException.class, completedTask::complete);
    }

    @Test
    void shouldUpdateTask() {
        // Given
        Task task = Task.create(
            TaskTitle.of("Original Title"),
            TaskDescription.of("Original Description")
        );
        TaskTitle newTitle = TaskTitle.of("Updated Title");
        TaskDescription newDescription = TaskDescription.of("Updated Description");

        // When
        Task updatedTask = task.update(newTitle, newDescription);

        // Then
        assertEquals(newTitle, updatedTask.getTitle());
        assertEquals(newDescription, updatedTask.getDescription());
        assertEquals(task.getId(), updatedTask.getId());
        assertEquals(task.isCompleted(), updatedTask.isCompleted());
    }
}
