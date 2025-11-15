package com.example.domain.valueobjects

import java.util.UUID

/**
 * Value object representing a unique task identifier.
 * Immutable and validated at construction.
 */
@JvmInline
value class TaskId(val value: UUID) {
    companion object {
        fun generate(): TaskId = TaskId(UUID.randomUUID())
        
        fun fromString(value: String): TaskId {
            return try {
                TaskId(UUID.fromString(value))
            } catch (e: IllegalArgumentException) {
                throw IllegalArgumentException("Invalid TaskId format: $value", e)
            }
        }
    }
    
    override fun toString(): String = value.toString()
}
