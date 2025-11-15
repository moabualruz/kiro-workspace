<?php

declare(strict_types=1);

namespace App\Application\DTO;

use App\Domain\Entity\Task;

/**
 * DTO for task responses.
 * Represents the output boundary for task-related use cases.
 */
final readonly class TaskResponse
{
    public function __construct(
        public string $id,
        public string $title,
        public ?string $description,
        public string $status,
        public string $createdAt,
        public string $updatedAt
    ) {
    }

    public static function fromDomain(Task $task): self
    {
        return new self(
            $task->getId()->toString(),
            $task->getTitle(),
            $task->getDescription(),
            $task->getStatus()->value,
            $task->getCreatedAt()->format(\DateTimeInterface::ATOM),
            $task->getUpdatedAt()->format(\DateTimeInterface::ATOM)
        );
    }
}
