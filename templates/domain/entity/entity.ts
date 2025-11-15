import { {{IdType}} } from '../value-objects/{{IdType}}';
import { DomainEvent } from '../events/DomainEvent';

/**
 * {{EntityName}} entity
 * 
 * Represents a {{EntityName}} in the domain with unique identity and business logic.
 */
export class {{EntityName}} {
  private domainEvents: DomainEvent[] = [];

  constructor(
    public readonly id: {{IdType}},
    private _{{property1}}: {{property1Type}},
    private _{{property2}}: {{property2Type}},
    public readonly createdAt: Date = new Date(),
    private _updatedAt: Date = new Date()
  ) {
    this.validate();
  }

  /**
   * Validates the entity's invariants
   */
  private validate(): void {
    if (!this._{{property1}} || this._{{property1}}.trim().length === 0) {
      throw new Error('{{Property1}} cannot be empty');
    }
    // Add more validation rules here
  }

  /**
   * Gets {{property1}}
   */
  get {{property1}}(): {{property1Type}} {
    return this._{{property1}};
  }

  /**
   * Gets {{property2}}
   */
  get {{property2}}(): {{property2Type}} {
    return this._{{property2}};
  }

  /**
   * Gets updated at timestamp
   */
  get updatedAt(): Date {
    return this._updatedAt;
  }

  /**
   * Example business logic method
   * Updates {{property1}} and emits a domain event
   */
  update{{Property1}}(new{{Property1}}: {{property1Type}}): void {
    if (!new{{Property1}} || new{{Property1}}.trim().length === 0) {
      throw new Error('{{Property1}} cannot be empty');
    }

    this._{{property1}} = new{{Property1}};
    this._updatedAt = new Date();

    // Emit domain event
    this.addDomainEvent(
      new {{EntityName}}{{Property1}}Updated(this.id, new{{Property1}}, this._updatedAt)
    );
  }

  /**
   * Example business logic method
   * Updates {{property2}} and emits a domain event
   */
  update{{Property2}}(new{{Property2}}: {{property2Type}}): void {
    this._{{property2}} = new{{Property2}};
    this._updatedAt = new Date();

    // Emit domain event
    this.addDomainEvent(
      new {{EntityName}}{{Property2}}Updated(this.id, new{{Property2}}, this._updatedAt)
    );
  }

  /**
   * Adds a domain event to the entity
   */
  private addDomainEvent(event: DomainEvent): void {
    this.domainEvents.push(event);
  }

  /**
   * Gets all domain events
   */
  getDomainEvents(): DomainEvent[] {
    return [...this.domainEvents];
  }

  /**
   * Clears all domain events
   */
  clearDomainEvents(): void {
    this.domainEvents = [];
  }

  /**
   * Equality is based on identity (ID), not attributes
   */
  equals(other: {{EntityName}}): boolean {
    return this.id.equals(other.id);
  }

  /**
   * String representation of the entity
   */
  toString(): string {
    return `{{EntityName}}(id=${this.id}, {{property1}}=${this._{{property1}}}, {{property2}}=${this._{{property2}}})`;
  }
}

// Domain Events

export class {{EntityName}}{{Property1}}Updated implements DomainEvent {
  readonly eventType = '{{EntityName}}{{Property1}}Updated';

  constructor(
    public readonly {{entityName}}Id: {{IdType}},
    public readonly new{{Property1}}: {{property1Type}},
    public readonly occurredAt: Date
  ) {}
}

export class {{EntityName}}{{Property2}}Updated implements DomainEvent {
  readonly eventType = '{{EntityName}}{{Property2}}Updated';

  constructor(
    public readonly {{entityName}}Id: {{IdType}},
    public readonly new{{Property2}}: {{property2Type}},
    public readonly occurredAt: Date
  ) {}
}
