# Domain-Driven Design Tactical Patterns Best Practices

## Overview

Domain-Driven Design (DDD) tactical patterns are the building blocks for implementing rich domain models within bounded contexts. These patterns help create maintainable, expressive code that closely reflects business logic and rules. Tactical patterns are applied after strategic DDD has identified bounded contexts.

## Core Tactical Patterns

### Pattern Hierarchy

```
Domain Model
├── Entities (with identity)
├── Value Objects (without identity)
├── Aggregates (consistency boundaries)
│   └── Aggregate Root (entry point)
├── Domain Services (stateless operations)
├── Domain Events (something happened)
├── Repositories (persistence abstraction)
├── Factories (complex object creation)
└── Specifications (business rules as objects)
```

## 1. Entities

### Definition

**An entity is an object with a unique identity that persists over time.** The identity remains constant even as attributes change.

### Characteristics

- ✅ Has unique identifier
- ✅ Identity persists across time
- ✅ Attributes can change
- ✅ Equality based on identity, not attributes
- ✅ Contains business logic
- ✅ Mutable (but controlled)

### When to Use

Use entities when:

- Object has a lifecycle
- Identity matters more than attributes
- Object needs to be tracked over time
- Different instances with same attributes are distinct

**Examples**: Customer, Order, Product, Account, User

### Implementation Examples

#### TypeScript

```typescript
class Customer {
  private constructor(
    private readonly id: CustomerId,
    private email: Email,
    private name: string,
    private registeredAt: Date
  ) {}
  
  // Factory method
  static create(email: Email, name: string): Customer {
    return new Customer(
      CustomerId.generate(),
      email,
      name,
      new Date()
    );
  }
  
  // Business logic
  changeName(newName: string): void {
    if (!newName || newName.trim().length === 0) {
      throw new InvalidNameError('Name cannot be empty');
    }
    this.name = newName;
  }
  
  changeEmail(newEmail: Email): void {
    // Business rule: email must be verified before change
    this.email = newEmail;
  }
  
  // Identity-based equality
  equals(other: Customer): boolean {
    return this.id.equals(other.id);
  }
  
  // Getters
  getId(): CustomerId { return this.id; }
  getEmail(): Email { return this.email; }
  getName(): string { return this.name; }
}
```

#### Kotlin

```kotlin
data class Customer private constructor(
    val id: CustomerId,
    val email: Email,
    val name: String,
    val registeredAt: Instant
) {
    companion object {
        fun create(email: Email, name: String): Customer {
            return Customer(
                id = CustomerId.generate(),
                email = email,
                name = name,
                registeredAt = Instant.now()
            )
        }
    }
    
    fun changeName(newName: String): Customer {
        require(newName.isNotBlank()) { "Name cannot be empty" }
        return copy(name = newName)
    }
    
    fun changeEmail(newEmail: Email): Customer {
        return copy(email = newEmail)
    }
    
    // Identity-based equality (override data class default)
    override fun equals(other: Any?): Boolean {
        if (this === other) return true
        if (other !is Customer) return false
        return id == other.id
    }
    
    override fun hashCode(): Int = id.hashCode()
}
```

#### Python

```python
from dataclasses import dataclass
from datetime import datetime
from typing import Final

@dataclass(frozen=False)
class Customer:
    id: Final[CustomerId]
    email: Email
    name: str
    registered_at: Final[datetime]
    
    @staticmethod
    def create(email: Email, name: str) -> 'Customer':
        return Customer(
            id=CustomerId.generate(),
            email=email,
            name=name,
            registered_at=datetime.now()
        )
    
    def change_name(self, new_name: str) -> None:
        if not new_name or not new_name.strip():
            raise ValueError("Name cannot be empty")
        self.name = new_name
    
    def change_email(self, new_email: Email) -> None:
        self.email = new_email
    
    def __eq__(self, other: object) -> bool:
        if not isinstance(other, Customer):
            return False
        return self.id == other.id
    
    def __hash__(self) -> int:
        return hash(self.id)
```

#### Rust

```rust
use uuid::Uuid;

pub struct Customer {
    id: CustomerId,
    email: Email,
    name: String,
    registered_at: DateTime<Utc>,
}

impl Customer {
    pub fn create(email: Email, name: String) -> Self {
        Self {
            id: CustomerId::generate(),
            email,
            name,
            registered_at: Utc::now(),
        }
    }
    
    pub fn change_name(&mut self, new_name: String) -> Result<(), DomainError> {
        if new_name.trim().is_empty() {
            return Err(DomainError::InvalidName);
        }
        self.name = new_name;
        Ok(())
    }
    
    pub fn change_email(&mut self, new_email: Email) {
        self.email = new_email;
    }
    
    pub fn id(&self) -> &CustomerId {
        &self.id
    }
}

impl PartialEq for Customer {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for Customer {}
```

### Best Practices

1. **Always validate in constructors/factory methods**
2. **Use factory methods instead of public constructors**
3. **Encapsulate business logic within the entity**
4. **Protect invariants through private setters**
5. **Emit domain events for significant state changes**
6. **Use value objects for complex attributes**

## 2. Value Objects

### Definition

**A value object has no identity. It's defined entirely by its attributes.** Two value objects with the same attributes are considered equal.

### Characteristics

- ✅ No unique identifier
- ✅ Immutable
- ✅ Equality based on attributes
- ✅ Can contain business logic
- ✅ Replaceable (create new instead of modify)
- ✅ Side-effect free methods

### When to Use

Use value objects when:

- Identity doesn't matter
- Object is defined by its attributes
- Immutability is desired
- Object represents a measurement, quantity, or description

**Examples**: Money, Address, Email, DateRange, Color, Coordinate

### Implementation Examples

#### TypeScript

```typescript
class Money {
  private constructor(
    private readonly amount: number,
    private readonly currency: Currency
  ) {
    if (amount < 0) {
      throw new InvalidMoneyError('Amount cannot be negative');
    }
  }
  
  static of(amount: number, currency: Currency): Money {
    return new Money(amount, currency);
  }
  
  // Business logic
  add(other: Money): Money {
    if (!this.currency.equals(other.currency)) {
      throw new CurrencyMismatchError();
    }
    return Money.of(this.amount + other.amount, this.currency);
  }
  
  subtract(other: Money): Money {
    if (!this.currency.equals(other.currency)) {
      throw new CurrencyMismatchError();
    }
    return Money.of(this.amount - other.amount, this.currency);
  }
  
  multiply(factor: number): Money {
    return Money.of(this.amount * factor, this.currency);
  }
  
  isGreaterThan(other: Money): boolean {
    this.assertSameCurrency(other);
    return this.amount > other.amount;
  }
  
  // Value-based equality
  equals(other: Money): boolean {
    return this.amount === other.amount && 
           this.currency.equals(other.currency);
  }
  
  private assertSameCurrency(other: Money): void {
    if (!this.currency.equals(other.currency)) {
      throw new CurrencyMismatchError();
    }
  }
  
  getAmount(): number { return this.amount; }
  getCurrency(): Currency { return this.currency; }
}
```

#### Kotlin

```kotlin
data class Money(
    val amount: BigDecimal,
    val currency: Currency
) {
    init {
        require(amount >= BigDecimal.ZERO) { "Amount cannot be negative" }
    }
    
    operator fun plus(other: Money): Money {
        require(currency == other.currency) { "Currency mismatch" }
        return Money(amount + other.amount, currency)
    }
    
    operator fun minus(other: Money): Money {
        require(currency == other.currency) { "Currency mismatch" }
        return Money(amount - other.amount, currency)
    }
    
    operator fun times(factor: Int): Money {
        return Money(amount * factor.toBigDecimal(), currency)
    }
    
    fun isGreaterThan(other: Money): Boolean {
        require(currency == other.currency) { "Currency mismatch" }
        return amount > other.amount
    }
    
    companion object {
        fun zero(currency: Currency) = Money(BigDecimal.ZERO, currency)
    }
}
```

#### Python

```python
from dataclasses import dataclass
from decimal import Decimal

@dataclass(frozen=True)
class Money:
    amount: Decimal
    currency: Currency
    
    def __post_init__(self):
        if self.amount < 0:
            raise ValueError("Amount cannot be negative")
    
    def add(self, other: 'Money') -> 'Money':
        if self.currency != other.currency:
            raise ValueError("Currency mismatch")
        return Money(self.amount + other.amount, self.currency)
    
    def subtract(self, other: 'Money') -> 'Money':
        if self.currency != other.currency:
            raise ValueError("Currency mismatch")
        return Money(self.amount - other.amount, self.currency)
    
    def multiply(self, factor: Decimal) -> 'Money':
        return Money(self.amount * factor, self.currency)
    
    def is_greater_than(self, other: 'Money') -> bool:
        if self.currency != other.currency:
            raise ValueError("Currency mismatch")
        return self.amount > other.amount
    
    @staticmethod
    def zero(currency: Currency) -> 'Money':
        return Money(Decimal('0'), currency)
```

#### Rust

```rust
use std::ops::{Add, Sub, Mul};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Money {
    amount: i64, // Store as cents to avoid floating point issues
    currency: Currency,
}

impl Money {
    pub fn new(amount: i64, currency: Currency) -> Result<Self, DomainError> {
        if amount < 0 {
            return Err(DomainError::NegativeAmount);
        }
        Ok(Self { amount, currency })
    }
    
    pub fn zero(currency: Currency) -> Self {
        Self { amount: 0, currency }
    }
    
    pub fn is_greater_than(&self, other: &Money) -> Result<bool, DomainError> {
        self.assert_same_currency(other)?;
        Ok(self.amount > other.amount)
    }
    
    fn assert_same_currency(&self, other: &Money) -> Result<(), DomainError> {
        if self.currency != other.currency {
            return Err(DomainError::CurrencyMismatch);
        }
        Ok(())
    }
}

impl Add for Money {
    type Output = Result<Money, DomainError>;
    
    fn add(self, other: Money) -> Self::Output {
        self.assert_same_currency(&other)?;
        Money::new(self.amount + other.amount, self.currency)
    }
}
```

### Best Practices

1. **Make value objects immutable**
2. **Validate in constructor**
3. **Implement value-based equality**
4. **Provide meaningful operations**
5. **Use value objects to encapsulate validation logic**
6. **Prefer value objects over primitive types**

## 3. Aggregates

### Definition

**An aggregate is a cluster of entities and value objects that form a consistency boundary.** One entity is the aggregate root, which is the only entry point for external access.

### Characteristics

- ✅ Defines transactional boundary
- ✅ Has one aggregate root (entity)
- ✅ Root controls access to children
- ✅ Enforces invariants
- ✅ Loaded and saved as a unit
- ✅ References other aggregates by ID only

### When to Use

Use aggregates to:

- Define consistency boundaries
- Enforce business invariants
- Control access to related entities
- Manage transactional scope

### Aggregate Design Rules

1. **Reference other aggregates by ID only**
2. **Keep aggregates small**
3. **One transaction = one aggregate**
4. **Aggregate root enforces all invariants**
5. **External objects can only hold references to the root**

### Implementation Examples

#### TypeScript - Order Aggregate

```typescript
class Order {
  private constructor(
    private readonly id: OrderId,
    private customerId: CustomerId, // Reference by ID
    private items: OrderItem[], // Children
    private status: OrderStatus,
    private total: Money
  ) {}
  
  static create(customerId: CustomerId): Order {
    return new Order(
      OrderId.generate(),
      customerId,
      [],
      OrderStatus.DRAFT,
      Money.zero(Currency.USD)
    );
  }
  
  // Aggregate root controls access to children
  addItem(product: Product, quantity: number): void {
    // Business rule: can't modify completed orders
    if (this.status === OrderStatus.COMPLETED) {
      throw new OrderAlreadyCompletedError();
    }
    
    // Business rule: quantity must be positive
    if (quantity <= 0) {
      throw new InvalidQuantityError();
    }
    
    const item = OrderItem.create(product.getId(), quantity, product.getPrice());
    this.items.push(item);
    this.recalculateTotal();
  }
  
  removeItem(itemId: OrderItemId): void {
    if (this.status === OrderStatus.COMPLETED) {
      throw new OrderAlreadyCompletedError();
    }
    
    this.items = this.items.filter(item => !item.getId().equals(itemId));
    this.recalculateTotal();
  }
  
  complete(): void {
    // Business rule: order must have items
    if (this.items.length === 0) {
      throw new EmptyOrderError();
    }
    
    this.status = OrderStatus.COMPLETED;
  }
  
  private recalculateTotal(): void {
    this.total = this.items.reduce(
      (sum, item) => sum.add(item.getSubtotal()),
      Money.zero(Currency.USD)
    );
  }
  
  // Getters
  getId(): OrderId { return this.id; }
  getItems(): readonly OrderItem[] { return this.items; }
  getTotal(): Money { return this.total; }
  getStatus(): OrderStatus { return this.status; }
}

// Child entity (not accessible outside aggregate)
class OrderItem {
  private constructor(
    private readonly id: OrderItemId,
    private readonly productId: ProductId, // Reference by ID
    private quantity: number,
    private unitPrice: Money
  ) {}
  
  static create(productId: ProductId, quantity: number, unitPrice: Money): OrderItem {
    return new OrderItem(
      OrderItemId.generate(),
      productId,
      quantity,
      unitPrice
    );
  }
  
  getSubtotal(): Money {
    return this.unitPrice.multiply(this.quantity);
  }
  
  getId(): OrderItemId { return this.id; }
}
```

#### Kotlin - Order Aggregate

```kotlin
class Order private constructor(
    val id: OrderId,
    val customerId: CustomerId,
    private val _items: MutableList<OrderItem>,
    var status: OrderStatus,
    private var total: Money
) {
    val items: List<OrderItem> get() = _items.toList()
    
    companion object {
        fun create(customerId: CustomerId): Order {
            return Order(
                id = OrderId.generate(),
                customerId = customerId,
                _items = mutableListOf(),
                status = OrderStatus.DRAFT,
                total = Money.zero(Currency.USD)
            )
        }
    }
    
    fun addItem(product: Product, quantity: Int) {
        require(status != OrderStatus.COMPLETED) { 
            "Cannot modify completed order" 
        }
        require(quantity > 0) { "Quantity must be positive" }
        
        val item = OrderItem.create(product.id, quantity, product.price)
        _items.add(item)
        recalculateTotal()
    }
    
    fun removeItem(itemId: OrderItemId) {
        require(status != OrderStatus.COMPLETED) { 
            "Cannot modify completed order" 
        }
        
        _items.removeIf { it.id == itemId }
        recalculateTotal()
    }
    
    fun complete() {
        require(_items.isNotEmpty()) { "Order must have items" }
        status = OrderStatus.COMPLETED
    }
    
    private fun recalculateTotal() {
        total = _items.fold(Money.zero(Currency.USD)) { sum, item ->
            sum + item.subtotal
        }
    }
}

data class OrderItem private constructor(
    val id: OrderItemId,
    val productId: ProductId,
    val quantity: Int,
    val unitPrice: Money
) {
    val subtotal: Money get() = unitPrice * quantity
    
    companion object {
        fun create(productId: ProductId, quantity: Int, unitPrice: Money): OrderItem {
            return OrderItem(
                id = OrderItemId.generate(),
                productId = productId,
                quantity = quantity,
                unitPrice = unitPrice
            )
        }
    }
}
```

### Aggregate Size Guidelines

**Keep aggregates small:**

❌ **Too Large**:

```
Order Aggregate:
├── Order (root)
├── OrderItems
├── Customer (full entity)
├── Products (full entities)
├── Shipping Address
├── Billing Address
├── Payment Details
└── Invoices
```

✅ **Right Size**:

```
Order Aggregate:
├── Order (root)
├── OrderItems
└── CustomerId (reference)

Customer Aggregate:
├── Customer (root)
├── Addresses
└── Payment Methods
```

### Best Practices

1. **Design small aggregates**
2. **Reference other aggregates by ID**
3. **One aggregate per transaction**
4. **Aggregate root enforces invariants**
5. **Use domain events for cross-aggregate communication**
6. **Load entire aggregate or none**

## 4. Domain Services

### Definition

**A domain service encapsulates domain logic that doesn't naturally fit within an entity or value object.** Domain services are stateless and operate on domain objects.

### Characteristics

- ✅ Stateless
- ✅ Contains domain logic
- ✅ Operates on multiple entities/aggregates
- ✅ Named after domain concepts
- ✅ Part of the domain layer

### When to Use

Use domain services when:

- Operation involves multiple aggregates
- Logic doesn't belong to any single entity
- Operation is a significant domain concept
- Calculation requires external data

**Examples**: PricingService, TransferService, ValidationService

### Implementation Examples

#### TypeScript

```typescript
class MoneyTransferService {
  transfer(
    from: BankAccount,
    to: BankAccount,
    amount: Money
  ): TransferResult {
    // Business rule: accounts must be active
    if (!from.isActive() || !to.isActive()) {
      throw new InactiveAccountError();
    }
    
    // Business rule: sufficient funds
    if (from.getBalance().isLessThan(amount)) {
      throw new InsufficientFundsError();
    }
    
    // Perform transfer
    from.withdraw(amount);
    to.deposit(amount);
    
    return TransferResult.success(
      TransferId.generate(),
      amount
    );
  }
}
```

#### Kotlin

```kotlin
class PricingService(
    private val taxCalculator: TaxCalculator
) {
    fun calculateOrderTotal(order: Order, customer: Customer): Money {
        val subtotal = order.items.fold(Money.zero(Currency.USD)) { sum, item ->
            sum + item.subtotal
        }
        
        // Apply customer discount
        val discount = calculateDiscount(customer, subtotal)
        val discounted = subtotal - discount
        
        // Calculate tax
        val tax = taxCalculator.calculate(discounted, customer.address)
        
        return discounted + tax
    }
    
    private fun calculateDiscount(customer: Customer, amount: Money): Money {
        return when (customer.tier) {
            CustomerTier.GOLD -> amount * 0.1
            CustomerTier.SILVER -> amount * 0.05
            else -> Money.zero(amount.currency)
        }
    }
}
```

### Best Practices

1. **Keep domain services stateless**
2. **Name after domain concepts**
3. **Don't overuse - prefer rich entities**
4. **Inject dependencies (repositories, other services)**
5. **Return domain objects, not primitives**

## 5. Domain Events

### Definition

**A domain event represents something significant that happened in the domain.** Events are immutable facts about the past.

### Characteristics

- ✅ Immutable
- ✅ Named in past tense
- ✅ Contains relevant data
- ✅ Timestamp included
- ✅ Represents business significance

### When to Use

Use domain events when:

- Something significant happens in the domain
- Other parts of the system need to react
- Audit trail is needed
- Eventual consistency is acceptable

**Examples**: OrderPlaced, PaymentProcessed, UserRegistered

### Implementation Examples

#### TypeScript

```typescript
interface DomainEvent {
  eventId: string;
  occurredAt: Date;
  aggregateId: string;
}

class OrderPlacedEvent implements DomainEvent {
  constructor(
    public readonly eventId: string,
    public readonly occurredAt: Date,
    public readonly aggregateId: string,
    public readonly orderId: OrderId,
    public readonly customerId: CustomerId,
    public readonly total: Money
  ) {}
  
  static create(order: Order): OrderPlacedEvent {
    return new OrderPlacedEvent(
      uuid(),
      new Date(),
      order.getId().value,
      order.getId(),
      order.getCustomerId(),
      order.getTotal()
    );
  }
}

// Entity emits events
class Order {
  private events: DomainEvent[] = [];
  
  complete(): void {
    // ... business logic
    this.status = OrderStatus.COMPLETED;
    
    // Emit event
    this.events.push(OrderPlacedEvent.create(this));
  }
  
  getDomainEvents(): readonly DomainEvent[] {
    return this.events;
  }
  
  clearDomainEvents(): void {
    this.events = [];
  }
}
```

#### Kotlin

```kotlin
interface DomainEvent {
    val eventId: String
    val occurredAt: Instant
    val aggregateId: String
}

data class OrderPlacedEvent(
    override val eventId: String,
    override val occurredAt: Instant,
    override val aggregateId: String,
    val orderId: OrderId,
    val customerId: CustomerId,
    val total: Money
) : DomainEvent {
    companion object {
        fun create(order: Order): OrderPlacedEvent {
            return OrderPlacedEvent(
                eventId = UUID.randomUUID().toString(),
                occurredAt = Instant.now(),
                aggregateId = order.id.value,
                orderId = order.id,
                customerId = order.customerId,
                total = order.total
            )
        }
    }
}

class Order {
    private val _events = mutableListOf<DomainEvent>()
    val domainEvents: List<DomainEvent> get() = _events.toList()
    
    fun complete() {
        // ... business logic
        status = OrderStatus.COMPLETED
        
        // Emit event
        _events.add(OrderPlacedEvent.create(this))
    }
    
    fun clearDomainEvents() {
        _events.clear()
    }
}
```

### Best Practices

1. **Name events in past tense**
2. **Make events immutable**
3. **Include all relevant data**
4. **Don't include behavior in events**
5. **Version events for evolution**
6. **Publish events after transaction commits**

## 6. Repositories

### Definition

**A repository provides an abstraction for accessing aggregates.** It hides persistence details and provides a collection-like interface.

### Characteristics

- ✅ One repository per aggregate
- ✅ Collection-like interface
- ✅ Hides persistence details
- ✅ Returns domain objects
- ✅ Defined in domain layer
- ✅ Implemented in infrastructure layer

### Implementation Examples

#### TypeScript

```typescript
// Domain layer - interface
interface OrderRepository {
  save(order: Order): Promise<void>;
  findById(id: OrderId): Promise<Order | null>;
  findByCustomer(customerId: CustomerId): Promise<Order[]>;
  delete(id: OrderId): Promise<void>;
}

// Infrastructure layer - implementation
class PostgresOrderRepository implements OrderRepository {
  constructor(private db: Database) {}
  
  async save(order: Order): Promise<void> {
    const entity = this.toEntity(order);
    await this.db.orders.upsert(entity);
    
    // Publish domain events
    for (const event of order.getDomainEvents()) {
      await this.eventBus.publish(event);
    }
    order.clearDomainEvents();
  }
  
  async findById(id: OrderId): Promise<Order | null> {
    const entity = await this.db.orders.findOne({ id: id.value });
    return entity ? this.toDomain(entity) : null;
  }
}
```

### Best Practices

1. **One repository per aggregate root**
2. **Return domain objects, not database entities**
3. **Use specification pattern for complex queries**
4. **Publish domain events in repository**
5. **Keep repository interface in domain layer**

## 7. Factories

### Definition

**A factory encapsulates complex object creation logic.** Factories ensure objects are created in a valid state.

### When to Use

Use factories when:

- Object creation is complex
- Multiple steps required
- Validation logic is extensive
- Different creation strategies exist

### Implementation Examples

#### TypeScript

```typescript
class OrderFactory {
  static createFromCart(
    cart: ShoppingCart,
    customer: Customer,
    shippingAddress: Address
  ): Order {
    // Validate
    if (cart.isEmpty()) {
      throw new EmptyCartError();
    }
    
    // Create order
    const order = Order.create(customer.getId());
    
    // Add items
    for (const cartItem of cart.getItems()) {
      order.addItem(cartItem.getProduct(), cartItem.getQuantity());
    }
    
    // Set shipping
    order.setShippingAddress(shippingAddress);
    
    return order;
  }
}
```

### Best Practices

1. **Use factories for complex creation**
2. **Ensure objects are valid after creation**
3. **Encapsulate creation logic**
4. **Consider static factory methods for simple cases**

## 8. Specifications

### Definition

**A specification encapsulates business rules as reusable, composable objects.** Specifications can be combined using logical operators.

### When to Use

Use specifications for:

- Complex business rules
- Reusable validation logic
- Query criteria
- Selection logic

### Implementation Examples

#### TypeScript

```typescript
interface Specification<T> {
  isSatisfiedBy(candidate: T): boolean;
  and(other: Specification<T>): Specification<T>;
  or(other: Specification<T>): Specification<T>;
  not(): Specification<T>;
}

class PremiumCustomerSpecification implements Specification<Customer> {
  isSatisfiedBy(customer: Customer): boolean {
    return customer.getTotalSpent().isGreaterThan(Money.of(10000, Currency.USD));
  }
  
  and(other: Specification<Customer>): Specification<Customer> {
    return new AndSpecification(this, other);
  }
  
  or(other: Specification<Customer>): Specification<Customer> {
    return new OrSpecification(this, other);
  }
  
  not(): Specification<Customer> {
    return new NotSpecification(this);
  }
}

// Usage
const premiumSpec = new PremiumCustomerSpecification();
const activeSpec = new ActiveCustomerSpecification();

const eligibleForDiscount = premiumSpec.and(activeSpec);

if (eligibleForDiscount.isSatisfiedBy(customer)) {
  // Apply discount
}
```

### Best Practices

1. **Make specifications composable**
2. **Name after business concepts**
3. **Keep specifications focused**
4. **Use for both validation and querying**

## Rust DDD Implementation

Rust's type system provides unique advantages for implementing DDD patterns. The language's ownership model, trait system, and pattern matching make it ideal for expressing domain concepts.

### Type-Driven Domain Modeling

Rust enables type-driven domain modeling where invalid states are unrepresentable:

```rust
// Value Object - immutable, validated at construction
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Money {
    amount: i64, // Store as cents to avoid floating point issues
    currency: Currency,
}

impl Money {
    pub fn new(amount: i64, currency: Currency) -> Result<Self, DomainError> {
        if amount < 0 {
            return Err(DomainError::NegativeAmount);
        }
        Ok(Self { amount, currency })
    }
    
    pub fn add(&self, other: &Money) -> Result<Money, DomainError> {
        if self.currency != other.currency {
            return Err(DomainError::CurrencyMismatch);
        }
        Money::new(self.amount + other.amount, self.currency)
    }
}

// Entity - has identity, mutable but controlled
pub struct Order {
    id: OrderId,
    items: Vec<OrderItem>,
    status: OrderStatus,
    total: Money,
}

impl Order {
    pub fn create(id: OrderId, customer_id: CustomerId) -> Self {
        Self {
            id,
            items: Vec::new(),
            status: OrderStatus::Draft,
            total: Money::new(0, Currency::USD).unwrap(),
        }
    }
    
    pub fn add_item(&mut self, item: OrderItem) -> Result<(), DomainError> {
        if self.status == OrderStatus::Completed {
            return Err(DomainError::OrderAlreadyCompleted);
        }
        self.items.push(item);
        self.recalculate_total();
        Ok(())
    }
    
    fn recalculate_total(&mut self) {
        self.total = self.items.iter()
            .fold(Money::new(0, Currency::USD).unwrap(), |sum, item| {
                sum.add(&item.subtotal()).unwrap()
            });
    }
}

// Aggregate Root - controls access to children
pub struct OrderAggregate {
    order: Order,
    events: Vec<DomainEvent>,
}

impl OrderAggregate {
    pub fn complete(&mut self) -> Result<(), DomainError> {
        if self.order.items.is_empty() {
            return Err(DomainError::EmptyOrder);
        }
        self.order.status = OrderStatus::Completed;
        self.events.push(DomainEvent::OrderCompleted(self.order.id.clone()));
        Ok(())
    }
    
    pub fn take_events(&mut self) -> Vec<DomainEvent> {
        std::mem::take(&mut self.events)
    }
}
```

### Trait-Based Domain Services

Domain services in Rust use traits for abstraction:

```rust
// Domain Service - stateless operations on domain objects
pub trait PricingService {
    fn calculate_total(&self, order: &Order, customer: &Customer) -> Result<Money, DomainError>;
}

pub struct DefaultPricingService;

impl PricingService for DefaultPricingService {
    fn calculate_total(&self, order: &Order, customer: &Customer) -> Result<Money, DomainError> {
        let subtotal = order.items().iter()
            .try_fold(Money::new(0, Currency::USD)?, |sum, item| {
                sum.add(&item.subtotal())
            })?;
        
        let discount = self.calculate_discount(customer, &subtotal)?;
        let discounted = subtotal.subtract(&discount)?;
        
        let tax = self.calculate_tax(&discounted, customer)?;
        discounted.add(&tax)
    }
}
```

### Repository Pattern in Rust

Repositories provide persistence abstraction:

```rust
// Domain Layer - Port
pub trait OrderRepository {
    async fn save(&self, order: &Order) -> Result<(), RepositoryError>;
    async fn find_by_id(&self, id: &OrderId) -> Result<Option<Order>, RepositoryError>;
}

// Infrastructure Layer - Adapter
pub struct PostgresOrderRepository {
    pool: PgPool,
}

impl OrderRepository for PostgresOrderRepository {
    async fn save(&self, order: &Order) -> Result<(), RepositoryError> {
        sqlx::query(
            "INSERT INTO orders (id, status, total) VALUES ($1, $2, $3)"
        )
        .bind(order.id.to_string())
        .bind(order.status.to_string())
        .bind(order.total.amount())
        .execute(&self.pool)
        .await?;
        
        Ok(())
    }
    
    async fn find_by_id(&self, id: &OrderId) -> Result<Option<Order>, RepositoryError> {
        let row = sqlx::query_as::<_, OrderRow>(
            "SELECT * FROM orders WHERE id = $1"
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;
        
        Ok(row.map(|r| r.to_domain()))
    }
}
```

### Specifications in Rust

Specifications as reusable business rules:

```rust
// Specification trait
pub trait Specification<T> {
    fn is_satisfied_by(&self, candidate: &T) -> bool;
}

// Concrete specification
pub struct PremiumCustomerSpecification;

impl Specification<Customer> for PremiumCustomerSpecification {
    fn is_satisfied_by(&self, customer: &Customer) -> bool {
        customer.total_spent() > Money::new(10000_00, Currency::USD).unwrap()
    }
}

// Composite specifications
pub struct AndSpecification<T, S1: Specification<T>, S2: Specification<T>> {
    left: S1,
    right: S2,
    _phantom: std::marker::PhantomData<T>,
}

impl<T, S1: Specification<T>, S2: Specification<T>> Specification<T> 
    for AndSpecification<T, S1, S2> 
{
    fn is_satisfied_by(&self, candidate: &T) -> bool {
        self.left.is_satisfied_by(candidate) && self.right.is_satisfied_by(candidate)
    }
}
```

For comprehensive Rust DDD guidance, see [architecture-patterns/rust/domain-driven-design.md](../../architecture-patterns/rust/domain-driven-design.md).

## Summary

DDD tactical patterns provide building blocks for rich domain models:

- **Entities**: Objects with identity
- **Value Objects**: Immutable objects defined by attributes
- **Aggregates**: Consistency boundaries with one root
- **Domain Services**: Stateless domain operations
- **Domain Events**: Significant occurrences in the domain
- **Repositories**: Persistence abstraction
- **Factories**: Complex object creation
- **Specifications**: Reusable business rules

**Key Principles**:

- Keep aggregates small
- Reference other aggregates by ID
- Make value objects immutable
- Encapsulate business logic in domain objects
- Use domain events for cross-aggregate communication
- One transaction per aggregate

By applying these patterns consistently, you create maintainable, expressive code that closely reflects business logic and rules.
