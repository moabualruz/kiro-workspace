package com.example.domain.repository;

import com.example.domain.entity.{{EntityName}};
import com.example.domain.valueobject.{{IdType}};

import java.util.List;
import java.util.Optional;

/**
 * {{EntityName}} repository interface
 * 
 * Defines the contract for persisting and retrieving {{EntityName}} entities.
 * This is a port in hexagonal architecture.
 */
public interface {{EntityName}}Repository {
    /**
     * Saves a {{entityName}} (create or update)
     */
    void save({{EntityName}} {{entityName}});

    /**
     * Finds a {{entityName}} by ID
     * 
     * @param id The {{entityName}} ID
     * @return Optional containing the {{entityName}} if found, empty otherwise
     */
    Optional<{{EntityName}}> findById({{IdType}} id);

    /**
     * Finds all {{entityName}}s
     * 
     * @return List of all {{entityName}}s
     */
    List<{{EntityName}}> findAll();

    /**
     * Deletes a {{entityName}} by ID
     * 
     * @param id The {{entityName}} ID to delete
     */
    void delete({{IdType}} id);

    /**
     * Checks if a {{entityName}} exists by ID
     * 
     * @param id The {{entityName}} ID
     * @return true if exists, false otherwise
     */
    boolean exists({{IdType}} id);

    /**
     * Counts all {{entityName}}s
     * 
     * @return The total count
     */
    long count();

    // Add custom query methods here
    // Example:
    // List<{{EntityName}}> findBy{{Property1}}({{property1Type}} {{property1}});
}
