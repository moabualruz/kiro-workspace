/**
 * Base interface for domain events
 */
export interface DomainEvent {
  readonly eventType: string;
  readonly occurredAt: Date;
}

/**
 * {{EventName}} domain event
 * 
 * Represents that {{eventName}} occurred in the domain.
 * This event is immutable and contains all relevant context.
 */
export class {{EventName}} implements DomainEvent {
  readonly eventType = '{{EventName}}';

  constructor(
    public readonly {{property1}}: {{property1Type}},
    public readonly {{property2}}: {{property2Type}},
    public readonly occurredAt: Date = new Date()
  ) {}

  /**
   * Serializes the event to JSON
   */
  toJSON(): object {
    return {
      eventType: this.eventType,
      {{property1}}: this.{{property1}},
      {{property2}}: this.{{property2}},
      occurredAt: this.occurredAt.toISOString(),
    };
  }

  /**
   * Deserializes the event from JSON
   */
  static fromJSON(data: any): {{EventName}} {
    return new {{EventName}}(
      data.{{property1}},
      data.{{property2}},
      new Date(data.occurredAt)
    );
  }
}
