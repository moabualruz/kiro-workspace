package com.example.infrastructure.persistence

import com.example.domain.entities.Task
import com.example.domain.repositories.TaskRepository
import com.example.domain.valueobjects.TaskId
import com.example.domain.valueobjects.TaskStatus
import com.example.infrastructure.persistence.DatabaseFactory.dbQuery
import org.jetbrains.exposed.sql.*
import org.jetbrains.exposed.sql.SqlExpressionBuilder.eq

/**
 * Implementation of TaskRepository using Exposed ORM.
 * Adapter that connects domain repository port to PostgreSQL database.
 */
class TaskRepositoryImpl : TaskRepository {
    
    override suspend fun save(task: Task): Task = dbQuery {
        val existingTask = TaskTable.selectAll().where { TaskTable.id eq task.id.value }.singleOrNull()
        
        if (existingTask != null) {
            // Update existing task
            TaskTable.update({ TaskTable.id eq task.id.value }) {
                it[title] = task.title
                it[description] = task.description
                it[status] = task.status.name
                it[updatedAt] = task.updatedAt
            }
        } else {
            // Insert new task
            TaskTable.insert {
                it[id] = task.id.value
                it[title] = task.title
                it[description] = task.description
                it[status] = task.status.name
                it[createdAt] = task.createdAt
                it[updatedAt] = task.updatedAt
            }
        }
        
        task
    }
    
    override suspend fun findById(id: TaskId): Task? = dbQuery {
        TaskTable.selectAll()
            .where { TaskTable.id eq id.value }
            .map { rowToTask(it) }
            .singleOrNull()
    }
    
    override suspend fun findAll(): List<Task> = dbQuery {
        TaskTable.selectAll()
            .map { rowToTask(it) }
    }
    
    override suspend fun deleteById(id: TaskId): Boolean = dbQuery {
        val deletedCount = TaskTable.deleteWhere { TaskTable.id eq id.value }
        deletedCount > 0
    }
    
    override suspend fun existsById(id: TaskId): Boolean = dbQuery {
        TaskTable.selectAll()
            .where { TaskTable.id eq id.value }
            .count() > 0
    }
    
    /**
     * Map database row to domain Task entity.
     */
    private fun rowToTask(row: ResultRow): Task {
        return Task(
            id = TaskId(row[TaskTable.id]),
            title = row[TaskTable.title],
            description = row[TaskTable.description],
            status = TaskStatus.valueOf(row[TaskTable.status]),
            createdAt = row[TaskTable.createdAt],
            updatedAt = row[TaskTable.updatedAt]
        )
    }
}
