<?php

declare(strict_types=1);

namespace App\Infrastructure\Persistence;

use App\Domain\Entity\Task;
use App\Domain\Repository\TaskRepositoryInterface;
use App\Domain\ValueObject\TaskId;
use Doctrine\ORM\EntityManagerInterface;
use Doctrine\ORM\EntityRepository;

/**
 * Doctrine implementation of TaskRepository (adapter).
 * Implements the domain repository interface using Doctrine ORM.
 */
final class DoctrineTaskRepository implements TaskRepositoryInterface
{
    private EntityRepository $repository;

    public function __construct(
        private readonly EntityManagerInterface $entityManager
    ) {
        $this->repository = $entityManager->getRepository(Task::class);
    }

    public function save(Task $task): void
    {
        $this->entityManager->persist($task);
        $this->entityManager->flush();
    }

    public function findById(TaskId $id): ?Task
    {
        return $this->repository->find($id->toString());
    }

    public function findAll(): array
    {
        return $this->repository->findAll();
    }

    public function deleteById(TaskId $id): bool
    {
        $task = $this->findById($id);

        if ($task === null) {
            return false;
        }

        $this->entityManager->remove($task);
        $this->entityManager->flush();

        return true;
    }

    public function existsById(TaskId $id): bool
    {
        return $this->findById($id) !== null;
    }
}
