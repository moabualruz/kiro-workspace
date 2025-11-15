<?php

declare(strict_types=1);

namespace App\Application\UseCase;

use App\Application\DTO\CreateTaskRequest;
use App\Application\DTO\TaskResponse;
use App\Domain\Entity\Task;
use App\Domain\Repository\TaskRepositoryInterface;

/**
 * Use case for creating a new task.
 * Orchestrates domain logic and repository operations.
 */
final readonly class CreateTaskUseCase
{
    public function __construct(
        private TaskRepositoryInterface $taskRepository
    ) {
    }

    public function execute(CreateTaskRequest $request): TaskResponse
    {
        // Create domain entity with business rules
        $task = Task::create($request->title, $request->description);

        // Persist through repository port
        $this->taskRepository->save($task);

        // Map to response DTO
        return TaskResponse::fromDomain($task);
    }
}
