<?php

declare(strict_types=1);

namespace App\Domain\Entity;

use App\Domain\ValueObject\TaskId;
use App\Domain\ValueObject\TaskStatus;
use Doctrine\ORM\Mapping as ORM;

/**
 * Task entity representing a unit of work.
 * Contains business logic and enforces invariants.
 */
#[ORM\Entity]
#[ORM\Table(name: 'tasks')]
class Task
{
    #[ORM\Id]
    #[ORM\Column(type: 'task_id')]
    private TaskId $id;

    #[ORM\Column(type: 'string', length: 200)]
    private string $title;

    #[ORM\Column(type: 'text', nullable: true)]
    private ?string $description;

    #[ORM\Column(type: 'string', length: 20, enumType: TaskStatus::class)]
    private TaskStatus $status;

    #[ORM\Column(type: 'datetime_immutable')]
    private \DateTimeImmutable $createdAt;

    #[ORM\Column(type: 'datetime_immutable')]
    private \DateTimeImmutable $updatedAt;
    private function __construct(
        private TaskId $id,
        private string $title,
        private ?string $description,
        private TaskStatus $status,
        private \DateTimeImmutable $createdAt,
        private \DateTimeImmutable $updatedAt
    ) {
        $this->validateTitle($title);
        $this->validateDescription($description);
    }

    public static function create(string $title, ?string $description = null): self
    {
        $now = new \DateTimeImmutable();

        return new self(
            TaskId::generate(),
            $title,
            $description,
            TaskStatus::PENDING,
            $now,
            $now
        );
    }

    public function complete(): self
    {
        if (!$this->status->canTransitionTo(TaskStatus::COMPLETED)) {
            throw new \DomainException("Cannot complete task with status {$this->status->value}");
        }

        $this->status = TaskStatus::COMPLETED;
        $this->updatedAt = new \DateTimeImmutable();

        return $this;
    }

    public function start(): self
    {
        if (!$this->status->canTransitionTo(TaskStatus::IN_PROGRESS)) {
            throw new \DomainException("Cannot start task with status {$this->status->value}");
        }

        $this->status = TaskStatus::IN_PROGRESS;
        $this->updatedAt = new \DateTimeImmutable();

        return $this;
    }

    public function cancel(): self
    {
        if (!$this->status->canTransitionTo(TaskStatus::CANCELLED)) {
            throw new \DomainException("Cannot cancel task with status {$this->status->value}");
        }

        $this->status = TaskStatus::CANCELLED;
        $this->updatedAt = new \DateTimeImmutable();

        return $this;
    }

    public function update(?string $newTitle = null, ?string $newDescription = null): self
    {
        if (in_array($this->status, [TaskStatus::COMPLETED, TaskStatus::CANCELLED], true)) {
            throw new \DomainException("Cannot update task with status {$this->status->value}");
        }

        if ($newTitle !== null) {
            $this->validateTitle($newTitle);
            $this->title = $newTitle;
        }

        if ($newDescription !== null) {
            $this->validateDescription($newDescription);
            $this->description = $newDescription;
        }

        $this->updatedAt = new \DateTimeImmutable();

        return $this;
    }

    private function validateTitle(string $title): void
    {
        if (trim($title) === '') {
            throw new \InvalidArgumentException('Task title cannot be blank');
        }

        if (mb_strlen($title) > 200) {
            throw new \InvalidArgumentException('Task title cannot exceed 200 characters');
        }
    }

    private function validateDescription(?string $description): void
    {
        if ($description !== null && mb_strlen($description) > 1000) {
            throw new \InvalidArgumentException('Task description cannot exceed 1000 characters');
        }
    }

    // Getters
    public function getId(): TaskId
    {
        return $this->id;
    }

    public function getTitle(): string
    {
        return $this->title;
    }

    public function getDescription(): ?string
    {
        return $this->description;
    }

    public function getStatus(): TaskStatus
    {
        return $this->status;
    }

    public function getCreatedAt(): \DateTimeImmutable
    {
        return $this->createdAt;
    }

    public function getUpdatedAt(): \DateTimeImmutable
    {
        return $this->updatedAt;
    }
}
