<?php

declare(strict_types=1);

namespace App\Application\DTO;

/**
 * DTO for creating a new task.
 * Represents the input boundary for the create task use case.
 */
final readonly class CreateTaskRequest
{
    public function __construct(
        public string $title,
        public ?string $description = null
    ) {
    }
}
