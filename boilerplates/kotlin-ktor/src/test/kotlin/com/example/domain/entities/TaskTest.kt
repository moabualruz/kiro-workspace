package com.example.domain.entities

import com.example.domain.valueobjects.TaskStatus
import org.junit.jupiter.api.Test
import org.junit.jupiter.api.assertThrows
import kotlin.test.assertEquals
import kotlin.test.assertNotNull

class TaskTest {
    
    @Test
    fun `should create task with valid data`() {
        // Act
        val task = Task.create(
            title = "Test Task",
            description = "Test Description"
        )
        
        // Assert
        assertNotNull(task.id)
        assertEquals("Test Task", task.title)
        assertEquals("Test Description", task.description)
        assertEquals(TaskStatus.PENDING, task.status)
        assertNotNull(task.createdAt)
        assertNotNull(task.updatedAt)
    }
    
    @Test
    fun `should fail to create task with blank title`() {
        // Act & Assert
        assertThrows<IllegalArgumentException> {
            Task.create(title = "")
        }
    }
    
    @Test
    fun `should complete pending task`() {
        // Arrange
        val task = Task.create(title = "Test Task")
        
        // Act
        val completedTask = task.complete()
        
        // Assert
        assertEquals(TaskStatus.COMPLETED, completedTask.status)
    }
    
    @Test
    fun `should fail to complete already completed task`() {
        // Arrange
        val task = Task.create(title = "Test Task").complete()
        
        // Act & Assert
        assertThrows<IllegalArgumentException> {
            task.complete()
        }
    }
    
    @Test
    fun `should start pending task`() {
        // Arrange
        val task = Task.create(title = "Test Task")
        
        // Act
        val startedTask = task.start()
        
        // Assert
        assertEquals(TaskStatus.IN_PROGRESS, startedTask.status)
    }
    
    @Test
    fun `should update task details`() {
        // Arrange
        val task = Task.create(title = "Original Title")
        
        // Act
        val updatedTask = task.update(newTitle = "Updated Title")
        
        // Assert
        assertEquals("Updated Title", updatedTask.title)
    }
    
    @Test
    fun `should fail to update completed task`() {
        // Arrange
        val task = Task.create(title = "Test Task").complete()
        
        // Act & Assert
        assertThrows<IllegalArgumentException> {
            task.update(newTitle = "New Title")
        }
    }
}
