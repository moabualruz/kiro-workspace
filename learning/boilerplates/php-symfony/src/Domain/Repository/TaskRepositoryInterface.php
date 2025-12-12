<?php

declare(strict_types=1);

namespace App\Domain\Repository;

use App\Domain\Entity\Task;
use App\Domain\ValueObject\TaskId;

/**
 * Repository interface (port) for Task persistence.
 * Defines the contract for data access without implementation details.
 * This is a domain interface implemented by infrastructure layer.
 */
interface TaskRepositoryInterface
{
    /**
     * Save a task (create or update).
     */
    public function save(Task $task): void;

    /**
     * Find a task by its unique identifier.
     * Returns null if not found.
     */
    public function findById(TaskId $id): ?Task;

    /**
     * Find all tasks.
     *
     * @return Task[]
     */
    public function findAll(): array;

    /**
     * Delete a task by its identifier.
     * Returns true if deleted, false if not found.
     */
    public function deleteById(TaskId $id): bool;

    /**
     * Check if a task exists.
     */
    public function existsById(TaskId $id): bool;
}
