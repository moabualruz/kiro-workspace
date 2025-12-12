import { {{Entity1}} } from '../entities/{{Entity1}}';
import { {{Repository1}} } from '../repositories/{{Repository1}}';

/**
 * {{ServiceName}} domain service
 * 
 * Encapsulates domain logic that doesn't naturally fit within a single entity.
 * This service is stateless and contains business rules.
 */
export class {{ServiceName}} {
  constructor(private readonly {{repository1}}: {{Repository1}}) {}

  /**
   * Example domain operation
   * 
   * Performs a domain-specific operation involving business logic.
   */
  async performOperation({{entity1}}: {{Entity1}}): Promise<void> {
    // Validate business rules
    this.validateBusinessRules({{entity1}});

    // Perform domain logic
    // Add your business logic here

    // Persist changes if needed
    await this.{{repository1}}.save({{entity1}});
  }

  /**
   * Validates business rules
   */
  private validateBusinessRules({{entity1}}: {{Entity1}}): void {
    // Add validation logic here
    if (!{{entity1}}) {
      throw new Error('{{Entity1}} cannot be null');
    }
  }

  // Add more domain operations here
}
