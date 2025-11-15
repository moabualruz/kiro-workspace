package com.example.application.usecases;

import com.example.domain.entities.{{EntityName}};
import com.example.domain.repositories.{{RepositoryName}};
import com.example.domain.valueobjects.{{IdType}};
import java.time.Instant;
import java.util.Objects;

/**
 * Input DTO for {{UseCaseName}} use case
 */
public class {{UseCaseName}}Input {
    private final String {{inputField1}};
    private final String {{inputField2}};
    // Add more input fields as needed

    public {{UseCaseName}}Input(String {{inputField1}}, String {{inputField2}}) {
        this.{{inputField1}} = {{inputField1}};
        this.{{inputField2}} = {{inputField2}};
    }

    public String get{{InputField1}}() {
        return {{inputField1}};
    }

    public String get{{InputField2}}() {
        return {{inputField2}};
    }
}

/**
 * Output DTO for {{UseCaseName}} use case
 */
public class {{UseCaseName}}Output {
    private final String {{outputField1}};
    private final String {{outputField2}};
    private final Instant createdAt;
    // Add more output fields as needed

    public {{UseCaseName}}Output(String {{outputField1}}, String {{outputField2}}, Instant createdAt) {
        this.{{outputField1}} = {{outputField1}};
        this.{{outputField2}} = {{outputField2}};
        this.createdAt = createdAt;
    }

    public String get{{OutputField1}}() {
        return {{outputField1}};
    }

    public String get{{OutputField2}}() {
        return {{outputField2}};
    }

    public Instant getCreatedAt() {
        return createdAt;
    }
}

/**
 * {{UseCaseName}} use case
 * 
 * Orchestrates the {{useCaseName}} operation by coordinating domain entities and repositories.
 */
public class {{UseCaseName}}UseCase {
    private final {{RepositoryName}} {{repositoryName}};
    // Inject additional repositories or domain services here

    public {{UseCaseName}}UseCase({{RepositoryName}} {{repositoryName}}) {
        this.{{repositoryName}} = Objects.requireNonNull({{repositoryName}}, "{{RepositoryName}} cannot be null");
    }

    /**
     * Executes the {{useCaseName}} operation
     * 
     * @param input The input data for the operation
     * @return The result of the operation
     * @throws ValidationException if input is invalid
     * @throws ConflictException if entity already exists
     * @throws NotFoundException if required entity is not found
     */
    public {{UseCaseName}}Output execute({{UseCaseName}}Input input) {
        // 1. Validate input (basic validation, domain validation in entity)
        validateInput(input);

        // 2. Check business rules (e.g., uniqueness, existence)
        checkBusinessRules(input);

        // 3. Create or retrieve domain entity
        {{EntityName}} {{entityName}} = createOrRetrieve{{EntityName}}(input);

        // 4. Execute business logic (in entity)
        // {{entityName}}.someBusinessMethod();

        // 5. Persist entity
        {{repositoryName}}.save({{entityName}});

        // 6. Publish domain events
        publishDomainEvents({{entityName}});

        // 7. Return output DTO
        return toOutput({{entityName}});
    }

    /**
     * Validates the input data
     */
    private void validateInput({{UseCaseName}}Input input) {
        if (input.get{{InputField1}}() == null || input.get{{InputField1}}().trim().isEmpty()) {
            throw new ValidationException("{{InputField1}} is required");
        }

        if (input.get{{InputField2}}() == null || input.get{{InputField2}}().trim().isEmpty()) {
            throw new ValidationException("{{InputField2}} is required");
        }

        // Add more validation rules here
    }

    /**
     * Checks business rules before creating/updating entity
     */
    private void checkBusinessRules({{UseCaseName}}Input input) {
        // Example: Check if entity already exists
        // {{EntityName}} existing = {{repositoryName}}.findBy{{InputField1}}(input.get{{InputField1}}());
        // if (existing != null) {
        //     throw new ConflictException("{{EntityName}} with this {{inputField1}} already exists");
        // }

        // Add more business rule checks here
    }

    /**
     * Creates or retrieves the domain entity
     */
    private {{EntityName}} createOrRetrieve{{EntityName}}({{UseCaseName}}Input input) {
        // Example: Create new entity
        {{EntityName}} {{entityName}} = new {{EntityName}}(
            {{IdType}}.generate(),
            input.get{{InputField1}}(),
            input.get{{InputField2}}()
        );

        // Example: Retrieve existing entity
        // {{EntityName}} {{entityName}} = {{repositoryName}}.findById(input.getId())
        //     .orElseThrow(() -> new NotFoundException("{{EntityName}} " + input.getId() + " not found"));

        return {{entityName}};
    }

    /**
     * Publishes domain events from the entity
     */
    private void publishDomainEvents({{EntityName}} {{entityName}}) {
        var events = {{entityName}}.getDomainEvents();
        
        for (var event : events) {
            // Publish event to event bus
            // eventPublisher.publish(event);
            System.out.println("Domain event: " + event);
        }
        
        {{entityName}}.clearDomainEvents();
    }

    /**
     * Converts domain entity to output DTO
     */
    private {{UseCaseName}}Output toOutput({{EntityName}} {{entityName}}) {
        return new {{UseCaseName}}Output(
            {{entityName}}.getId().getValue(),
            {{entityName}}.get{{InputField1}}(),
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

class ConflictException extends RuntimeException {
    public ConflictException(String message) {
        super(message);
    }
}

class NotFoundException extends RuntimeException {
    public NotFoundException(String message) {
        super(message);
    }
}
