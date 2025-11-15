<?php

declare(strict_types=1);

namespace App\Domain\Event;

use DateTimeImmutable;

/**
 * Base interface for domain events
 */
interface DomainEvent
{
    public function getOccurredAt(): DateTimeImmutable;
    public function getEventType(): string;
}

/**
 * {{EventName}} domain event
 * 
 * Represents that {{eventName}} occurred in the domain.
 * This event is immutable and contains all relevant context.
 */
final class {{EventName}} implements DomainEvent
{
    private const EVENT_TYPE = '{{EventName}}';

    public function __construct(
        private readonly {{property1Type}} ${{property1}},
        private readonly {{property2Type}} ${{property2}},
        private readonly DateTimeImmutable $occurredAt = new DateTimeImmutable()
    ) {}

    public function get{{Property1}}(): {{property1Type}}
    {
        return $this->{{property1}};
    }

    public function get{{Property2}}(): {{property2Type}}
    {
        return $this->{{property2}};
    }

    public function getOccurredAt(): DateTimeImmutable
    {
        return $this->occurredAt;
    }

    public function getEventType(): string
    {
        return self::EVENT_TYPE;
    }
}
