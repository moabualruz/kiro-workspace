<?php

declare(strict_types=1);

namespace App\Application\UseCase;

use App\Domain\Entity\{{EntityName}};
use App\Domain\Repository\{{RepositoryName}};
use App\Domain\ValueObject\{{IdType}};
use DateTimeImmutable;

/**
 * Input DTO for {{UseCaseName}} use case
 */
final class {{UseCaseName}}Input
{
    public function __construct(
        public readonly string ${{inputField1}},
        public readonly string ${{inputField2}}
        // Add more input fields as needed
    ) {
    }
}

/**
 * Output DTO for {{UseCaseName}} use case
 */
final class {{UseCaseName}}Output
{
    public function __construct(
        public readonly string ${{outputField1}},
        public readonly string ${{outputField2}},
        public readonly DateTimeImmutable $createdAt
        // Add more output fields as needed
    ) {
    }
}

/**
 * {{UseCaseName}} use case
 * 
 * Orchestrates the {{useCaseName}} operation by coordinating domain entities and repositories.
 */
final class {{UseCaseName}}UseCase
{
    public function __construct(
        private readonly {{RepositoryName}} ${{repositoryName}}
        // Inject additional repositories or domain services here
    ) {
    }

    /**
     * Executes the {{useCaseName}} operation
     * 
     * @param {{UseCaseName}}Input $input The input data for the operation
     * @return {{UseCaseName}}Output The result of the operation
     * @throws ValidationException if input is invalid
     * @throws ConflictException if entity already exists
     * @throws NotFoundException if required entity is not found
     */
    public function execute({{UseCaseName}}Input $input): {{UseCaseName}}Output
    {
        // 1. Validate input (basic validation, domain validation in entity)
        $this->validateInput($input);

        // 2. Check business rules (e.g., uniqueness, existence)
        $this->checkBusinessRules($input);

        // 3. Create or retrieve domain entity
        ${{entityName}} = $this->createOrRetrieve{{EntityName}}($input);

        // 4. Execute business logic (in entity)
        // ${{entityName}}->someBusinessMethod();

        // 5. Persist entity
        $this->{{repositoryName}}->save(${{entityName}});

        // 6. Publish domain events
        $this->publishDomainEvents(${{entityName}});

        // 7. Return output DTO
        return $this->toOutput(${{entityName}});
    }

    /**
     * Validates the input data
     */
    private function validateInput({{UseCaseName}}Input $input): void
    {
        if (empty(trim($input->{{inputField1}}))) {
            throw new ValidationException('{{InputField1}} is required');
        }

        if (empty(trim($input->{{inputField2}}))) {
            throw new ValidationException('{{InputField2}} is required');
        }

        // Add more validation rules here
    }

    /**
     * Checks business rules before creating/updating entity
     */
    private function checkBusinessRules({{UseCaseName}}Input $input): void
    {
        // Example: Check if entity already exists
        // $existing = $this->{{repositoryName}}->findBy{{InputField1}}($input->{{inputField1}});
        // if ($existing !== null) {
        //     throw new ConflictException('{{EntityName}} with this {{inputField1}} already exists');
        // }

        // Add more business rule checks here
    }

    /**
     * Creates or retrieves the domain entity
     */
    private function createOrRetrieve{{EntityName}}({{UseCaseName}}Input $input): {{EntityName}}
    {
        // Example: Create new entity
        ${{entityName}} = new {{EntityName}}(
            {{IdType}}::generate(),
            $input->{{inputField1}},
            $input->{{inputField2}}
        );

        // Example: Retrieve existing entity
        // ${{entityName}} = $this->{{repositoryName}}->findById($input->id);
        // if (${{entityName}} === null) {
        //     throw new NotFoundException("{{EntityName}} {$input->id} not found");
        // }

        return ${{entityName}};
    }

    /**
     * Publishes domain events from the entity
     */
    private function publishDomainEvents({{EntityName}} ${{entityName}}): void
    {
        $events = ${{entityName}}->getDomainEvents();
        
        foreach ($events as $event) {
            // Publish event to event bus
            // $this->eventPublisher->publish($event);
            echo "Domain event: " . get_class($event) . PHP_EOL;
        }
        
        ${{entityName}}->clearDomainEvents();
    }

    /**
     * Converts domain entity to output DTO
     */
    private function toOutput({{EntityName}} ${{entityName}}): {{UseCaseName}}Output
    {
        return new {{UseCaseName}}Output(
            ${{entityName}}->getId()->getValue(),
            ${{entityName}}->get{{InputField1}}(),
            ${{entityName}}->getCreatedAt()
            // Map more fields as needed
        );
    }
}

// Custom exception classes

final class ValidationException extends \Exception
{
}

final class ConflictException extends \Exception
{
}

final class NotFoundException extends \Exception
{
}
