<?php

declare(strict_types=1);

namespace App\Domain\ValueObject;

/**
 * Value object representing the status of a task.
 * Defines valid task states and transitions.
 */
enum TaskStatus: string
{
    case PENDING = 'PENDING';
    case IN_PROGRESS = 'IN_PROGRESS';
    case COMPLETED = 'COMPLETED';
    case CANCELLED = 'CANCELLED';

    public function canTransitionTo(self $newStatus): bool
    {
        return match ($this) {
            self::PENDING => in_array($newStatus, [self::IN_PROGRESS, self::CANCELLED], true),
            self::IN_PROGRESS => in_array($newStatus, [self::COMPLETED, self::CANCELLED], true),
            self::COMPLETED, self::CANCELLED => false,
        };
    }
}
