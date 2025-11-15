<?php

declare(strict_types=1);

namespace App\Domain\Repository;

use App\Domain\Entity\{{EntityName}};
use App\Domain\ValueObject\{{IdType}};

/**
 * {{EntityName}} repository interface
 * 
 * Defines the contract for persisting and retrieving {{EntityName}} entities.
 * This is a port in hexagonal architecture.
 */
interface {{EntityName}}Repository
{
    /**
     * Saves a {{entityName}} (create or update)
     */
    public function save({{EntityName}} ${{entityName}}): void;

    /**
     * Finds a {{entityName}} by ID
     * 
     * @return {{EntityName}}|null The {{entityName}} if found, null otherwise
     */
    public function findById({{IdType}} $id): ?{{EntityName}};

    /**
     * Finds all {{entityName}}s
     * 
     * @return {{EntityName}}[]
     */
    public function findAll(): array;

    /**
     * Deletes a {{entityName}} by ID
     */
    public function delete({{IdType}} $id): void;

    /**
     * Checks if a {{entityName}} exists by ID
     */
    public function exists({{IdType}} $id): bool;

    /**
     * Counts all {{entityName}}s
     */
    public function count(): int;

    // Add custom query methods here
    // Example:
    // public function findBy{{Property1}}({{property1Type}} ${{property1}}): array;
}
