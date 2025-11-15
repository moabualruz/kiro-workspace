<?php

declare(strict_types=1);

namespace App\Application\UseCase;

use App\Domain\Repository\TaskRepositoryInterface;
use App\Domain\ValueObject\TaskId;

/**
 * Use case for deleting a task.
 */
final readonly class DeleteTaskUseCase
{
    public function __construct(
        private TaskRepositoryInterface $taskRepository
    ) {
    }

    public function execute(string $id): bool
    {
        $taskId = TaskId::fromString($id);
        return $this->taskRepository->deleteById($taskId);
    }
}
