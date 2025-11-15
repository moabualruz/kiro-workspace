import { {{EntityName}} } from '../entities/{{EntityName}}';
import { {{IdType}} } from '../value-objects/{{IdType}}';

/**
 * {{EntityName}} repository interface
 * 
 * Defines the contract for persisting and retrieving {{EntityName}} entities.
 * This is a port in hexagonal architecture.
 */
export interface {{EntityName}}Repository {
  /**
   * Saves a {{entityName}} (create or update)
   */
  save({{entityName}}: {{EntityName}}): Promise<void>;

  /**
   * Finds a {{entityName}} by ID
   * @returns The {{entityName}} if found, null otherwise
   */
  findById(id: {{IdType}}): Promise<{{EntityName}} | null>;

  /**
   * Finds all {{entityName}}s
   */
  findAll(): Promise<{{EntityName}}[]>;

  /**
   * Deletes a {{entityName}} by ID
   */
  delete(id: {{IdType}}): Promise<void>;

  /**
   * Checks if a {{entityName}} exists by ID
   */
  exists(id: {{IdType}}): Promise<boolean>;

  /**
   * Counts all {{entityName}}s
   */
  count(): Promise<number>;

  // Add custom query methods here
  // Example:
  // findBy{{Property1}}({{property1}}: {{property1Type}}): Promise<{{EntityName}}[]>;
}
