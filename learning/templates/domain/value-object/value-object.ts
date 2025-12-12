/**
 * {{ValueObjectName}} value object
 * 
 * Immutable value object representing {{valueObjectName}}.
 * Equality is based on value, not identity.
 */
export class {{ValueObjectName}} {
  private readonly _{{property1}}: {{property1Type}};

  constructor({{property1}}: {{property1Type}}) {
    this._{{property1}} = {{property1}};
    this.validate();
  }

  /**
   * Validates the value object's invariants
   */
  private validate(): void {
    if (!this._{{property1}} || this._{{property1}}.trim().length === 0) {
      throw new Error('{{Property1}} cannot be empty');
    }
    // Add more validation rules here
  }

  /**
   * Gets the value
   */
  get {{property1}}(): {{property1Type}} {
    return this._{{property1}};
  }

  /**
   * Example method that returns a new instance with modified value
   */
  with{{Property1}}(new{{Property1}}: {{property1Type}}): {{ValueObjectName}} {
    return new {{ValueObjectName}}(new{{Property1}});
  }

  /**
   * Equality is based on value
   */
  equals(other: {{ValueObjectName}}): boolean {
    return this._{{property1}} === other._{{property1}};
  }

  /**
   * String representation
   */
  toString(): string {
    return this._{{property1}};
  }

  /**
   * Factory method for creating {{ValueObjectName}} from string
   */
  static from(value: string): {{ValueObjectName}} {
    return new {{ValueObjectName}}(value);
  }
}
