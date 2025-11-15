<?php

declare(strict_types=1);

namespace App\Application\Query;

use App\Domain\Entity\{{EntityName}};
use App\Domain\Repository\{{RepositoryName}};
use DateTimeImmutable;

/**
 * {{QueryName}} query
 * 
 * Represents a request to {{queryName}}.
 * Queries are immutable and represent read operations.
 */
final class {{QueryName}}Query
{
    public function __construct(
        public readonly string ${{parameter1}}
        // Add more query parameters as needed
    ) {
    }
}

/**
 * Result DTO for {{QueryName}} query
 */
final class {{ResultType}}
{
    public function __construct(
        public readonly string ${{field1}},
        public readonly string ${{field2}},
        public readonly DateTimeImmutable $createdAt
        // Add more result fields as needed
    ) {
    }
}

/**
 * {{QueryName}} query handler
 * 
 * Executes the {{queryName}} query by retrieving data from repositories.
 * Queries are read-only and do not modify system state.
 */
final class {{QueryName}}QueryHandler
{
    public function __construct(
        private readonly {{RepositoryName}} ${{repositoryName}}
        // Inject additional repositories or read models here
    ) {
    }

    /**
     * Handles the {{queryName}} query
     * 
     * @param {{QueryName}}Query $query The query to execute
     * @return {{ResultType}} The query result
     * @throws NotFoundException if entity is not found
     */
    public function handle({{QueryName}}Query $query): {{ResultType}}
    {
        // 1. Validate query parameters
        $this->validate($query);

        // 2. Fetch data from repository or read model
        ${{entityName}} = $this->fetch{{EntityName}}($query);

        // 3. Map to DTO
        return $this->toDto(${{entityName}});
    }

    private function validate({{QueryName}}Query $query): void
    {
        if (empty(trim($query->{{parameter1}}))) {
            throw new ValidationException('{{Parameter1}} is required');
        }
    }

    private function fetch{{EntityName}}({{QueryName}}Query $query): {{EntityName}}
    {
        // Example: Find by ID
        ${{entityName}} = $this->{{repositoryName}}->findById($query->{{parameter1}});
        
        if (${{entityName}} === null) {
            throw new NotFoundException("{{EntityName}} {$query->{{parameter1}}} not found");
        }

        // Example: Find by other criteria
        // ${{entityName}} = $this->{{repositoryName}}->findBy{{Parameter1}}($query->{{parameter1}});

        return ${{entityName}};
    }

    private function toDto({{EntityName}} ${{entityName}}): {{ResultType}}
    {
        return new {{ResultType}}(
            ${{entityName}}->getId()->getValue(),
            ${{entityName}}->get{{Field2}}(),
            ${{entityName}}->getCreatedAt()
            // Map more fields as needed
        );
    }
}

// Custom exception classes

final class ValidationException extends \Exception
{
}

final class NotFoundException extends \Exception
{
}
