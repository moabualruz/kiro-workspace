package com.example.application.dto

import kotlinx.serialization.Serializable

/**
 * DTO for creating a new task.
 * Represents the input boundary for the create task use case.
 */
@Serializable
data class CreateTaskRequest(
    val title: String,
    val description: String? = null
)
