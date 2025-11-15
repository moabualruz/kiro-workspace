import { randomUUID } from 'crypto';

/**
 * Value object representing a unique product identifier.
 * Immutable and defined by its value.
 */
export class ProductId {
  private constructor(private readonly _value: string) {
    if (!_value) {
      throw new Error('ProductId cannot be empty');
    }
  }

  static generate(): ProductId {
    return new ProductId(randomUUID());
  }

  static from(value: string): ProductId {
    return new ProductId(value);
  }

  get value(): string {
    return this._value;
  }

  equals(other: ProductId): boolean {
    return this._value === other._value;
  }

  toString(): string {
    return this._value;
  }
}
