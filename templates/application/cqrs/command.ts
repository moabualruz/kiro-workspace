import { {{RepositoryName}} } from '../../domain/repositories/{{RepositoryName}}';
import { {{EntityName}} } from '../../domain/entities/{{EntityName}}';
import { {{IdType}} } from '../../domain/value-objects/{{IdType}}';
import { DomainEvent } from '../../domain/events/DomainEvent';

/**
 * {{CommandName}} command
 * 
 * Represents the intent to {{commandName}}.
 * Commands are immutable and represent user intentions.
 */
export class {{CommandName}}Command {
  constructor(
    public readonly {{field1}}: string,
    public readonly {{field2}}: string
    // Add more command fields as needed
  ) {}
}

/**
 * {{CommandName}} command handler
 * 
 * Executes the {{commandName}} command by coordinating domain entities and repositories.
 */
export class {{CommandName}}CommandHandler {
  constructor(
    private readonly {{repositoryName}}: {{RepositoryName}},
    private readonly eventBus: EventBus
    // Inject additional repositories or domain services here
  ) {}

  /**
   * Handles the {{commandName}} command
   * 
   * @param command - The command to execute
   * @throws ValidationError if command is invalid
   * @throws ConflictError if entity already exists
   * @throws NotFoundError if required entity is not found
   */
  async handle(command: {{CommandName}}Command): Promise<void> {
    // 1. Validate command
    this.validate(command);

    // 2. Check business rules
    await this.checkBusinessRules(command);

    // 3. Create or retrieve domain entity
    const {{entityName}} = await this.createOrRetrieve{{EntityName}}(command);

    // 4. Execute business logic (in entity)
    // {{entityName}}.someBusinessMethod();

    // 5. Persist entity
    await this.{{repositoryName}}.save({{entityName}});

    // 6. Publish domain events
    await this.publishDomainEvents({{entityName}});
  }

  /**
   * Validates the command
   */
  private validate(command: {{CommandName}}Command): void {
    if (!command.{{field1}} || command.{{field1}}.trim().length === 0) {
      throw new ValidationError('{{Field1}} is required');
    }

    if (!command.{{field2}} || command.{{field2}}.trim().length === 0) {
      throw new ValidationError('{{Field2}} is required');
    }

    // Add more validation rules here
  }

  /**
   * Checks business rules before executing command
   */
  private async checkBusinessRules(command: {{CommandName}}Command): Promise<void> {
    // Example: Check if entity already exists
    // const existing = await this.{{repositoryName}}.findBy{{Field1}}(command.{{field1}});
    // if (existing) {
    //   throw new ConflictError('{{EntityName}} with this {{field1}} already exists');
    // }

    // Add more business rule checks here
  }

  /**
   * Creates or retrieves the domain entity
   */
  private async createOrRetrieve{{EntityName}}(
    command: {{CommandName}}Command
  ): Promise<{{EntityName}}> {
    // Example: Create new entity
    const {{entityName}} = new {{EntityName}}(
      {{IdType}}.generate(),
      command.{{field1}},
      command.{{field2}}
    );

    // Example: Retrieve existing entity
    // const {{entityName}} = await this.{{repositoryName}}.findById(command.id);
    // if (!{{entityName}}) {
    //   throw new NotFoundError(`{{EntityName}} ${command.id} not found`);
    // }

    return {{entityName}};
  }

  /**
   * Publishes domain events from the entity
   */
  private async publishDomainEvents({{entityName}}: {{EntityName}}): Promise<void> {
    const events = {{entityName}}.getDomainEvents();
    
    for (const event of events) {
      await this.eventBus.publish(event);
    }
    
    {{entityName}}.clearDomainEvents();
  }
}

// Event Bus interface

export interface EventBus {
  publish(event: DomainEvent): Promise<void>;
}

// Custom error classes

export class ValidationError extends Error {
  constructor(message: string) {
    super(message);
    this.name = 'ValidationError';
  }
}

export class ConflictError extends Error {
  constructor(message: string) {
    super(message);
    this.name = 'ConflictError';
  }
}

export class NotFoundError extends Error {
  constructor(message: string) {
    super(message);
    this.name = 'NotFoundError';
  }
}
