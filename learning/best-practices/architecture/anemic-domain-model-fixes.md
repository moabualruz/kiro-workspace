# Fixing Anemic Domain Models

## Overview

This document covers the **Anemic Domain Model** anti-pattern and strategies to enrich domain entities with proper behavior, following Domain-Driven Design (DDD) principles.

---

## 1. What Is Anemic Domain Model

### Definition

An **Anemic Domain Model** is a domain model where entities are reduced to data structures with getters/setters, while all business logic resides in service layers.

**Martin Fowler's Definition:**
> "The basic symptom of an Anemic Domain Model is that at first blush it looks like the real thing. There are objects, many named after nouns in the domain space, and these objects are connected with the rich relationships and structure that true domain models have. The catch comes when you look at the behavior, and you realize that there is hardly any behavior on these objects, making them little more than bags of getters and setters."

### Characteristics

- Entities contain only data (fields/properties)
- All getters/setters are public
- No business logic in entities
- Logic scattered across service classes
- Entities cannot enforce their own invariants

### Example Structure

```
User (entity) → Just data + getters/setters
  ↓
UserService → All validation, business rules, state transitions
  ↓
Database
```

---

## 2. Why It's an Anti-Pattern

### A. Violates Encapsulation

- Internal state is exposed via public setters
- Any caller can put entity in invalid state
- No control over data integrity

### B. Scatters Business Logic

- Rules spread across multiple service classes
- Hard to locate where business rules are enforced
- Duplication of validation logic
- Difficult to maintain consistency

### C. Hard to Enforce Invariants

- Entities cannot guarantee their own validity
- Temporal coupling (must call validation separately)
- Easy to bypass rules accidentally

### D. Poor Discoverability

- Developers must hunt through services to find operations
- Domain concepts not clearly expressed in code
- Reduced code readability

### E. Testing Complexity

- Must test services AND entities separately
- Cannot test entity behavior in isolation
- More integration tests needed

---

## 3. Signs of Anemic Models

### Red Flags Checklist

- [ ] All fields are public or have public setters
- [ ] No behavior methods (only data access)
- [ ] Validation in service layer, not entity
- [ ] State transitions in controllers/services
- [ ] Entity classes under 50 lines (just data)
- [ ] Service classes over 500 lines (all logic)
- [ ] Multiple services manipulating same entity
- [ ] Comments like "// validate before calling this"

### Code Smell Examples

```pseudo
// ANEMIC - All public, no validation
class User {
    public string Email;
    public string Name;
    public bool IsActive;
    public DateTime CreatedAt;
}

// Logic scattered in service
class UserService {
    function UpdateEmail(user, newEmail) {
        if (!IsValidEmail(newEmail)) throw Error;
        if (!user.IsActive) throw Error;
        user.Email = newEmail;
        user.UpdatedAt = Now();
        repository.Save(user);
    }
}
```

**Problems:**
1. Anyone can set invalid email directly
2. Rules not discoverable from User class
3. Validation logic separated from data

---

## 4. Enrichment Strategies

### A. Add Validation (Self-Validating Entities)

**Before (Anemic):**
```pseudo
class User {
    public string Email;
}

class UserService {
    function Create(email) {
        if (!IsValidEmail(email)) throw Error;
        user = new User();
        user.Email = email;
        return user;
    }
}
```

**After (Rich):**
```pseudo
class User {
    private string email;
    
    constructor(email) {
        this.SetEmail(email);
    }
    
    private function SetEmail(email) {
        if (!IsValidEmail(email)) {
            throw InvalidEmailError(email);
        }
        this.email = email;
    }
    
    public function GetEmail() {
        return this.email;
    }
    
    public function UpdateEmail(newEmail) {
        this.SetEmail(newEmail);
        this.RecordEvent(new EmailChangedEvent(this.email, newEmail));
    }
}
```

**Benefits:**
- Cannot create invalid User
- Validation logic co-located with data
- Single responsibility for email rules

---

### B. Add Factory Methods (Named Constructors)

**Before (Anemic):**
```pseudo
class Order {
    public int CustomerId;
    public List<Item> Items;
    public decimal Total;
    public string Status;
}

// Usage (error-prone)
order = new Order();
order.CustomerId = 123;
order.Items = [];
order.Status = "draft";
order.Total = 0; // Easy to forget calculations
```

**After (Rich):**
```pseudo
class Order {
    private int customerId;
    private List<Item> items;
    private Money total;
    private OrderStatus status;
    
    // Private constructor
    private constructor() {}
    
    // Factory method with business rules
    static function CreateDraft(customerId) {
        if (customerId <= 0) throw InvalidCustomerError;
        
        order = new Order();
        order.customerId = customerId;
        order.items = [];
        order.total = Money.Zero();
        order.status = OrderStatus.Draft;
        order.createdAt = Now();
        
        return order;
    }
    
    static function CreateFromExisting(existingOrder, newCustomer) {
        order = new Order();
        order.customerId = newCustomer.Id;
        order.items = existingOrder.CloneItems();
        order.RecalculateTotal();
        order.status = OrderStatus.Draft;
        return order;
    }
}

// Usage (safe)
order = Order.CreateDraft(customerId: 123);
```

**Benefits:**
- Clear intent (CreateDraft vs CreateFromExisting)
- Enforces valid initial state
- Encapsulates construction logic

---

### C. Add State Transitions (Behavior Methods)

**Before (Anemic):**
```pseudo
class Order {
    public string Status;
    public DateTime? ShippedAt;
}

class OrderService {
    function Ship(order) {
        if (order.Status != "approved") throw Error;
        order.Status = "shipped";
        order.ShippedAt = Now();
        repository.Save(order);
    }
}
```

**After (Rich):**
```pseudo
enum OrderStatus { Draft, Submitted, Approved, Shipped, Cancelled }

class Order {
    private OrderStatus status;
    private DateTime? shippedAt;
    
    public function Ship(trackingNumber) {
        this.AssertCanShip();
        
        this.status = OrderStatus.Shipped;
        this.shippedAt = Now();
        this.trackingNumber = trackingNumber;
        
        this.RecordEvent(new OrderShippedEvent(this.id, trackingNumber));
    }
    
    private function AssertCanShip() {
        if (this.status != OrderStatus.Approved) {
            throw InvalidStateTransitionError(
                from: this.status, 
                to: OrderStatus.Shipped
            );
        }
        if (this.items.IsEmpty()) {
            throw EmptyOrderError();
        }
    }
    
    public function Cancel(reason) {
        if (this.status == OrderStatus.Shipped) {
            throw CannotCancelShippedOrderError();
        }
        this.status = OrderStatus.Cancelled;
        this.cancellationReason = reason;
    }
}
```

**Benefits:**
- State transition rules co-located
- Impossible to bypass business rules
- Clear API (order.Ship() vs setting fields)

---

### D. Add Computed Properties (Derived Values)

**Before (Anemic):**
```pseudo
class Invoice {
    public decimal Subtotal;
    public decimal TaxRate;
    public decimal Total; // Manually calculated, error-prone
}

class InvoiceService {
    function CalculateTotal(invoice) {
        tax = invoice.Subtotal * invoice.TaxRate;
        invoice.Total = invoice.Subtotal + tax;
    }
}
```

**After (Rich):**
```pseudo
class Invoice {
    private List<LineItem> lineItems;
    private TaxRate taxRate;
    
    public function GetSubtotal() {
        return this.lineItems.Sum(item => item.GetTotal());
    }
    
    public function GetTax() {
        return this.GetSubtotal() * this.taxRate.Value;
    }
    
    public function GetTotal() {
        return this.GetSubtotal() + this.GetTax();
    }
    
    public function AddItem(product, quantity, price) {
        item = new LineItem(product, quantity, price);
        this.lineItems.Add(item);
        // Total recalculated automatically on next access
    }
}
```

**Benefits:**
- No stale calculated values
- Always correct totals
- Encapsulates calculation logic

---

### E. Add Invariant Enforcement (Controlled Access)

**Before (Anemic):**
```pseudo
class BankAccount {
    public decimal Balance;
}

class BankingService {
    function Withdraw(account, amount) {
        if (account.Balance < amount) throw Error;
        account.Balance -= amount;
    }
}
```

**After (Rich):**
```pseudo
class BankAccount {
    private decimal balance;
    private AccountStatus status;
    
    public function GetBalance() {
        return this.balance;
    }
    
    public function Withdraw(amount) {
        this.AssertCanWithdraw(amount);
        
        this.balance -= amount;
        this.RecordTransaction(TransactionType.Withdrawal, amount);
        
        if (this.balance < this.minimumBalance) {
            this.RecordEvent(new LowBalanceEvent(this.id, this.balance));
        }
    }
    
    private function AssertCanWithdraw(amount) {
        if (amount <= 0) {
            throw InvalidAmountError(amount);
        }
        if (this.status == AccountStatus.Frozen) {
            throw AccountFrozenError();
        }
        if (this.balance < amount) {
            throw InsufficientFundsError(
                requested: amount,
                available: this.balance
            );
        }
    }
    
    public function Deposit(amount) {
        if (amount <= 0) throw InvalidAmountError(amount);
        this.balance += amount;
        this.RecordTransaction(TransactionType.Deposit, amount);
    }
}
```

**Benefits:**
- Balance cannot be set directly
- All invariants enforced (positive amounts, sufficient funds)
- Business rules in one place

---

## 5. Complete Examples

### Example 1: User Entity

**ANEMIC VERSION:**

```pseudo
class User {
    public int Id;
    public string Email;
    public string Name;
    public bool IsActive;
    public DateTime CreatedAt;
    public DateTime? LastLoginAt;
}

class UserService {
    function Register(email, name) {
        if (!IsValidEmail(email)) throw Error;
        if (name.Length < 2) throw Error;
        
        user = new User();
        user.Email = email;
        user.Name = name;
        user.IsActive = true;
        user.CreatedAt = Now();
        
        repository.Save(user);
        return user;
    }
    
    function UpdateProfile(user, newName) {
        if (newName.Length < 2) throw Error;
        user.Name = newName;
        repository.Save(user);
    }
    
    function RecordLogin(user) {
        if (!user.IsActive) throw Error;
        user.LastLoginAt = Now();
        repository.Save(user);
    }
}
```

**RICH VERSION:**

```pseudo
class User {
    private int id;
    private Email email; // Value object
    private UserName name; // Value object
    private bool isActive;
    private DateTime createdAt;
    private DateTime? lastLoginAt;
    
    // Private constructor
    private constructor() {}
    
    // Factory method
    static function Register(email, name) {
        user = new User();
        user.email = Email.Create(email); // Validates
        user.name = UserName.Create(name); // Validates
        user.isActive = true;
        user.createdAt = Now();
        
        user.RecordEvent(new UserRegisteredEvent(email, name));
        
        return user;
    }
    
    // Behavior methods
    public function UpdateProfile(newName) {
        oldName = this.name;
        this.name = UserName.Create(newName); // Validates
        
        this.RecordEvent(new ProfileUpdatedEvent(
            userId: this.id,
            oldName: oldName,
            newName: this.name
        ));
    }
    
    public function RecordLogin() {
        this.AssertIsActive();
        
        this.lastLoginAt = Now();
        
        this.RecordEvent(new UserLoggedInEvent(this.id, this.lastLoginAt));
    }
    
    public function Deactivate(reason) {
        this.AssertIsActive();
        
        this.isActive = false;
        
        this.RecordEvent(new UserDeactivatedEvent(this.id, reason));
    }
    
    public function Reactivate() {
        if (this.isActive) {
            throw UserAlreadyActiveError();
        }
        
        this.isActive = true;
        this.RecordEvent(new UserReactivatedEvent(this.id));
    }
    
    // Queries
    public function GetEmail() { return this.email; }
    public function GetName() { return this.name; }
    public function IsActive() { return this.isActive; }
    
    // Invariant enforcement
    private function AssertIsActive() {
        if (!this.isActive) {
            throw UserNotActiveError(this.id);
        }
    }
}

// Value objects (also rich)
class Email {
    private string value;
    
    private constructor(value) {
        this.value = value;
    }
    
    static function Create(value) {
        if (!IsValidEmailFormat(value)) {
            throw InvalidEmailError(value);
        }
        return new Email(value.ToLower().Trim());
    }
    
    public function GetValue() { return this.value; }
}

class UserName {
    private string value;
    
    static function Create(value) {
        trimmed = value.Trim();
        if (trimmed.Length < 2 || trimmed.Length > 100) {
            throw InvalidUserNameError(value);
        }
        return new UserName(trimmed);
    }
}
```

---

### Example 2: Shopping Cart

**ANEMIC VERSION:**

```pseudo
class CartItem {
    public int ProductId;
    public int Quantity;
    public decimal Price;
}

class ShoppingCart {
    public int UserId;
    public List<CartItem> Items;
    public decimal Total;
}

class CartService {
    function AddItem(cart, productId, quantity, price) {
        item = cart.Items.Find(i => i.ProductId == productId);
        if (item != null) {
            item.Quantity += quantity;
        } else {
            cart.Items.Add(new CartItem {
                ProductId = productId,
                Quantity = quantity,
                Price = price
            });
        }
        
        cart.Total = cart.Items.Sum(i => i.Price * i.Quantity);
    }
}
```

**RICH VERSION:**

```pseudo
class ShoppingCart {
    private UserId userId;
    private Map<ProductId, CartItem> items;
    private const int MAX_ITEMS = 100;
    private const int MAX_QUANTITY_PER_ITEM = 99;
    
    private constructor(userId) {
        this.userId = userId;
        this.items = new Map();
    }
    
    static function CreateForUser(userId) {
        return new ShoppingCart(userId);
    }
    
    public function AddItem(product, quantity) {
        this.AssertCanAddItem(product, quantity);
        
        if (this.items.Contains(product.Id)) {
            existingItem = this.items.Get(product.Id);
            existingItem.IncreaseQuantity(quantity);
        } else {
            this.items.Add(
                product.Id,
                CartItem.Create(product, quantity)
            );
        }
        
        this.RecordEvent(new ItemAddedToCartEvent(
            userId: this.userId,
            productId: product.Id,
            quantity: quantity
        ));
    }
    
    public function RemoveItem(productId) {
        if (!this.items.Contains(productId)) {
            throw ItemNotInCartError(productId);
        }
        
        this.items.Remove(productId);
        
        this.RecordEvent(new ItemRemovedFromCartEvent(
            userId: this.userId,
            productId: productId
        ));
    }
    
    public function UpdateQuantity(productId, newQuantity) {
        if (!this.items.Contains(productId)) {
            throw ItemNotInCartError(productId);
        }
        
        if (newQuantity <= 0) {
            this.RemoveItem(productId);
        } else {
            this.items.Get(productId).SetQuantity(newQuantity);
        }
    }
    
    public function Clear() {
        this.items.Clear();
        this.RecordEvent(new CartClearedEvent(this.userId));
    }
    
    // Computed properties
    public function GetTotal() {
        return this.items.Values.Sum(item => item.GetSubtotal());
    }
    
    public function GetItemCount() {
        return this.items.Values.Sum(item => item.Quantity);
    }
    
    public function IsEmpty() {
        return this.items.Count == 0;
    }
    
    // Invariant enforcement
    private function AssertCanAddItem(product, quantity) {
        if (quantity <= 0 || quantity > MAX_QUANTITY_PER_ITEM) {
            throw InvalidQuantityError(quantity);
        }
        
        if (this.GetItemCount() + quantity > MAX_ITEMS) {
            throw CartFullError(MAX_ITEMS);
        }
        
        if (!product.IsAvailable()) {
            throw ProductNotAvailableError(product.Id);
        }
    }
}

class CartItem {
    private Product product;
    private int quantity;
    
    static function Create(product, quantity) {
        if (quantity <= 0) throw InvalidQuantityError();
        
        item = new CartItem();
        item.product = product;
        item.quantity = quantity;
        return item;
    }
    
    public function IncreaseQuantity(amount) {
        this.quantity += amount;
    }
    
    public function SetQuantity(newQuantity) {
        if (newQuantity <= 0) {
            throw InvalidQuantityError(newQuantity);
        }
        this.quantity = newQuantity;
    }
    
    public function GetSubtotal() {
        return this.product.Price * this.quantity;
    }
}
```

---

## 6. State Machine Pattern for Entities

Use explicit state machines for entities with complex lifecycle rules.

### Order State Machine Example

```pseudo
enum OrderStatus {
    Draft,
    Submitted,
    Approved,
    Shipped,
    Delivered,
    Cancelled,
    Refunded
}

class Order {
    private OrderStatus status;
    private List<StatusTransition> transitionHistory;
    
    // State transition matrix (valid transitions)
    private static ALLOWED_TRANSITIONS = {
        Draft:     [Submitted, Cancelled],
        Submitted: [Approved, Cancelled],
        Approved:  [Shipped, Cancelled],
        Shipped:   [Delivered],
        Delivered: [Refunded],
        Cancelled: [],
        Refunded:  []
    };
    
    // Transition methods with business rules
    public function Submit() {
        this.AssertCanTransitionTo(OrderStatus.Submitted);
        this.AssertHasItems();
        this.AssertHasShippingAddress();
        
        this.TransitionTo(OrderStatus.Submitted);
        this.submittedAt = Now();
        
        this.RecordEvent(new OrderSubmittedEvent(this.id));
    }
    
    public function Approve(approvedBy) {
        this.AssertCanTransitionTo(OrderStatus.Approved);
        this.AssertPaymentReceived();
        
        this.TransitionTo(OrderStatus.Approved);
        this.approvedBy = approvedBy;
        this.approvedAt = Now();
        
        this.RecordEvent(new OrderApprovedEvent(this.id, approvedBy));
    }
    
    public function Ship(trackingNumber, carrier) {
        this.AssertCanTransitionTo(OrderStatus.Shipped);
        this.AssertInventoryReserved();
        
        this.TransitionTo(OrderStatus.Shipped);
        this.trackingNumber = trackingNumber;
        this.carrier = carrier;
        this.shippedAt = Now();
        
        this.RecordEvent(new OrderShippedEvent(
            this.id, 
            trackingNumber, 
            carrier
        ));
    }
    
    public function MarkDelivered() {
        this.AssertCanTransitionTo(OrderStatus.Delivered);
        
        this.TransitionTo(OrderStatus.Delivered);
        this.deliveredAt = Now();
        
        this.RecordEvent(new OrderDeliveredEvent(this.id));
    }
    
    public function Cancel(reason) {
        this.AssertCanTransitionTo(OrderStatus.Cancelled);
        
        // Additional cancellation logic based on current state
        if (this.status == OrderStatus.Approved) {
            this.ReleaseInventory();
        }
        if (this.status == OrderStatus.Shipped) {
            throw CannotCancelShippedOrderError();
        }
        
        this.TransitionTo(OrderStatus.Cancelled);
        this.cancellationReason = reason;
        this.cancelledAt = Now();
        
        this.RecordEvent(new OrderCancelledEvent(this.id, reason));
    }
    
    // Core transition logic
    private function TransitionTo(newStatus) {
        oldStatus = this.status;
        this.status = newStatus;
        
        this.transitionHistory.Add(new StatusTransition(
            from: oldStatus,
            to: newStatus,
            timestamp: Now()
        ));
    }
    
    private function AssertCanTransitionTo(targetStatus) {
        allowedTransitions = ALLOWED_TRANSITIONS[this.status];
        
        if (!allowedTransitions.Contains(targetStatus)) {
            throw InvalidStateTransitionError(
                from: this.status,
                to: targetStatus,
                allowed: allowedTransitions
            );
        }
    }
    
    // Query methods
    public function CanBeCancelled() {
        return ALLOWED_TRANSITIONS[this.status].Contains(OrderStatus.Cancelled);
    }
    
    public function IsFinalState() {
        return this.status in [
            OrderStatus.Delivered,
            OrderStatus.Cancelled,
            OrderStatus.Refunded
        ];
    }
}
```

### Benefits of State Machine Pattern

1. **Explicit Valid Transitions:** Cannot enter invalid states
2. **Centralized Rules:** All transition logic in one place
3. **Audit Trail:** History of state changes
4. **Predictable Behavior:** Clear state diagram
5. **Easy Testing:** Test each transition independently

---

## 7. Balance: Not Everything Needs to Be Rich

### When to Keep Models Anemic

#### A. Data Transfer Objects (DTOs)

**Should Remain Anemic:**

```pseudo
// API Request/Response DTOs
class CreateUserRequest {
    public string Email;
    public string Name;
    public string Password;
}

class UserResponse {
    public int Id;
    public string Email;
    public string Name;
    public DateTime CreatedAt;
}
```

**Rationale:**
- Pure data containers
- Serialization targets
- No business logic needed
- Validation happens elsewhere (domain layer)

---

#### B. Simple Value Objects

**Can Be Simple:**

```pseudo
class Point {
    public readonly int X;
    public readonly int Y;
    
    constructor(x, y) {
        this.X = x;
        this.Y = y;
    }
}

class Color {
    public readonly byte R;
    public readonly byte G;
    public readonly byte B;
    
    constructor(r, g, b) {
        this.R = r;
        this.G = g;
        this.B = b;
    }
}
```

**Rationale:**
- Immutable
- No invariants to enforce
- Mathematical/structural concepts
- No business rules

---

#### C. Read Models / Query DTOs

**Should Remain Anemic:**

```pseudo
class OrderSummary {
    public int OrderId;
    public string CustomerName;
    public decimal Total;
    public string Status;
    public int ItemCount;
}
```

**Rationale:**
- Read-only projections
- Optimized for queries
- Denormalized for performance
- No state changes

---

### When to Enrich Models

| Enrich If... | Keep Anemic If... |
|--------------|-------------------|
| Contains business rules | Pure data transfer |
| Has state transitions | Read-only projection |
| Enforces invariants | DTO for serialization |
| Lifecycle management | Simple value object |
| Complex validation | Configuration object |
| Domain concept | Infrastructure concern |

---

## Decision Tree

```
Does this class represent a domain concept?
├─ NO → Keep anemic (DTO, read model, config)
└─ YES
    └─ Does it have business rules or invariants?
        ├─ NO → Can be simple (but consider future rules)
        └─ YES → Enrich with behavior
            ├─ Add validation
            ├─ Add factory methods
            ├─ Add state transitions
            ├─ Encapsulate fields
            └─ Add computed properties
```

---

## Summary

### Key Principles

1. **Entities should protect their invariants**
2. **Behavior belongs with data**
3. **Make illegal states unrepresentable**
4. **Use factories for complex construction**
5. **State machines for lifecycle management**
6. **Not everything needs to be rich** (DTOs, read models, simple values)

### Migration Strategy

1. Identify core domain entities
2. Find scattered business logic in services
3. Move validation into entity constructors
4. Replace setters with behavior methods
5. Add factory methods for valid construction
6. Implement state machines for lifecycle
7. Keep DTOs and read models anemic

### Anti-Pattern → Pattern Mapping

| Anemic Anti-Pattern | Rich Domain Pattern |
|---------------------|---------------------|
| Public setters | Private fields + behavior methods |
| Service validation | Self-validating entities |
| Manual construction | Factory methods |
| Status string field | State machine with transitions |
| Calculated fields | Computed properties |
| Scattered rules | Encapsulated invariants |

---

## References

- Martin Fowler: [Anemic Domain Model](https://martinfowler.com/bliki/AnemicDomainModel.html)
- Eric Evans: *Domain-Driven Design*
- Vaughn Vernon: *Implementing Domain-Driven Design*
- Related: `learning/best-practices/architecture/domain-driven-design.md`
- Related: `learning/best-practices/code-quality/encapsulation-patterns.md`
