package com.example.application.queries

import com.example.domain.entities.{{EntityName}}
import com.example.domain.repositories.{{RepositoryName}}
import java.time.Instant

/**
 * {{QueryName}} query
 * 
 * Represents a request to {{queryName}}.
 * Queries are immutable and represent read operations.
 */
data class {{QueryName}}Query(
    val {{parameter1}}: String
    // Add more query parameters as needed
)

/**
 * Result DTO for {{QueryName}} query
 */
data class {{ResultType}}(
    val {{field1}}: String,
    val {{field2}}: String,
    val createdAt: Instant
    // Add more result fields as needed
)

/**
 * {{QueryName}} query handler
 * 
 * Executes the {{queryName}} query by retrieving data from repositories.
 * Queries are read-only and do not modify system state.
 */
class {{QueryName}}QueryHandler(
    private val {{repositoryName}}: {{RepositoryName}}
    // Inject additional repositories or read models here
) {
    /**
     * Handles the {{queryName}} query
     * 
     * @param query The query to execute
     * @return The query result
     * @throws NotFoundException if entity is not found
     */
    suspend fun handle(query: {{QueryName}}Query): {{ResultType}} {
        // 1. Validate query parameters
        validate(query)

        // 2. Fetch data from repository or read model
        val {{entityName}} = fetch{{EntityName}}(query)

        // 3. Map to DTO
        return toDto({{entityName}})
    }

    /**
     * Validates the query parameters
     */
    private fun validate(query: {{QueryName}}Query) {
        require(query.{{parameter1}}.isNotBlank()) { "{{Parameter1}} is required" }
        // Add more validation rules here
    }

    /**
     * Fetches the entity from repository
     */
    private suspend fun fetch{{EntityName}}(query: {{QueryName}}Query): {{EntityName}} {
        // Example: Find by ID
        val {{entityName}} = {{repositoryName}}.findById(query.{{parameter1}})
            ?: throw NotFoundException("{{EntityName}} ${query.{{parameter1}}} not found")

        // Example: Find by other criteria
        // val {{entityName}} = {{repositoryName}}.findBy{{Parameter1}}(query.{{parameter1}})

        return {{entityName}}
    }

    /**
     * Maps domain entity to DTO
     */
    private fun toDto({{entityName}}: {{EntityName}}): {{ResultType}} {
        return {{ResultType}}(
            {{field1}} = {{entityName}}.id.value,
            {{field2}} = {{entityName}}.{{field2}},
            createdAt = {{entityName}}.createdAt
            // Map more fields as needed
        )
    }
}

// Custom exception class

class NotFoundException(message: String) : Exception(message)
