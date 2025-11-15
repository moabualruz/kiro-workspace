package com.example.application.usecases

import com.example.domain.entities.{{EntityName}}
import com.example.domain.repositories.{{RepositoryName}}
import com.example.domain.valueobjects.{{IdType}}
import java.time.Instant

/**
 * Input DTO for {{UseCaseName}} use case
 */
data class {{UseCaseName}}Input(
    val {{inputField1}}: String,
    val {{inputField2}}: String
    // Add more input fields as needed
)

/**
 * Output DTO for {{UseCaseName}} use case
 */
data class {{UseCaseName}}Output(
    val {{outputField1}}: String,
    val {{outputField2}}: String,
    val createdAt: Instant
    // Add more output fields as needed
)

/**
 * {{UseCaseName}} use case
 * 
 * Orchestrates the {{useCaseName}} operation by coordinating domain entities and repositories.
 */
class {{UseCaseName}}UseCase(
    private val {{repositoryName}}: {{RepositoryName}}
    // Inject additional repositories or domain services here
) {
    /**
     * Executes the {{useCaseName}} operation
     * 
     * @param input The input data for the operation
     * @return The result of the operation
     * @throws ValidationException if input is invalid
     * @throws ConflictException if entity already exists
     * @throws NotFoundException if required entity is not found
     */
    suspend fun execute(input: {{UseCaseName}}Input): {{UseCaseName}}Output {
        // 1. Validate input (basic validation, domain validation in entity)
        validateInput(input)

        // 2. Check business rules (e.g., uniqueness, existence)
        checkBusinessRules(input)

        // 3. Create or retrieve domain entity
        val {{entityName}} = createOrRetrieve{{EntityName}}(input)

        // 4. Execute business logic (in entity)
        // {{entityName}}.someBusinessMethod()

        // 5. Persist entity
        {{repositoryName}}.save({{entityName}})

        // 6. Publish domain events
        publishDomainEvents({{entityName}})

        // 7. Return output DTO
        return toOutput({{entityName}})
    }

    /**
     * Validates the input data
     */
    private fun validateInput(input: {{UseCaseName}}Input) {
        require(input.{{inputField1}}.isNotBlank()) { "{{InputField1}} is required" }
        require(input.{{inputField2}}.isNotBlank()) { "{{InputField2}} is required" }
        // Add more validation rules here
    }

    /**
     * Checks business rules before creating/updating entity
     */
    private suspend fun checkBusinessRules(input: {{UseCaseName}}Input) {
        // Example: Check if entity already exists
        // val existing = {{repositoryName}}.findBy{{InputField1}}(input.{{inputField1}})
        // if (existing != null) {
        //     throw ConflictException("{{EntityName}} with this {{inputField1}} already exists")
        // }

        // Add more business rule checks here
    }

    /**
     * Creates or retrieves the domain entity
     */
    private suspend fun createOrRetrieve{{EntityName}}(input: {{UseCaseName}}Input): {{EntityName}} {
        // Example: Create new entity
        val {{entityName}} = {{EntityName}}(
            id = {{IdType}}.generate(),
            {{inputField1}} = input.{{inputField1}},
            {{inputField2}} = input.{{inputField2}}
        )

        // Example: Retrieve existing entity
        // val {{entityName}} = {{repositoryName}}.findById(input.id)
        //     ?: throw NotFoundException("{{EntityName}} ${input.id} not found")

        return {{entityName}}
    }

    /**
     * Publishes domain events from the entity
     */
    private suspend fun publishDomainEvents({{entityName}}: {{EntityName}}) {
        val events = {{entityName}}.getDomainEvents()
        
        events.forEach { event ->
            // Publish event to event bus
            // eventPublisher.publish(event)
            println("Domain event: $event")
        }
        
        {{entityName}}.clearDomainEvents()
    }

    /**
     * Converts domain entity to output DTO
     */
    private fun toOutput({{entityName}}: {{EntityName}}): {{UseCaseName}}Output {
        return {{UseCaseName}}Output(
            {{outputField1}} = {{entityName}}.id.value,
            {{outputField2}} = {{entityName}}.{{inputField1}},
            createdAt = {{entityName}}.createdAt
            // Map more fields as needed
        )
    }
}

// Custom exception classes

class ValidationException(message: String) : Exception(message)
class ConflictException(message: String) : Exception(message)
class NotFoundException(message: String) : Exception(message)
