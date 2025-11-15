/**
 * Value object representing a monetary amount.
 * Validates that the amount is non-negative.
 */
export class Money {
  private constructor(private readonly _amount: number) {
    if (_amount < 0) {
      throw new Error('Money amount cannot be negative');
    }
  }

  static from(amount: number): Money {
    return new Money(amount);
  }

  get amount(): number {
    return this._amount;
  }

  add(other: Money): Money {
    return new Money(this._amount + other._amount);
  }

  subtract(other: Money): Money {
    return new Money(this._amount - other._amount);
  }

  multiply(multiplier: number): Money {
    return new Money(this._amount * multiplier);
  }

  isGreaterThan(other: Money): boolean {
    return this._amount > other._amount;
  }

  isLessThan(other: Money): boolean {
    return this._amount < other._amount;
  }

  equals(other: Money): boolean {
    return this._amount === other._amount;
  }

  toString(): string {
    return this._amount.toFixed(2);
  }
}
