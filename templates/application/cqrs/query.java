package com.example.application.queries;

import com.example.domain.entities.{{EntityName}};
import com.example.domain.repositories.{{RepositoryName}};
import java.time.Instant;
import java.util.Objects;

/**
 * {{QueryName}} query
 * 
 * Represents a request to {{queryName}}.
 * Queries are immutable and represent read operations.
 */
public final class {{QueryName}}Query {
    private final String {{parameter1}};
    // Add more query parameters as needed

    public {{QueryName}}Query(String {{parameter1}}) {
        this.{{parameter1}} = Objects.requireNonNull({{parameter1}}, "{{parameter1}} cannot be null");
    }

    public String get{{Parameter1}}() {
        return {{parameter1}};
    }
}

/**
 * Result DTO for {{QueryName}} query
 */
public final class {{ResultType}} {
    private final String {{field1}};
    private final String {{field2}};
    private final Instant createdAt;
    // Add more result fields as needed

    public {{ResultType}}(String {{field1}}, String {{field2}}, Instant createdAt) {
        this.{{field1}} = {{field1}};
        this.{{field2}} = {{field2}};
        this.createdAt = createdAt;
    }

    public String get{{Field1}}() {
        return {{field1}};
    }

    public String get{{Field2}}() {
        return {{field2}};
    }

    public Instant getCreatedAt() {
        return createdAt;
    }
}

/**
 * {{QueryName}} query handler
 * 
 * Executes the {{queryName}} query by retrieving data from repositories.
 * Queries are read-only and do not modify system state.
 */
public class {{QueryName}}QueryHandler {
    private final {{RepositoryName}} {{repositoryName}};
    // Inject additional repositories or read models here

    public {{QueryName}}QueryHandler({{RepositoryName}} {{repositoryName}}) {
        this.{{repositoryName}} = Objects.requireNonNull({{repositoryName}});
    }

    /**
     * Handles the {{queryName}} query
     * 
     * @param query The query to execute
     * @return The query result
     * @throws NotFoundException if entity is not found
     */
    public {{ResultType}} handle({{QueryName}}Query query) {
        // 1. Validate query parameters
        validate(query);

        // 2. Fetch data from repository or read model
        {{EntityName}} {{entityName}} = fetch{{EntityName}}(query);

        // 3. Map to DTO
        return toDto({{entityName}});
    }

    private void validate({{QueryName}}Query query) {
        if (query.get{{Parameter1}}() == null || query.get{{Parameter1}}().trim().isEmpty()) {
            throw new ValidationException("{{Parameter1}} is required");
        }
    }

    private {{EntityName}} fetch{{EntityName}}({{QueryName}}Query query) {
        // Example: Find by ID
        {{EntityName}} {{entityName}} = {{repositoryName}}.findById(query.get{{Parameter1}}())
            .orElseThrow(() -> new NotFoundException("{{EntityName}} " + query.get{{Parameter1}}() + " not found"));

        // Example: Find by other criteria
        // {{EntityName}} {{entityName}} = {{repositoryName}}.findBy{{Parameter1}}(query.get{{Parameter1}}());

        return {{entityName}};
    }

    private {{ResultType}} toDto({{EntityName}} {{entityName}}) {
        return new {{ResultType}}(
            {{entityName}}.getId().getValue(),
            {{entityName}}.get{{Field2}}(),
            {{entityName}}.getCreatedAt()
            // Map more fields as needed
        );
    }
}

// Custom exception classes

class ValidationException extends RuntimeException {
    public ValidationException(String message) {
        super(message);
    }
}

class NotFoundException extends RuntimeException {
    public NotFoundException(String message) {
        super(message);
    }
}
