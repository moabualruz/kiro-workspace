package com.example.domain.services

import com.example.domain.entities.{{Entity1}}
import com.example.domain.repositories.{{Repository1}}

/**
 * {{ServiceName}} domain service
 * 
 * Encapsulates domain logic that doesn't naturally fit within a single entity.
 * This service is stateless and contains business rules.
 */
class {{ServiceName}}(
    private val {{repository1}}: {{Repository1}}
) {
    /**
     * Example domain operation
     * 
     * Performs a domain-specific operation involving business logic.
     */
    suspend fun performOperation({{entity1}}: {{Entity1}}): Result<Unit> {
        return try {
            // Validate business rules
            validateBusinessRules({{entity1}})
            
            // Perform domain logic
            // Add your business logic here
            
            // Persist changes if needed
            {{repository1}}.save({{entity1}})
            
            Result.success(Unit)
        } catch (e: Exception) {
            Result.failure(e)
        }
    }

    /**
     * Validates business rules
     */
    private fun validateBusinessRules({{entity1}}: {{Entity1}}) {
        // Add validation logic here
        require({{entity1}} != null) { "{{Entity1}} cannot be null" }
    }

    // Add more domain operations here
}
