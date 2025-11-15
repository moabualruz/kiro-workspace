<?php

declare(strict_types=1);

namespace App\Domain\Service;

use App\Domain\Entity\{{Entity1}};
use App\Domain\Repository\{{Repository1}};

/**
 * {{ServiceName}} domain service
 * 
 * Encapsulates domain logic that doesn't naturally fit within a single entity.
 * This service is stateless and contains business rules.
 */
class {{ServiceName}}
{
    public function __construct(
        private readonly {{Repository1}} ${{repository1}}
    ) {}

    /**
     * Example domain operation
     * 
     * Performs a domain-specific operation involving business logic.
     */
    public function performOperation({{Entity1}} ${{entity1}}): void
    {
        // Validate business rules
        $this->validateBusinessRules(${{entity1}});

        // Perform domain logic
        // Add your business logic here

        // Persist changes if needed
        $this->{{repository1}}->save(${{entity1}});
    }

    /**
     * Validates business rules
     */
    private function validateBusinessRules({{Entity1}} ${{entity1}}): void
    {
        // Add validation logic here
        if (${{entity1}} === null) {
            throw new \InvalidArgumentException('{{Entity1}} cannot be null');
        }
    }

    // Add more domain operations here
}
