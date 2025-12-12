import { {{RepositoryName}} } from '../../domain/repositories/{{RepositoryName}}';
import { {{EntityName}} } from '../../domain/entities/{{EntityName}}';
import { {{IdType}} } from '../../domain/value-objects/{{IdType}}';

/**
 * Input DTO for {{UseCaseName}} use case
 */
export interface {{UseCaseName}}Input {
  {{inputField1}}: string;
  {{inputField2}}: string;
  // Add more input fields as needed
}

/**
 * Output DTO for {{UseCaseName}} use case
 */
export interface {{UseCaseName}}Output {
  {{outputField1}}: string;
  {{outputField2}}: string;
  createdAt: Date;
  // Add more output fields as needed
}

/**
 * {{UseCaseName}} use case
 * 
 * Orchestrates the {{useCaseName}} operation by coordinating domain entities and repositories.
 */
export class {{UseCaseName}}UseCase {
  constructor(
    private readonly {{repositoryName}}: {{RepositoryName}}
    // Inject additional repositories or domain services here
  ) {}

  /**
   * Executes the {{useCaseName}} operation
   * 
   * @param input - The input data for the operation
   * @returns The result of the operation
   * @throws ValidationError if input is invalid
   * @throws ConflictError if entity already exists
   * @throws NotFoundError if required entity is not found
   */
  async execute(input: {{UseCaseName}}Input): Promise<{{UseCaseName}}Output> {
    // 1. Validate input (basic validation, domain validation in entity)
    this.validateInput(input);

    // 2. Check business rules (e.g., uniqueness, existence)
    await this.checkBusinessRules(input);

    // 3. Create or retrieve domain entity
    const {{entityName}} = await this.createOrRetrieve{{EntityName}}(input);

    // 4. Execute business logic (in entity)
    // {{entityName}}.someBusinessMethod();

    // 5. Persist entity
    await this.{{repositoryName}}.save({{entityName}});

    // 6. Publish domain events
    await this.publishDomainEvents({{entityName}});

    // 7. Return output DTO
    return this.toOutput({{entityName}});
  }

  /**
   * Validates the input data
   */
  private validateInput(input: {{UseCaseName}}Input): void {
    if (!input.{{inputField1}} || input.{{inputField1}}.trim().length === 0) {
      throw new ValidationError('{{InputField1}} is required');
    }

    if (!input.{{inputField2}} || input.{{inputField2}}.trim().length === 0) {
      throw new ValidationError('{{InputField2}} is required');
    }

    // Add more validation rules here
  }

  /**
   * Checks business rules before creating/updating entity
   */
  private async checkBusinessRules(input: {{UseCaseName}}Input): Promise<void> {
    // Example: Check if entity already exists
    // const existing = await this.{{repositoryName}}.findBy{{InputField1}}(input.{{inputField1}});
    // if (existing) {
    //   throw new ConflictError('{{EntityName}} with this {{inputField1}} already exists');
    // }

    // Add more business rule checks here
  }

  /**
   * Creates or retrieves the domain entity
   */
  private async createOrRetrieve{{EntityName}}(
    input: {{UseCaseName}}Input
  ): Promise<{{EntityName}}> {
    // Example: Create new entity
    const {{entityName}} = new {{EntityName}}(
      {{IdType}}.generate(),
      input.{{inputField1}},
      input.{{inputField2}}
    );

    // Example: Retrieve existing entity
    // const {{entityName}} = await this.{{repositoryName}}.findById(input.id);
    // if (!{{entityName}}) {
    //   throw new NotFoundError(`{{EntityName}} ${input.id} not found`);
    // }

    return {{entityName}};
  }

  /**
   * Publishes domain events from the entity
   */
  private async publishDomainEvents({{entityName}}: {{EntityName}}): Promise<void> {
    const events = {{entityName}}.getDomainEvents();
    
    for (const event of events) {
      // Publish event to event bus
      // await this.eventPublisher.publish(event);
      console.log('Domain event:', event);
    }
    
    {{entityName}}.clearDomainEvents();
  }

  /**
   * Converts domain entity to output DTO
   */
  private toOutput({{entityName}}: {{EntityName}}): {{UseCaseName}}Output {
    return {
      {{outputField1}}: {{entityName}}.id.value,
      {{outputField2}}: {{entityName}}.{{inputField1}},
      createdAt: {{entityName}}.createdAt
      // Map more fields as needed
    };
  }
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
