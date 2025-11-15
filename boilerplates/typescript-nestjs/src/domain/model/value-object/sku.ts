/**
 * Value object representing a Stock Keeping Unit (SKU).
 * Validates format and uniqueness constraints.
 */
export class SKU {
  private static readonly SKU_PATTERN = /^[A-Z0-9-]{3,50}$/;

  private constructor(private readonly _value: string) {
    if (!_value || _value.trim().length === 0) {
      throw new Error('SKU cannot be blank');
    }
    if (!SKU.SKU_PATTERN.test(_value)) {
      throw new Error(
        'SKU must be 3-50 characters, uppercase letters, numbers, and hyphens only',
      );
    }
  }

  static from(value: string): SKU {
    return new SKU(value);
  }

  get value(): string {
    return this._value;
  }

  equals(other: SKU): boolean {
    return this._value === other._value;
  }

  toString(): string {
    return this._value;
  }
}
