<?php

declare(strict_types=1);

namespace App\Application\Command;

use App\Domain\Entity\{{EntityName}};
use App\Domain\Repository\{{RepositoryName}};
use App\Domain\ValueObject\{{IdType}};
use App\Domain\Event\DomainEvent;

/**
 * {{CommandName}} command
 * 
 * Represents the intent to {{commandName}}.
 * Commands are immutable and represent user intentions.
 */
final class {{CommandName}}Command
{
    public function __construct(
        public readonly string ${{field1}},
        public readonly string ${{field2}}
        // Add more command fields as needed
    ) {
    }
}

/**
 * Event bus interface
 */
interface EventBus
{
    public function publish(DomainEvent $event): void;
}

/**
 * {{CommandName}} command handler
 * 
 * Executes the {{commandName}} command by coordinating domain entities and repositories.
 */
final class {{CommandName}}CommandHandler
{
    public function __construct(
        private readonly {{RepositoryName}} ${{repositoryName}},
        private readonly EventBus $eventBus
        // Inject additional repositories or domain services here
    ) {
    }

    /**
     * Handles the {{commandName}} command
     * 
     * @param {{CommandName}}Command $command The command to execute
     * @throws ValidationException if command is invalid
     * @throws ConflictException if entity already exists
     * @throws NotFoundException if required entity is not found
     */
    public function handle({{CommandName}}Command $command): void
    {
        // 1. Validate command
        $this->validate($command);

        // 2. Check business rules
        $this->checkBusinessRules($command);

        // 3. Create or retrieve domain entity
        ${{entityName}} = $this->createOrRetrieve{{EntityName}}($command);

        // 4. Execute business logic (in entity)
        // ${{entityName}}->someBusinessMethod();

        // 5. Persist entity
        $this->{{repositoryName}}->save(${{entityName}});

        // 6. Publish domain events
        $this->publishDomainEvents(${{entityName}});
    }

    private function validate({{CommandName}}Command $command): void
    {
        if (empty(trim($command->{{field1}}))) {
            throw new ValidationException('{{Field1}} is required');
        }
        if (empty(trim($command->{{field2}}))) {
            throw new ValidationException('{{Field2}} is required');
        }
    }

    private function checkBusinessRules({{CommandName}}Command $command): void
    {
        // Example: Check if entity already exists
        // $existing = $this->{{repositoryName}}->findBy{{Field1}}($command->{{field1}});
        // if ($existing !== null) {
        //     throw new ConflictException('{{EntityName}} with this {{field1}} already exists');
        // }
    }

    private function createOrRetrieve{{EntityName}}({{CommandName}}Command $command): {{EntityName}}
    {
        // Example: Create new entity
        return new {{EntityName}}(
            {{IdType}}::generate(),
            $command->{{field1}},
            $command->{{field2}}
        );

        // Example: Retrieve existing entity
        // ${{entityName}} = $this->{{repositoryName}}->findById($command->id);
        // if (${{entityName}} === null) {
        //     throw new NotFoundException("{{EntityName}} {$command->id} not found");
        // }
        // return ${{entityName}};
    }

    private function publishDomainEvents({{EntityName}} ${{entityName}}): void
    {
        $events = ${{entityName}}->getDomainEvents();
        foreach ($events as $event) {
            $this->eventBus->publish($event);
        }
        ${{entityName}}->clearDomainEvents();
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
