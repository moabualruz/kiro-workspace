package com.example.application.commands

import com.example.domain.entities.{{EntityName}}
import com.example.domain.repositories.{{RepositoryName}}
import com.example.domain.valueobjects.{{IdType}}
import com.example.domain.events.DomainEvent

/**
 * {{CommandName}} command
 * 
 * Represents the intent to {{commandName}}.
 * Commands are immutable and represent user intentions.
 */
data class {{CommandName}}Command(
    val {{field1}}: String,
    val {{field2}}: String
    // Add more command fields as needed
)

/**
 * {{CommandName}} command handler
 * 
 * Executes the {{commandName}} command by coordinating domain entities and repositories.
 */
class {{CommandName}}CommandHandler(
    private val {{repositoryName}}: {{RepositoryName}},
    private val eventBus: EventBus
    // Inject additional repositories or domain services here
) {
    /**
     * Handles the {{commandName}} command
     * 
     * @param command The command to execute
     * @throws ValidationException if command is invalid
     * @throws ConflictException if entity already exists
     * @throws NotFoundException if required entity is not found
     */
    suspend fun handle(command: {{CommandName}}Command) {
        // 1. Validate command
        validate(command)

        // 2. Check business rules
        checkBusinessRules(command)

        // 3. Create or retrieve domain entity
        val {{entityName}} = createOrRetrieve{{EntityName}}(command)

        // 4. Execute business logic (in entity)
        // {{entityName}}.someBusinessMethod()

        // 5. Persist entity
        {{repositoryName}}.save({{entityName}})

        // 6. Publish domain events
        publishDomainEvents({{entityName}})
    }

    /**
     * Validates the command
     */
    private fun validate(command: {{CommandName}}Command) {
        require(command.{{field1}}.isNotBlank()) { "{{Field1}} is required" }
        require(command.{{field2}}.isNotBlank()) { "{{Field2}} is required" }
        // Add more validation rules here
    }

    /**
     * Checks business rules before executing command
     */
    private suspend fun checkBusinessRules(command: {{CommandName}}Command) {
        // Example: Check if entity already exists
        // val existing = {{repositoryName}}.findBy{{Field1}}(command.{{field1}})
        // if (existing != null) {
        //     throw ConflictException("{{EntityName}} with this {{field1}} already exists")
        // }

        // Add more business rule checks here
    }

    /**
     * Creates or retrieves the domain entity
     */
    private suspend fun createOrRetrieve{{EntityName}}(command: {{CommandName}}Command): {{EntityName}} {
        // Example: Create new entity
        val {{entityName}} = {{EntityName}}(
            id = {{IdType}}.generate(),
            {{field1}} = command.{{field1}},
            {{field2}} = command.{{field2}}
        )

        // Example: Retrieve existing entity
        // val {{entityName}} = {{repositoryName}}.findById(command.id)
        //     ?: throw NotFoundException("{{EntityName}} ${command.id} not found")

        return {{entityName}}
    }

    /**
     * Publishes domain events from the entity
     */
    private suspend fun publishDomainEvents({{entityName}}: {{EntityName}}) {
        val events = {{entityName}}.getDomainEvents()
        
        events.forEach { event ->
            eventBus.publish(event)
        }
        
        {{entityName}}.clearDomainEvents()
    }
}

// Event Bus interface

interface EventBus {
    suspend fun publish(event: DomainEvent)
}

// Custom exception classes

class ValidationException(message: String) : Exception(message)
class ConflictException(message: String) : Exception(message)
class NotFoundException(message: String) : Exception(message)
