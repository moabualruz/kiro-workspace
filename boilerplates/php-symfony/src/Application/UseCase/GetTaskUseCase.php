<?php

declare(strict_types=1);

namespace App\Application\UseCase;

use App\Application\DTO\TaskResponse;
use App\Domain\Repository\TaskRepositoryInterface;
use App\Domain\ValueObject\TaskId;

/**
 * Use case for retrieving a single task by ID.
 */
final readonly class GetTaskUseCase
{
    public function __construct(
        private TaskRepositoryInterface $taskRepository
    ) {
    }

    public function execute(string $id): ?TaskResponse
    {
        $taskId = TaskId::fromString($id);
        $task = $this->taskRepository->findById($taskId);

        if ($task === null) {
            return null;
        }

        return TaskResponse::fromDomain($task);
    }
}
