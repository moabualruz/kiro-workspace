# Rust Domain-Driven Design Demo

A comprehensive demonstration of Domain-Driven Design patterns in Rust.

## Architecture

### Value Objects

Immutable objects with no identity:

```rust
pub struct Money {
    pub amount: i64,
    pub currency: Currency,
}

pub struct Email(String);
```

### Entities

Objects with identity that can change:

```rust
pub struct Customer {
    id: CustomerId,
    name: String,
    email: Email,
    balance: Money,
}
```

### Aggregates

Clusters of entities and value objects:

```rust
pub struct Order {
    id: OrderId,
    customer_id: CustomerId,
    items: Vec<OrderItem>,
    total: Money,
    status: OrderStatus,
}
```

### Repositories

Persistence abstraction:

```rust
pub trait CustomerRepository: Send + Sync {
    fn save(&self, customer: &Customer) -> Result<(), DomainError>;
    fn find_by_id(&self, id: CustomerId) -> Result<Customer, DomainError>;
}
```

### Domain Services

Business logic across aggregates:

```rust
pub struct OrderService {
    customer_repo: Arc<dyn CustomerRepository>,
}
```

## Running the Demo

```bash
# Run the main program
cargo run

# Run tests
cargo test
```

## Key Concepts

### Ubiquitous Language

Domain-specific terminology:

- Customer: Person making purchases
- Order: Collection of items to purchase
- Money: Value object with amount and currency
- Email: Value object for contact information

### Bounded Contexts

Clear domain boundaries:

- Customer context: Customer management
- Order context: Order processing
- Payment context: Payment handling

### Invariants

Business rules that must always be true:

```rust
// Money cannot be negative
if amount < 0 {
    return Err(DomainError::InvalidMoney(...));
}

// Order can only be confirmed if pending
if self.status != OrderStatus::Pending {
    return Err(DomainError::InvalidOrder(...));
}
```

### Type-Driven Modeling

Use Rust's type system to enforce domain rules:

```rust
pub struct CustomerId(u64);  // Distinct type
pub struct OrderId(u64);     // Distinct type
```

## Performance Considerations

### Memory

- Value objects: Minimal overhead
- Entities: Proportional to data
- Repositories: Configurable storage

### Execution

- Validation at creation time
- Efficient error handling
- Type-safe operations

## Scalability Patterns

### Event Sourcing

Store domain events instead of state:

```rust
pub enum DomainEvent {
    CustomerCreated { id: CustomerId, name: String },
    OrderPlaced { id: OrderId, total: Money },
}
```

### CQRS

Separate read and write models:

```rust
pub trait CustomerReadModel {
    fn find_by_id(&self, id: CustomerId) -> Option<CustomerDTO>;
}

pub trait CustomerWriteModel {
    fn save(&self, customer: &Customer) -> Result<(), DomainError>;
}
```

## Error Handling

Domain-specific errors:

```rust
pub enum DomainError {
    InvalidMoney(String),
    InvalidEmail(String),
    InvalidCustomer(String),
    InvalidOrder(String),
    InsufficientFunds,
    NotFound,
}
```

## Testing

The project includes tests for:

```bash
cargo test
```

Tests verify:
- Value object validation
- Entity invariants
- Aggregate consistency
- Repository operations
- Domain service logic

## Further Reading

- [Domain-Driven Design](https://www.domainlanguage.com/ddd/)
- [Implementing DDD](https://vaughnvernon.com/implementing-domain-driven-design/)
- [DDD in Rust](https://www.rust-lang.org/)

## License

MIT
