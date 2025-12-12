package com.example.demo.domain.model.entity;

import com.example.demo.domain.model.valueobject.TaskDescription;
import com.example.demo.domain.model.valueobject.TaskTitle;
import org.junit.jupiter.api.Test;

import static org.junit.jupiter.api.Assertions.*;

/**
 * Unit tests for Task entity.
 */
class TaskTest {

    @Test
    void shouldCreateTaskWithValidData() {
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
        task.complete();

        // Then
        assertTrue(task.isCompleted());
    }

    @Test
    void shouldThrowExceptionWhenCompletingAlreadyCompletedTask() {
        // Given
        Task task = Task.create(
            TaskTitle.of("Test Task"),
            TaskDescription.of("Test Description")
        );
        task.complete();

        // When & Then
        assertThrows(IllegalStateException.class, task::complete);
    }

    @Test
    void shouldUpdateTaskDetails() {
        // Given
        Task task = Task.create(
            TaskTitle.of("Original Title"),
            TaskDescription.of("Original Description")
        );
        TaskTitle newTitle = TaskTitle.of("Updated Title");
        TaskDescription newDescription = TaskDescription.of("Updated Description");

        // When
        task.update(newTitle, newDescription);

        // Then
        assertEquals(newTitle, task.getTitle());
        assertEquals(newDescription, task.getDescription());
    }
}
