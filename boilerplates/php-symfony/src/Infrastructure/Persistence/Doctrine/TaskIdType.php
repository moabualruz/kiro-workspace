<?php

declare(strict_types=1);

namespace App\Infrastructure\Persistence\Doctrine;

use App\Domain\ValueObject\TaskId;
use Doctrine\DBAL\Platforms\AbstractPlatform;
use Doctrine\DBAL\Types\GuidType;

/**
 * Custom Doctrine type for TaskId value object.
 * Allows Doctrine to persist TaskId as a string (UUID).
 */
final class TaskIdType extends GuidType
{
    public const NAME = 'task_id';

    public function convertToPHPValue($value, AbstractPlatform $platform): ?TaskId
    {
        if ($value === null || $value instanceof TaskId) {
            return $value;
        }

        return TaskId::fromString($value);
    }

    public function convertToDatabaseValue($value, AbstractPlatform $platform): ?string
    {
        if ($value === null) {
            return null;
        }

        if ($value instanceof TaskId) {
            return $value->toString();
        }

        return $value;
    }

    public function getName(): string
    {
        return self::NAME;
    }

    public function requiresSQLCommentHint(AbstractPlatform $platform): bool
    {
        return true;
    }
}
