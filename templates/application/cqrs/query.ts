import { {{RepositoryName}} } from '../../domain/repositories/{{RepositoryName}}';
import { {{EntityName}} } from '../../domain/entities/{{EntityName}}';

/**
 * {{QueryName}} query
 * 
 * Represents a request to {{queryName}}.
 * Queries are immutable and represent read operations.
 */
export class {{QueryName}}Query {
  constructor(
    public readonly {{parameter1}}: string
    // Add more query parameters as needed
  ) {}
}

/**
 * Result DTO for {{QueryName}} query
 */
export interface {{ResultType}} {
  {{field1}}: string;
  {{field2}}: string;
  createdAt: Date;
  // Add more result fields as needed
}

/**
 * {{QueryName}} query handler
 * 
 * Executes the {{queryName}} query by retrieving data from repositories.
 * Queries are read-only and do not modify system state.
 */
export class {{QueryName}}QueryHandler {
  constructor(
    private readonly {{repositoryName}}: {{RepositoryName}}
    // Inject additional repositories or read models here
  ) {}

  /**
   * Handles the {{queryName}} query
   * 
   * @param query - The query to execute
   * @returns The query result
   * @throws NotFoundError if entity is not found
   */
  async handle(query: {{QueryName}}Query): Promise<{{ResultType}}> {
    // 1. Validate query parameters
    this.validate(query);

    // 2. Fetch data from repository or read model
    const {{entityName}} = await this.fetch{{EntityName}}(query);

    // 3. Map to DTO
    return this.toDto({{entityName}});
  }

  /**
   * Validates the query parameters
   */
  private validate(query: {{QueryName}}Query): void {
    if (!query.{{parameter1}} || query.{{parameter1}}.trim().length === 0) {
      throw new ValidationError('{{Parameter1}} is required');
    }

    // Add more validation rules here
  }

  /**
   * Fetches the entity from repository
   */
  private async fetch{{EntityName}}(query: {{QueryName}}Query): Promise<{{EntityName}}> {
    // Example: Find by ID
    const {{entityName}} = await this.{{repositoryName}}.findById(query.{{parameter1}});
    
    if (!{{entityName}}) {
      throw new NotFoundError(`{{EntityName}} ${query.{{parameter1}}} not found`);
    }

    // Example: Find by other criteria
    // const {{entityName}} = await this.{{repositoryName}}.findBy{{Parameter1}}(query.{{parameter1}});

    return {{entityName}};
  }

  /**
   * Maps domain entity to DTO
   */
  private toDto({{entityName}}: {{EntityName}}): {{ResultType}} {
    return {
      {{field1}}: {{entityName}}.id.value,
      {{field2}}: {{entityName}}.{{field2}},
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

export class NotFoundError extends Error {
  constructor(message: string) {
    super(message);
    this.name = 'NotFoundError';
  }
}
