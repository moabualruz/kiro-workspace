package com.example.application.commands;

import com.example.domain.entities.{{EntityName}};
import com.example.domain.repositories.{{RepositoryName}};
import com.example.domain.valueobjects.{{IdType}};
import com.example.domain.events.DomainEvent;
import java.util.Objects;

/**
 * {{CommandName}} command
 * 
 * Represents the intent to {{commandName}}.
 * Commands are immutable and represent user intentions.
 */
public final class {{CommandName}}Command {
    private final String {{field1}};
    private final String {{field2}};
    // Add more command fields as needed

    public {{CommandName}}Command(String {{field1}}, String {{field2}}) {
        this.{{field1}} = Objects.requireNonNull({{field1}}, "{{field1}} cannot be null");
        this.{{field2}} = Objects.requireNonNull({{field2}}, "{{field2}} cannot be null");
    }

    public String get{{Field1}}() {
        return {{field1}};
    }

    public String get{{Field2}}() {
        return {{field2}};
    }
}

/**
 * Event bus interface
 */
public interface EventBus {
    void publish(DomainEvent event);
}

/**
 * {{CommandName}} command handler
 * 
 * Executes the {{commandName}} command by coordinating domain entities and repositories.
 */
public class {{CommandName}}CommandHandler {
    private final {{RepositoryName}} {{repositoryName}};
    private final EventBus eventBus;
    // Inject additional repositories or domain services here

    public {{CommandName}}CommandHandler({{RepositoryName}} {{repositoryName}}, EventBus eventBus) {
        this.{{repositoryName}} = Objects.requireNonNull({{repositoryName}});
        this.eventBus = Objects.requireNonNull(eventBus);
    }

    /**
     * Handles the {{commandName}} command
     * 
     * @param command The command to execute
     * @throws ValidationException if command is invalid
     * @throws ConflictException if entity already exists
     * @throws NotFoundException if required entity is not found
     */
    public void handle({{CommandName}}Command command) {
        // 1. Validate command
        validate(command);

        // 2. Check business rules
        checkBusinessRules(command);

        // 3. Create or retrieve domain entity
        {{EntityName}} {{entityName}} = createOrRetrieve{{EntityName}}(command);

        // 4. Execute business logic (in entity)
        // {{entityName}}.someBusinessMethod();

        // 5. Persist entity
        {{repositoryName}}.save({{entityName}});

        // 6. Publish domain events
        publishDomainEvents({{entityName}});
    }

    private void validate({{CommandName}}Command command) {
        if (command.get{{Field1}}() == null || command.get{{Field1}}().trim().isEmpty()) {
            throw new ValidationException("{{Field1}} is required");
        }
        if (command.get{{Field2}}() == null || command.get{{Field2}}().trim().isEmpty()) {
            throw new ValidationException("{{Field2}} is required");
        }
    }

    private void checkBusinessRules({{CommandName}}Command command) {
        // Example: Check if entity already exists
        // {{EntityName}} existing = {{repositoryName}}.findBy{{Field1}}(command.get{{Field1}}());
        // if (existing != null) {
        //     throw new ConflictException("{{EntityName}} with this {{field1}} already exists");
        // }
    }

    private {{EntityName}} createOrRetrieve{{EntityName}}({{CommandName}}Command command) {
        // Example: Create new entity
        return new {{EntityName}}(
            {{IdType}}.generate(),
            command.get{{Field1}}(),
            command.get{{Field2}}()
        );

        // Example: Retrieve existing entity
        // {{EntityName}} {{entityName}} = {{repositoryName}}.findById(command.getId())
        //     .orElseThrow(() -> new NotFoundException("{{EntityName}} " + command.getId() + " not found"));
        // return {{entityName}};
    }

    private void publishDomainEvents({{EntityName}} {{entityName}}) {
        var events = {{entityName}}.getDomainEvents();
        for (var event : events) {
            eventBus.publish(event);
        }
        {{entityName}}.clearDomainEvents();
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
