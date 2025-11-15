/**
 * Value object representing a product name.
 * Validates that the name is not blank and within length constraints.
 */
export class ProductName {
  private constructor(private readonly _value: string) {
    if (!_value || _value.trim().length === 0) {
      throw new Error('Product name cannot be blank');
    }
    if (_value.length > 200) {
      throw new Error('Product name cannot exceed 200 characters');
    }
  }

  static from(value: string): ProductName {
    return new ProductName(value);
  }

  get value(): string {
    return this._value;
  }

  equals(other: ProductName): boolean {
    return this._value === other._value;
  }

  toString(): string {
    return this._value;
  }
}
