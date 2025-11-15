<?php

declare(strict_types=1);

namespace App\Tests\Domain\Entity;

use App\Domain\Entity\Task;
use App\Domain\ValueObject\TaskStatus;
use PHPUnit\Framework\TestCase;

/**
 * Unit tests for Task entity.
 * Tests business logic and invariants.
 */
final class TaskTest extends TestCase
{
    public function testCreateTask(): void
    {
        $task = Task::create('Test Task', 'Test Description');

        $this->assertSame('Test Task', $task->getTitle());
        $this->assertSame('Test Description', $task->getDescription());
        $this->assertSame(TaskStatus::PENDING, $task->getStatus());
        $this->assertInstanceOf(\DateTimeImmutable::class, $task->getCreatedAt());
        $this->assertInstanceOf(\DateTimeImmutable::class, $task->getUpdatedAt());
    }

    public function testCreateTaskWithoutDescription(): void
    {
        $task = Task::create('Test Task');

        $this->assertSame('Test Task', $task->getTitle());
        $this->assertNull($task->getDescription());
    }

    public function testCompleteTask(): void
    {
        $task = Task::create('Test Task');
        $task->complete();

        $this->assertSame(TaskStatus::COMPLETED, $task->getStatus());
    }

    public function testStartTask(): void
    {
        $task = Task::create('Test Task');
        $task->start();

        $this->assertSame(TaskStatus::IN_PROGRESS, $task->getStatus());
    }

    public function testCancelTask(): void
    {
        $task = Task::create('Test Task');
        $task->cancel();

        $this->assertSame(TaskStatus::CANCELLED, $task->getStatus());
    }

    public function testCannotCompleteCompletedTask(): void
    {
        $this->expectException(\DomainException::class);
        $this->expectExceptionMessage('Cannot complete task with status COMPLETED');

        $task = Task::create('Test Task');
        $task->complete();
        $task->complete(); // Should throw
    }

    public function testCannotUpdateCompletedTask(): void
    {
        $this->expectException(\DomainException::class);

        $task = Task::create('Test Task');
        $task->complete();
        $task->update('New Title'); // Should throw
    }

    public function testValidateTitleNotBlank(): void
    {
        $this->expectException(\InvalidArgumentException::class);
        $this->expectExceptionMessage('Task title cannot be blank');

        Task::create('   ');
    }

    public function testValidateTitleMaxLength(): void
    {
        $this->expectException(\InvalidArgumentException::class);
        $this->expectExceptionMessage('Task title cannot exceed 200 characters');

        Task::create(str_repeat('a', 201));
    }

    public function testValidateDescriptionMaxLength(): void
    {
        $this->expectException(\InvalidArgumentException::class);
        $this->expectExceptionMessage('Task description cannot exceed 1000 characters');

        Task::create('Test Task', str_repeat('a', 1001));
    }

    public function testUpdateTask(): void
    {
        $task = Task::create('Original Title', 'Original Description');
        $originalUpdatedAt = $task->getUpdatedAt();

        // Small delay to ensure timestamp changes
        usleep(1000);

        $task->update('New Title', 'New Description');

        $this->assertSame('New Title', $task->getTitle());
        $this->assertSame('New Description', $task->getDescription());
        $this->assertGreaterThan($originalUpdatedAt, $task->getUpdatedAt());
    }
}
