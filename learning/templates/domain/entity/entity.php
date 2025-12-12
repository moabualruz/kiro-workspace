<?php

declare(strict_types=1);

namespace App\Domain\Entity;

use App\Domain\ValueObject\{{IdType}};
use App\Domain\Event\DomainEvent;
use DateTimeImmutable;

/**
 * {{EntityName}} entity
 * 
 * Represents a {{EntityName}} in the domain with unique identity and business logic.
 */
class {{EntityName}}
{
    private array $domainEvents = [];

    public function __construct(
        private readonly {{IdType}} $id,
        private {{property1Type}} ${{property1}},
        private {{property2Type}} ${{property2}},
        private readonly DateTimeImmutable $createdAt = new DateTimeImmutable(),
        private DateTimeImmutable $updatedAt = new DateTimeImmutable()
    ) {
        $this->validate();
    }

    /**
     * Validates the entity's invariants
     */
    private function validate(): void
    {
        if (empty($this->{{property1}})) {
            throw new \InvalidArgumentException('{{Property1}} cannot be empty');
        }
        // Add more validation rules here
    }

    /**
     * Gets the entity ID
     */
    public function getId(): {{IdType}}
    {
        return $this->id;
    }

    /**
     * Gets {{property1}}
     */
    public function get{{Property1}}(): {{property1Type}}
    {
        return $this->{{property1}};
    }

    /**
     * Gets {{property2}}
     */
    public function get{{Property2}}(): {{property2Type}}
    {
        return $this->{{property2}};
    }

    /**
     * Gets created at timestamp
     */
    public function getCreatedAt(): DateTimeImmutable
    {
        return $this->createdAt;
    }

    /**
     * Gets updated at timestamp
     */
    public function getUpdatedAt(): DateTimeImmutable
    {
        return $this->updatedAt;
    }

    /**
     * Example business logic method
     * Updates {{property1}} and emits a domain event
     */
    public function update{{Property1}}({{property1Type}} $new{{Property1}}): void
    {
        if (empty($new{{Property1}})) {
            throw new \InvalidArgumentException('{{Property1}} cannot be empty');
        }

        $this->{{property1}} = $new{{Property1}};
        $this->updatedAt = new DateTimeImmutable();

        // Emit domain event
        $this->addDomainEvent(new {{EntityName}}{{Property1}}Updated(
            $this->id,
            $new{{Property1}},
            $this->updatedAt
        ));
    }

    /**
     * Example business logic method
     * Updates {{property2}} and emits a domain event
     */
    public function update{{Property2}}({{property2Type}} $new{{Property2}}): void
    {
        $this->{{property2}} = $new{{Property2}};
        $this->updatedAt = new DateTimeImmutable();

        // Emit domain event
        $this->addDomainEvent(new {{EntityName}}{{Property2}}Updated(
            $this->id,
            $new{{Property2}},
            $this->updatedAt
        ));
    }

    /**
     * Adds a domain event to the entity
     */
    private function addDomainEvent(DomainEvent $event): void
    {
        $this->domainEvents[] = $event;
    }

    /**
     * Gets all domain events
     * 
     * @return DomainEvent[]
     */
    public function getDomainEvents(): array
    {
        return $this->domainEvents;
    }

    /**
     * Clears all domain events
     */
    public function clearDomainEvents(): void
    {
        $this->domainEvents = [];
    }

    /**
     * Equality is based on identity (ID), not attributes
     */
    public function equals({{EntityName}} $other): bool
    {
        return $this->id->equals($other->id);
    }

    public function __toString(): string
    {
        return sprintf(
            '{{EntityName}}(id=%s, {{property1}}=%s, {{property2}}=%s)',
            $this->id,
            $this->{{property1}},
            $this->{{property2}}
        );
    }
}

// Domain Events
class {{EntityName}}{{Property1}}Updated implements DomainEvent
{
    public function __construct(
        public readonly {{IdType}} ${{entityName}}Id,
        public readonly {{property1Type}} $new{{Property1}},
        public readonly DateTimeImmutable $occurredAt
    ) {}
}

class {{EntityName}}{{Property2}}Updated implements DomainEvent
{
    public function __construct(
        public readonly {{IdType}} ${{entityName}}Id,
        public readonly {{property2Type}} $new{{Property2}},
        public readonly DateTimeImmutable $occurredAt
    ) {}
}
