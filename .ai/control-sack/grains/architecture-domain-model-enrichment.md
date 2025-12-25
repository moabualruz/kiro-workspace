# Architecture: Domain Model Enrichment

<!-- Grain Metadata -->
**Category:** Architecture  
**Scope:** Domain-Driven Design, Object-Oriented Modeling  
**Language:** Generic (all OOP/FP languages)  
**Authority:** `.ai/control-sack/grains/` → `learning/best-practices/architecture/`

---

## 1. Purpose

Apply domain model enrichment when:
- Domain objects lack behavior (anemic domain model anti-pattern)
- Business logic scattered across service layers
- Validation logic duplicated or inconsistent
- State transitions uncontrolled or implicit
- Domain rules not enforced at model boundaries

**Goal:** Transform data containers into rich domain models with encapsulated behavior, invariants, and business rules.

---

## 2. Problem Statement

### Signs of Anemic Domain Models

| Symptom | Impact |
|---------|--------|
| Public fields or auto-properties with no validation | Invalid state possible |
| All business logic in services | Poor cohesion, duplication |
| Validation scattered across layers | Inconsistent rules, bugs |
| Setters with no constraints | Domain invariants violated |
| State transitions in external code | State machine logic fragmented |
| No factory methods or builders | Complex construction logic exposed |
| Computed properties recalculated externally | Knowledge leakage |

**Anti-Pattern Example (Pseudocode):**
```
class Order {
    public id: UUID
    public status: String
    public items: List<Item>
    public totalAmount: Decimal
}

// Business logic in service
class OrderService {
    function completeOrder(order: Order) {
        if (order.items.isEmpty()) {
            throw Error("Cannot complete empty order")
        }
        order.status = "COMPLETED"
        order.totalAmount = calculateTotal(order.items)
    }
}
```

---

## 3. Assessment Checklist

Before enriching, assess current model:

- [ ] **Data Structure Analysis**
  - Are fields public or unprotected?
  - Are setters unrestricted?
  - Is construction trivial (no validation)?

- [ ] **Behavior Location**
  - Is validation in services instead of models?
  - Are state transitions managed externally?
  - Are computed properties calculated by callers?

- [ ] **Domain Rule Enforcement**
  - Can invalid states be created?
  - Are invariants documented?
  - Are business rules implicit?

- [ ] **Encapsulation**
  - Can internal state be manipulated directly?
  - Are dependencies injected or hardcoded?
  - Is immutability enforced where appropriate?

---

## 4. Enrichment Strategy

### Phase 1: Identify Domain Concepts

Map entities to DDD building blocks:

| Concept | Characteristics | Example |
|---------|-----------------|---------|
| **Entity** | Identity-based, mutable lifecycle | Order, User, Product |
| **Value Object** | Immutable, equality by value | Money, Address, DateRange |
| **Aggregate** | Consistency boundary, root entity | Order + OrderItems |
| **Domain Event** | State change notification | OrderPlaced, PaymentReceived |

### Phase 2: Extract Business Rules

1. **Locate scattered logic:** Search services, controllers, utilities
2. **Identify invariants:** What must always be true?
3. **Map state transitions:** Valid state changes and triggers
4. **Document constraints:** Validation rules, dependencies

### Phase 3: Move Behavior to Models

Priority order:
1. **Validation** → Constructor/factory methods
2. **State transitions** → Domain methods (e.g., `complete()`, `cancel()`)
3. **Computed properties** → Internal methods or cached fields
4. **Business rules** → Guard clauses in domain methods

### Phase 4: Enforce Encapsulation

- Make fields private
- Expose immutable accessors
- Remove public setters
- Use factory methods for construction
- Return domain events instead of mutating directly

---

## 5. Common Behaviors to Add

### A. Validation (Invariant Enforcement)

**Where:** Constructor, factory methods, domain methods

```
// Enriched construction
class Order {
    private id: UUID
    private status: OrderStatus
    private items: List<OrderItem>
    private createdAt: DateTime
    
    static function create(items: List<OrderItem>): Result<Order> {
        if (items.isEmpty()) {
            return Error("Order must have at least one item")
        }
        if (items.any(item => item.quantity <= 0)) {
            return Error("All items must have positive quantity")
        }
        return Success(new Order(generateId(), PENDING, items, now()))
    }
    
    private constructor(id, status, items, createdAt) {
        this.id = id
        this.status = status
        this.items = items
        this.createdAt = createdAt
    }
}
```

### B. State Transitions (State Machine Pattern)

**Where:** Domain methods that change state

```
class Order {
    function complete(): Result<OrderCompleted> {
        // Guard: validate current state
        if (this.status != PENDING) {
            return Error("Can only complete pending orders")
        }
        
        // Guard: validate invariants
        if (this.items.isEmpty()) {
            return Error("Cannot complete empty order")
        }
        
        // Transition
        this.status = COMPLETED
        this.completedAt = now()
        
        // Emit domain event
        return Success(OrderCompleted(this.id, this.completedAt))
    }
    
    function cancel(reason: String): Result<OrderCancelled> {
        if (this.status == COMPLETED || this.status == CANCELLED) {
            return Error("Cannot cancel completed or already cancelled order")
        }
        
        this.status = CANCELLED
        this.cancelledAt = now()
        this.cancellationReason = reason
        
        return Success(OrderCancelled(this.id, reason))
    }
}
```

### C. Factory Methods

**Where:** Static constructors for complex initialization

```
class Money {
    private amount: Decimal
    private currency: String
    
    static function zero(currency: String): Money {
        return new Money(0, currency)
    }
    
    static function fromMinorUnits(cents: Integer, currency: String): Money {
        return new Money(cents / 100.0, currency)
    }
    
    static function parse(value: String): Result<Money> {
        // Parse "100.50 USD" format
        match = parsePattern(value, "(\d+\.\d{2})\s+([A-Z]{3})")
        if (!match) {
            return Error("Invalid money format")
        }
        return Success(new Money(match.amount, match.currency))
    }
}
```

### D. Computed Properties (Internal Calculation)

**Where:** Derived values that depend on internal state

```
class Order {
    private items: List<OrderItem>
    
    function totalAmount(): Money {
        return items
            .map(item => item.subtotal())
            .reduce(Money.zero(currency), (a, b) => a.add(b))
    }
    
    function itemCount(): Integer {
        return items.sum(item => item.quantity)
    }
    
    function hasDiscountedItems(): Boolean {
        return items.any(item => item.discount > 0)
    }
}
```

### E. Domain Methods (Business Operations)

**Where:** Operations that preserve invariants

```
class Order {
    function addItem(product: Product, quantity: Integer): Result<Unit> {
        // Guard: validate state
        if (this.status != PENDING) {
            return Error("Cannot modify non-pending order")
        }
        
        // Guard: validate input
        if (quantity <= 0) {
            return Error("Quantity must be positive")
        }
        
        // Business rule: check for duplicates
        existing = this.items.find(item => item.productId == product.id)
        if (existing) {
            existing.increaseQuantity(quantity)
        } else {
            this.items.add(OrderItem.create(product, quantity))
        }
        
        return Success()
    }
    
    function applyDiscount(code: DiscountCode): Result<Unit> {
        if (!code.isValidFor(this)) {
            return Error("Discount code not applicable")
        }
        
        this.appliedDiscount = code
        this.recalculateTotal()
        
        return Success()
    }
}
```

---

## 6. Encapsulation Guidelines

### Private Fields, Public Behavior

| Anti-Pattern | Correct Pattern |
|--------------|-----------------|
| `public amount: Decimal` | `private amount: Decimal` + `getAmount(): Decimal` |
| `order.status = "COMPLETED"` | `order.complete()` |
| `order.items.add(item)` | `order.addItem(product, quantity)` |
| `if (order.totalAmount > 100)` | `if (order.qualifiesForFreeShipping())` |

### Immutability for Value Objects

```
class Address {
    private street: String
    private city: String
    private postalCode: String
    
    // No setters
    
    function withStreet(newStreet: String): Address {
        return new Address(newStreet, this.city, this.postalCode)
    }
    
    function equals(other: Address): Boolean {
        return this.street == other.street &&
               this.city == other.city &&
               this.postalCode == other.postalCode
    }
}
```

### Invariant Protection

```
class DateRange {
    private start: Date
    private end: Date
    
    private constructor(start, end) {
        // Invariant: start must be before end
        if (start >= end) {
            throw Error("Start date must be before end date")
        }
        this.start = start
        this.end = end
    }
    
    static function create(start: Date, end: Date): Result<DateRange> {
        if (start >= end) {
            return Error("Start date must be before end date")
        }
        return Success(new DateRange(start, end))
    }
    
    function durationDays(): Integer {
        return (this.end - this.start).days
    }
    
    function contains(date: Date): Boolean {
        return date >= this.start && date <= this.end
    }
}
```

---

## 7. Language-Specific Investigation

This steering is **generic**. Before implementing:

1. **Check for language-specific version:**
   ```
   Search: .ai/control-sack/grains/architecture-domain-model-enrichment-[language].md
   ```

2. **If not found, create language-specific steering:**
   - Language: Rust, TypeScript, Java, C#, Python, Go, etc.
   - Include: Idiomatic patterns (traits, interfaces, decorators)
   - Include: Type system features (enums, sum types, generics)
   - Include: Error handling patterns (Result, Option, exceptions)
   - Include: Builder patterns, validation libraries, testing approaches

3. **Link back to this document:**
   ```
   Authority: .ai/control-sack/grains/architecture-domain-model-enrichment.md
   ```

---

## 8. Comparison: Anemic vs Enriched

### Anemic Model (Anti-Pattern)

```
class Order {
    public id: UUID
    public status: String
    public items: List<Item>
    public totalAmount: Decimal
}

class OrderService {
    function createOrder(items: List<Item>): Order {
        if (items.isEmpty()) throw Error("Empty order")
        order = new Order()
        order.id = generateId()
        order.status = "PENDING"
        order.items = items
        order.totalAmount = items.sum(item => item.price * item.quantity)
        return order
    }
    
    function completeOrder(order: Order): void {
        if (order.status != "PENDING") throw Error("Invalid state")
        order.status = "COMPLETED"
        notificationService.sendConfirmation(order)
    }
}
```

**Problems:**
- Order can be in invalid state
- Business logic in service
- No encapsulation
- Duplication likely

### Enriched Model (Correct)

```
class Order {
    private id: UUID
    private status: OrderStatus
    private items: List<OrderItem>
    
    static function create(items: List<OrderItem>): Result<Order> {
        if (items.isEmpty()) {
            return Error("Order must have at least one item")
        }
        return Success(new Order(generateId(), PENDING, items))
    }
    
    private constructor(id, status, items) {
        this.id = id
        this.status = status
        this.items = immutableCopy(items)
    }
    
    function complete(): Result<OrderCompleted> {
        if (this.status != PENDING) {
            return Error("Can only complete pending orders")
        }
        
        this.status = COMPLETED
        return Success(OrderCompleted(this.id))
    }
    
    function totalAmount(): Money {
        return items
            .map(item => item.subtotal())
            .reduce(Money.zero(), (a, b) => a.add(b))
    }
    
    function getId(): UUID { return this.id }
    function getStatus(): OrderStatus { return this.status }
    function getItems(): List<OrderItem> { return immutableCopy(this.items) }
}

class OrderService {
    function createOrder(items: List<OrderItem>): Result<Order> {
        // Delegate to domain model
        return Order.create(items)
    }
    
    function completeOrder(order: Order): Result<Unit> {
        // Delegate to domain model
        result = order.complete()
        if (result.isSuccess()) {
            notificationService.sendConfirmation(order)
        }
        return result
    }
}
```

**Benefits:**
- Invalid states impossible
- Business logic in domain
- Encapsulated, testable
- Single source of truth

---

## 9. Related Steering

- `.ai/control-sack/grains/architecture-state-machine-pattern.md` (state transitions)
- `.ai/control-sack/grains/quality-validation-steering.md` (validation strategies)
- `.ai/control-sack/grains/architecture-aggregate-boundaries.md` (aggregate design)
- `.ai/control-sack/grains/development-error-handling-steering.md` (Result types)

---

## 10. Knowledge Base References

- `learning/knowledge-base/architecture/domain-driven-design/`
- `learning/best-practices/architecture/rich-domain-models.md`
- `learning/templates/domain/entity-template.md`
- `learning/templates/domain/value-object-template.md`

---

**Next Steps:**
1. Assess current domain models using checklist (Section 3)
2. Create language-specific steering if needed (Section 7)
3. Apply enrichment strategy phase-by-phase (Section 4)
4. Verify encapsulation and invariants (Section 6)
