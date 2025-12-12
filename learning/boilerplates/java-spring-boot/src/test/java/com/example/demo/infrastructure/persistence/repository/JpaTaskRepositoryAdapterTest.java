package com.example.demo.infrastructure.persistence.repository;

import com.example.demo.domain.model.entity.Task;
import com.example.demo.domain.model.valueobject.TaskDescription;
import com.example.demo.domain.model.valueobject.TaskTitle;
import org.junit.jupiter.api.Test;
import org.springframework.beans.factory.annotation.Autowired;
import org.springframework.boot.test.autoconfigure.orm.jpa.DataJpaTest;
import org.springframework.context.annotation.Import;
import org.springframework.test.context.ActiveProfiles;

import java.util.List;
import java.util.Optional;

import static org.junit.jupiter.api.Assertions.*;

/**
 * Integration tests for JpaTaskRepositoryAdapter.
 * Uses in-memory H2 database for testing.
 */
@DataJpaTest
@Import({JpaTaskRepositoryAdapter.class, com.example.demo.infrastructure.persistence.mapper.TaskMapper.class})
@ActiveProfiles("test")
class JpaTaskRepositoryAdapterTest {

    @Autowired
    private JpaTaskRepositoryAdapter repository;

    @Test
    void shouldSaveAndRetrieveTask() {
        // Given
        Task task = Task.create(
            TaskTitle.of("Test Task"),
            TaskDescription.of("Test Description")
        );

        // When
        Task saved = repository.save(task);
        Optional<Task> retrieved = repository.findById(saved.getId());

        // Then
        assertTrue(retrieved.isPresent());
        assertEquals(saved.getId(), retrieved.get().getId());
        assertEquals(saved.getTitle(), retrieved.get().getTitle());
        assertEquals(saved.getDescription(), retrieved.get().getDescription());
    }

    @Test
    void shouldFindAllTasks() {
        // Given
        Task task1 = Task.create(TaskTitle.of("Task 1"), TaskDescription.of("Description 1"));
        Task task2 = Task.create(TaskTitle.of("Task 2"), TaskDescription.of("Description 2"));
        repository.save(task1);
        repository.save(task2);

        // When
        List<Task> tasks = repository.findAll();

        // Then
        assertTrue(tasks.size() >= 2);
    }

    @Test
    void shouldDeleteTask() {
        // Given
        Task task = Task.create(TaskTitle.of("Task to Delete"), TaskDescription.of("Description"));
        Task saved = repository.save(task);

        // When
        repository.deleteById(saved.getId());

        // Then
        assertFalse(repository.existsById(saved.getId()));
    }

    @Test
    void shouldReturnEmptyWhenTaskNotFound() {
        // Given
        Task task = Task.create(TaskTitle.of("Test"), TaskDescription.of("Test"));

        // When
        Optional<Task> result = repository.findById(task.getId());

        // Then
        assertFalse(result.isPresent());
    }
}
