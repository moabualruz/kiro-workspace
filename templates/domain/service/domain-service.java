package com.example.domain.service;

import com.example.domain.entity.{{Entity1}};
import com.example.domain.repository.{{Repository1}};

/**
 * {{ServiceName}} domain service
 * 
 * Encapsulates domain logic that doesn't naturally fit within a single entity.
 * This service is stateless and contains business rules.
 */
public class {{ServiceName}} {
    private final {{Repository1}} {{repository1}};

    /**
     * Creates a new {{ServiceName}}
     */
    public {{ServiceName}}({{Repository1}} {{repository1}}) {
        this.{{repository1}} = {{repository1}};
    }

    /**
     * Example domain operation
     * 
     * Performs a domain-specific operation involving business logic.
     */
    public void performOperation({{Entity1}} {{entity1}}) {
        // Validate business rules
        validateBusinessRules({{entity1}});

        // Perform domain logic
        // Add your business logic here

        // Persist changes if needed
        {{repository1}}.save({{entity1}});
    }

    /**
     * Validates business rules
     */
    private void validateBusinessRules({{Entity1}} {{entity1}}) {
        // Add validation logic here
        if ({{entity1}} == null) {
            throw new IllegalArgumentException("{{Entity1}} cannot be null");
        }
    }

    // Add more domain operations here
}
