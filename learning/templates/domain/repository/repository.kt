package com.example.domain.repositories

import com.example.domain.entities.{{EntityName}}
import com.example.domain.valueobjects.{{IdType}}

/**
 * {{EntityName}} repository interface
 * 
 * Defines the contract for persisting and retrieving {{EntityName}} entities.
 * This is a port in hexagonal architecture.
 */
interface {{EntityName}}Repository {
    /**
     * Saves a {{entityName}} (create or update)
     */
    suspend fun save({{entityName}}: {{EntityName}})

    /**
     * Finds a {{entityName}} by ID
     * @return The {{entityName}} if found, null otherwise
     */
    suspend fun findById(id: {{IdType}}): {{EntityName}}?

    /**
     * Finds all {{entityName}}s
     */
    suspend fun findAll(): List<{{EntityName}}>

    /**
     * Deletes a {{entityName}} by ID
     */
    suspend fun delete(id: {{IdType}})

    /**
     * Checks if a {{entityName}} exists by ID
     */
    suspend fun exists(id: {{IdType}}): Boolean

    /**
     * Counts all {{entityName}}s
     */
    suspend fun count(): Long

    // Add custom query methods here
    // Example:
    // suspend fun findBy{{Property1}}({{property1}}: {{property1Type}}): List<{{EntityName}}>
}
