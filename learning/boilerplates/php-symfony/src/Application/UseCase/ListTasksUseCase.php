<?php

declare(strict_types=1);

namespace App\Application\UseCase;

use App\Application\DTO\TaskResponse;
use App\Domain\Repository\TaskRepositoryInterface;

/**
 * Use case for listing all tasks.
 */
final readonly class ListTasksUseCase
{
    public function __construct(
        private TaskRepositoryInterface $taskRepository
    ) {
    }

    /**
     * @return TaskResponse[]
     */
    public function execute(): array
    {
        $tasks = $this->taskRepository->findAll();

        return array_map(
            static fn($task) => TaskResponse::fromDomain($task),
            $tasks
        );
    }
}
