package com.example.infrastructure.persistence

import org.jetbrains.exposed.sql.Table
import org.jetbrains.exposed.sql.kotlin.datetime.timestamp

/**
 * Exposed table definition for tasks.
 * Maps domain Task entity to database schema.
 */
object TaskTable : Table("tasks") {
    val id = uuid("id")
    val title = varchar("title", 200)
    val description = text("description").nullable()
    val status = varchar("status", 50)
    val createdAt = timestamp("created_at")
    val updatedAt = timestamp("updated_at")
    
    override val primaryKey = PrimaryKey(id)
}
