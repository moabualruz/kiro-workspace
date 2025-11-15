# Value Object Templates

## Overview

Value Objects are immutable domain objects that are defined by their attributes rather than a unique identity. Two value objects with the same attributes are considered equal, regardless of whether they are the same instance.

## Value Object Pattern

A value object in Domain-Driven Design (DDD) has the following characteristics:

- **Immutability**: Once created, a value object cannot be modified
- **Equality by Value**: Two value objects are equal if all their attributes are equal
- **No Identity**: Value objects don't have a unique identifier
- **Self-Validation**: Value objects validate themselves in their constructor
- **Side-Effect Free**: Methods on value objects don't modify state, they return new instances

## Template Structure

Each value object template includes:

1. **Immutable Properties**: All properties are read-only after construction
2. **Validation in Constructor**: Enforce invariants when creating the object
3. **Equality by Value**: Compare objects by their attributes, not identity
4. **No Setters**: No methods that modify the object's state
5. **Factory Methods**: Optional static methods for creating instances
6. **Value Methods**: Methods that return new instances with modified values

## Available Templates

- `value-object.kt` - Kotlin value object template
- `value-object.php` - PHP value object template
- `value-object.rs` - Rust value object template
- `value-object.go` - Go value object template
- `value-object.ts` - TypeScript value object template
- `value-object.py` - Python value object template
- `value-object.java` - Java value object template
- `value-object.dart` - Dart value object template

## Placeholders

Each template uses the following placeholders that should be replaced:

- `{{ValueObjectName}}` - The name of the value object (e.g., `Email`, `Money`, `Address`)
- `{{valueObjectName}}` - Camel case version (e.g., `email`, `money`, `address`)
- `{{value_object_name}}` - Snake case version (e.g., `email`, `money`, `address`)
- `{{Property1}}`, `{{Property2}}`, etc. - Properties of the value object
- `{{property1}}`, `{{property2}}`, etc. - Camel case property names
- `{{property1Type}}`, `{{property2Type}}`, etc. - Types of properties

## Usage Instructions

### 1. Choose the Template

Select the template for your target language:

```bash
# For TypeScript
cp templates/domain/value-object/value-object.ts src/domain/value-objects/email.ts

# For Python
cp templates/domain/value-object/value-object.py src/domain/value_objects/email.py

# For Kotlin
cp templates/domain/value-object/value-object.kt src/main/kotlin/domain/valueobjects/Email.kt
```

### 2. Replace Placeholders

Replace all placeholders with your specific value object details:

**Example for an Email value object:**

- `{{ValueObjectName}}` → `Email`
- `{{valueObjectName}}` → `email`
- `{{Property1}}` → `value`
- `{{property1}}` → `value`
- `{{property1Type}}` → `string`

### 3. Implement Validation

Add your specific validation rules in the constructor:

```typescript
// Example: Email validation
class Email {
  constructor(private readonly value: string) {
    if (!value || value.trim().length === 0) {
      throw new Error('Email cannot be empty');
    }
    if (!this.isValidEmail(value)) {
      throw new Error('Invalid email format');
    }
  }

  private isValidEmail(email: string): boolean {
    const emailRegex = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
    return emailRegex.test(email);
  }
}
```

### 4. Add Value Methods

Implement methods that return new instances:

```typescript
// Example: Money value object with arithmetic operations
class Money {
  constructor(
    private readonly amount: number,
    private readonly currency: string
  ) {
    if (amount < 0) {
      throw new Error('Amount cannot be negative');
    }
  }

  add(other: Money): Money {
    if (this.currency !== other.currency) {
      throw new Error('Cannot add money with different currencies');
    }
    return new Money(this.amount + other.amount, this.currency);
  }

  multiply(factor: number): Money {
    return new Money(this.amount * factor, this.currency);
  }
}
```

## Best Practices

### 1. Make Value Objects Immutable

Value objects should never change after creation:

```typescript
// ✅ Good: Immutable value object
class Email {
  constructor(private readonly value: string) {
    this.validate(value);
  }
  
  getValue(): string {
    return this.value;
  }
}

// ❌ Bad: Mutable value object
class Email {
  constructor(public value: string) {}
  
  setValue(newValue: string) {
    this.value = newValue; // Violates immutability!
  }
}
```

### 2. Validate in Constructor

Ensure value objects are always in a valid state:

```typescript
// ✅ Good: Validation in constructor
class Age {
  constructor(private readonly value: number) {
    if (value < 0 || value > 150) {
      throw new Error('Age must be between 0 and 150');
    }
  }
}

// ❌ Bad: No validation
class Age {
  constructor(private readonly value: number) {}
  // Any value is accepted, even invalid ones
}
```

### 3. Implement Equality by Value

Compare value objects by their attributes:

```typescript
// ✅ Good: Equality by value
class Email {
  equals(other: Email): boolean {
    return this.value === other.value;
  }
}

// ❌ Bad: Equality by reference
class Email {
  // Using default equality (===) compares object references
}
```

### 4. Use Value Objects Instead of Primitives

Replace primitive obsession with value objects:

```typescript
// ✅ Good: Using value objects
class User {
  constructor(
    public readonly id: UserId,
    public readonly email: Email,
    public readonly age: Age
  ) {}
}

// ❌ Bad: Primitive obsession
class User {
  constructor(
    public readonly id: string,
    public readonly email: string,
    public readonly age: number
  ) {}
}
```

### 5. Return New Instances

Methods should return new instances, not modify existing ones:

```typescript
// ✅ Good: Returns new instance
class Money {
  add(other: Money): Money {
    return new Money(this.amount + other.amount, this.currency);
  }
}

// ❌ Bad: Modifies existing instance
class Money {
  add(other: Money): void {
    this.amount += other.amount; // Violates immutability!
  }
}
```

## Examples

### Simple Value Object

```typescript
// Email value object
class Email {
  constructor(private readonly value: string) {
    if (!value || value.trim().length === 0) {
      throw new Error('Email cannot be empty');
    }
    if (!this.isValidEmail(value)) {
      throw new Error('Invalid email format');
    }
  }

  getValue(): string {
    return this.value;
  }

  private isValidEmail(email: string): boolean {
    const emailRegex = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
    return emailRegex.test(email);
  }

  equals(other: Email): boolean {
    return this.value === other.value;
  }

  toString(): string {
    return this.value;
  }
}
```

### Complex Value Object

```typescript
// Address value object with multiple properties
class Address {
  constructor(
    private readonly street: string,
    private readonly city: string,
    private readonly state: string,
    private readonly zipCode: string,
    private readonly country: string
  ) {
    this.validate();
  }

  private validate(): void {
    if (!this.street || this.street.trim().length === 0) {
      throw new Error('Street is required');
    }
    if (!this.city || this.city.trim().length === 0) {
      throw new Error('City is required');
    }
    if (!this.zipCode || !/^\d{5}(-\d{4})?$/.test(this.zipCode)) {
      throw new Error('Invalid ZIP code format');
    }
  }

  getStreet(): string {
    return this.street;
  }

  getCity(): string {
    return this.city;
  }

  getState(): string {
    return this.state;
  }

  getZipCode(): string {
    return this.zipCode;
  }

  getCountry(): string {
    return this.country;
  }

  withStreet(newStreet: string): Address {
    return new Address(newStreet, this.city, this.state, this.zipCode, this.country);
  }

  equals(other: Address): boolean {
    return (
      this.street === other.street &&
      this.city === other.city &&
      this.state === other.state &&
      this.zipCode === other.zipCode &&
      this.country === other.country
    );
  }

  toString(): string {
    return `${this.street}, ${this.city}, ${this.state} ${this.zipCode}, ${this.country}`;
  }
}
```

### Value Object with Operations

```typescript
// Money value object with arithmetic operations
class Money {
  constructor(
    private readonly amount: number,
    private readonly currency: string
  ) {
    if (amount < 0) {
      throw new Error('Amount cannot be negative');
    }
    if (!currency || currency.length !== 3) {
      throw new Error('Currency must be a 3-letter code');
    }
  }

  static zero(currency: string): Money {
    return new Money(0, currency);
  }

  getAmount(): number {
    return this.amount;
  }

  getCurrency(): string {
    return this.currency;
  }

  add(other: Money): Money {
    this.ensureSameCurrency(other);
    return new Money(this.amount + other.amount, this.currency);
  }

  subtract(other: Money): Money {
    this.ensureSameCurrency(other);
    return new Money(this.amount - other.amount, this.currency);
  }

  multiply(factor: number): Money {
    return new Money(this.amount * factor, this.currency);
  }

  divide(divisor: number): Money {
    if (divisor === 0) {
      throw new Error('Cannot divide by zero');
    }
    return new Money(this.amount / divisor, this.currency);
  }

  isGreaterThan(other: Money): boolean {
    this.ensureSameCurrency(other);
    return this.amount > other.amount;
  }

  private ensureSameCurrency(other: Money): void {
    if (this.currency !== other.currency) {
      throw new Error(`Cannot operate on different currencies: ${this.currency} and ${other.currency}`);
    }
  }

  equals(other: Money): boolean {
    return this.amount === other.amount && this.currency === other.currency;
  }

  toString(): string {
    return `${this.amount.toFixed(2)} ${this.currency}`;
  }
}
```

## Integration with Hexagonal Architecture

Value objects belong in the **Domain Layer** and should:

- Have no dependencies on infrastructure
- Have no dependencies on application layer
- Be used by entities and other domain objects
- Be used in domain services
- Be used as method parameters and return types

```
Domain Layer (Value Objects live here)
    ↑
    | Used by
    |
Entities, Aggregates, Domain Services
```

## Common Mistakes

### 1. Mutable Value Objects

❌ **Bad**: Value object with setters

```typescript
class Email {
  constructor(public value: string) {}
  
  setValue(newValue: string) {
    this.value = newValue; // Violates immutability!
  }
}
```

✅ **Good**: Immutable value object

```typescript
class Email {
  constructor(private readonly value: string) {
    this.validate(value);
  }
  
  getValue(): string {
    return this.value;
  }
}
```

### 2. No Validation

❌ **Bad**: No validation in constructor

```typescript
class Email {
  constructor(private readonly value: string) {}
}

// Can create invalid emails
const email = new Email('not-an-email');
```

✅ **Good**: Validation in constructor

```typescript
class Email {
  constructor(private readonly value: string) {
    if (!this.isValidEmail(value)) {
      throw new Error('Invalid email format');
    }
  }
}
```

### 3. Identity Instead of Value Equality

❌ **Bad**: Using reference equality

```typescript
const email1 = new Email('test@example.com');
const email2 = new Email('test@example.com');

console.log(email1 === email2); // false (different objects)
```

✅ **Good**: Implementing value equality

```typescript
class Email {
  equals(other: Email): boolean {
    return this.value === other.value;
  }
}

const email1 = new Email('test@example.com');
const email2 = new Email('test@example.com');

console.log(email1.equals(email2)); // true (same value)
```

## When to Use Value Objects

Use value objects when:

- ✅ The concept is defined by its attributes, not identity
- ✅ You need to enforce validation rules
- ✅ You want to encapsulate related attributes
- ✅ You need immutability
- ✅ You want to avoid primitive obsession

Don't use value objects when:

- ❌ The object needs a unique identity
- ❌ The object needs to change over time while maintaining identity
- ❌ The object represents a lifecycle or process

## Further Reading

- [Domain-Driven Design by Eric Evans](https://www.domainlanguage.com/ddd/)
- [Implementing Domain-Driven Design by Vaughn Vernon](https://vaughnvernon.com/)
- [Value Objects Explained](https://martinfowler.com/bliki/ValueObject.html)
- [Hexagonal Architecture](../../best-practices/architecture/hexagonal-architecture.md)
- [DDD Tactical Patterns](../../best-practices/architecture/ddd-tactical-patterns.md)
