<?php

declare(strict_types=1);

namespace {{Namespace}}\Infrastructure\Persistence\Repository;

use {{Namespace}}\Domain\Entity\{{EntityName}};
use {{Namespace}}\Domain\Repository\{{EntityName}}RepositoryInterface;
use {{Namespace}}\Domain\ValueObject\{{IdType}};
use Doctrine\ORM\EntityManagerInterface;
use Doctrine\ORM\EntityRepository;

/**
 * Doctrine implementation of {{EntityName}}RepositoryInterface.
 * Translates between domain and persistence layers.
 */
final class Doctrine{{EntityName}}Repository implements {{EntityName}}RepositoryInterface
{
    private EntityManagerInterface $entityManager;
    private EntityRepository $repository;

    public function __construct(EntityManagerInterface $entityManager)
    {
        $this->entityManager = $entityManager;
        $this->repository = $entityManager->getRepository({{EntityName}}::class);
    }

    public function save({{EntityName}} ${{entityName}}): {{EntityName}}
    {
        try {
            $this->entityManager->persist(${{entityName}});
            $this->entityManager->flush();
            
            return ${{entityName}};
        } catch (\Exception $e) {
            throw new RepositoryException(
                sprintf('Failed to save {{entity_name}}: %s', $e->getMessage()),
                0,
                $e
            );
        }
    }

    public function findById({{IdType}} $id): ?{{EntityName}}
    {
        try {
            return $this->repository->find($id->value());
        } catch (\Exception $e) {
            throw new RepositoryException(
                sprintf('Failed to find {{entity_name}} by id: %s', $e->getMessage()),
                0,
                $e
            );
        }
    }

    public function findAll(): array
    {
        try {
            return $this->repository->findBy([], ['createdAt' => 'DESC']);
        } catch (\Exception $e) {
            throw new RepositoryException(
                sprintf('Failed to find all {{entity_name}}s: %s', $e->getMessage()),
                0,
                $e
            );
        }
    }

    public function delete({{IdType}} $id): bool
    {
        try {
            ${{entityName}} = $this->findById($id);
            
            if (${{entityName}} === null) {
                return false;
            }
            
            $this->entityManager->remove(${{entityName}});
            $this->entityManager->flush();
            
            return true;
        } catch (\Exception $e) {
            throw new RepositoryException(
                sprintf('Failed to delete {{entity_name}}: %s', $e->getMessage()),
                0,
                $e
            );
        }
    }

    public function exists({{IdType}} $id): bool
    {
        try {
            $qb = $this->entityManager->createQueryBuilder();
            $qb->select('COUNT(e.id)')
                ->from({{EntityName}}::class, 'e')
                ->where('e.id = :id')
                ->setParameter('id', $id->value());
            
            return (int) $qb->getQuery()->getSingleScalarResult() > 0;
        } catch (\Exception $e) {
            throw new RepositoryException(
                sprintf('Failed to check {{entity_name}} existence: %s', $e->getMessage()),
                0,
                $e
            );
        }
    }

    // Add custom query methods here
    // Example:
    // public function findBy{{Property1}}({{Property1Type}} ${{property1}}): array
    // {
    //     try {
    //         return $this->repository->findBy(['{{property1}}' => ${{property1}}->value()]);
    //     } catch (\Exception $e) {
    //         throw new RepositoryException(
    //             sprintf('Failed to find {{entity_name}}s by {{property1}}: %s', $e->getMessage()),
    //             0,
    //             $e
    //         );
    //     }
    // }

    /**
     * Begin a transaction
     */
    public function beginTransaction(): void
    {
        $this->entityManager->beginTransaction();
    }

    /**
     * Commit a transaction
     */
    public function commit(): void
    {
        try {
            $this->entityManager->flush();
            $this->entityManager->commit();
        } catch (\Exception $e) {
            $this->entityManager->rollback();
            throw new RepositoryException(
                sprintf('Failed to commit transaction: %s', $e->getMessage()),
                0,
                $e
            );
        }
    }

    /**
     * Rollback a transaction
     */
    public function rollback(): void
    {
        $this->entityManager->rollback();
    }
}

/**
 * Exception thrown when repository operations fail
 */
final class RepositoryException extends \RuntimeException
{
}
