# State Machine Patterns

## Overview

State machines are a powerful pattern for modeling systems with discrete states and well-defined transitions. Rust's type system enables compile-time verification of state transitions, preventing invalid states at compile time rather than runtime. This guide covers enum-based state machines, phantom types, and async state machines.

## Key Concepts

- **State**: A discrete condition or mode of operation
- **Transition**: A change from one state to another
- **Event**: A trigger that causes a state transition
- **Guard**: A condition that must be true for a transition to occur
- **Action**: Code executed during a state transition
- **Phantom Type**: A zero-cost type parameter used to encode state at compile time

## Enum-Based State Machines

### Simple State Enum

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderState {
    Pending,
    Confirmed,
    Shipped,
    Delivered,
    Cancelled,
}

pub struct Order {
    id: OrderId,
    user_id: UserId,
    items: Vec<OrderItem>,
    state: OrderState,
}

impl Order {
    pub fn new(id: OrderId, user_id: UserId) -> Self {
        Order {
            id,
            user_id,
            items: Vec::new(),
            state: OrderState::Pending,
        }
    }

    pub fn confirm(&mut self) -> Result<(), OrderError> {
        match self.state {
            OrderState::Pending => {
                if self.items.is_empty() {
                    return Err(OrderError::EmptyOrder);
                }
                self.state = OrderState::Confirmed;
                Ok(())
            }
            _ => Err(OrderError::InvalidStateTransition),
        }
    }

    pub fn ship(&mut self) -> Result<(), OrderError> {
        match self.state {
            OrderState::Confirmed => {
                self.state = OrderState::Shipped;
                Ok(())
            }
            _ => Err(OrderError::InvalidStateTransition),
        }
    }

    pub fn deliver(&mut self) -> Result<(), OrderError> {
        match self.state {
            OrderState::Shipped => {
                self.state = OrderState::Delivered;
                Ok(())
            }
            _ => Err(OrderError::InvalidStateTransition),
        }
    }

    pub fn cancel(&mut self) -> Result<(), OrderError> {
        match self.state {
            OrderState::Pending | OrderState::Confirmed => {
                self.state = OrderState::Cancelled;
                Ok(())
            }
            _ => Err(OrderError::CannotCancelOrder),
        }
    }
}
```

## Phantom Type Pattern for Type-Safe State Machines

### Encoding State in the Type System

```rust
// Marker types for states
pub struct Pending;
pub struct Confirmed;
pub struct Shipped;
pub struct Delivered;

// Generic Order parameterized by state
pub struct Order<S> {
    id: OrderId,
    user_id: UserId,
    items: Vec<OrderItem>,
    total: Money,
    _state: std::marker::PhantomData<S>,
}

// Only Pending orders can have items added
impl Order<Pending> {
    pub fn new(id: OrderId, user_id: UserId) -> Self {
        Order {
            id,
            user_id,
            items: Vec::new(),
            total: Money::new(0, Currency::USD).unwrap(),
            _state: std::marker::PhantomData,
        }
    }

    pub fn add_item(mut self, item: OrderItem) -> Result<Self, OrderError> {
        self.total = self.total.add(&item.price)?;
        self.items.push(item);
        Ok(self)
    }

    // Transition from Pending to Confirmed
    pub fn confirm(self) -> Result<Order<Confirmed>, OrderError> {
        if self.items.is_empty() {
            return Err(OrderError::EmptyOrder);
        }
        Ok(Order {
            id: self.id,
            user_id: self.user_id,
            items: self.items,
            total: self.total,
            _state: std::marker::PhantomData,
        })
    }
}

// Only Confirmed orders can be shipped
impl Order<Confirmed> {
    pub fn ship(self) -> Order<Shipped> {
        Order {
            id: self.id,
            user_id: self.user_id,
            items: self.items,
            total: self.total,
            _state: std::marker::PhantomData,
        }
    }

    pub fn cancel(self) -> Order<Pending> {
        Order {
            id: self.id,
            user_id: self.user_id,
            items: self.items,
            total: self.total,
            _state: std::marker::PhantomData,
        }
    }
}

// Only Shipped orders can be delivered
impl Order<Shipped> {
    pub fn deliver(self) -> Order<Delivered> {
        Order {
            id: self.id,
            user_id: self.user_id,
            items: self.items,
            total: self.total,
            _state: std::marker::PhantomData,
        }
    }
}

// Usage - type system prevents invalid transitions
let order = Order::new(OrderId(1), UserId(1));
let order = order.add_item(item1)?;
let order = order.add_item(item2)?;
let order = order.confirm()?;  // ✓ Valid transition
let order = order.ship();
let order = order.deliver();

// ❌ This won't compile:
// let order = Order::new(OrderId(1), UserId(1));
// let order = order.ship();  // Error: ship() not available on Order<Pending>
```

### Benefits of Phantom Type Pattern

```rust
// Compile-time safety
pub fn process_confirmed_order(order: &Order<Confirmed>) {
    // This function can only be called with confirmed orders
    // The type system guarantees this at compile time
}

// No runtime overhead
// PhantomData is zero-sized and erased at compile time
assert_eq!(std::mem::size_of::<Order<Pending>>(), std::mem::size_of::<Order<Confirmed>>());
```

## Hierarchical State Machines

### Nested States

```rust
pub enum PaymentState {
    Pending,
    Processing {
        gateway: PaymentGateway,
        transaction_id: String,
    },
    Completed {
        transaction_id: String,
        timestamp: DateTime<Utc>,
    },
    Failed {
        reason: String,
        retry_count: u32,
    },
}

pub struct Payment {
    id: PaymentId,
    amount: Money,
    state: PaymentState,
}

impl Payment {
    pub fn process(&mut self, gateway: PaymentGateway) -> Result<(), PaymentError> {
        match &self.state {
            PaymentState::Pending => {
                self.state = PaymentState::Processing {
                    gateway,
                    transaction_id: generate_transaction_id(),
                };
                Ok(())
            }
            _ => Err(PaymentError::InvalidStateTransition),
        }
    }

    pub fn complete(&mut self, transaction_id: String) -> Result<(), PaymentError> {
        match &self.state {
            PaymentState::Processing { .. } => {
                self.state = PaymentState::Completed {
                    transaction_id,
                    timestamp: Utc::now(),
                };
                Ok(())
            }
            _ => Err(PaymentError::InvalidStateTransition),
        }
    }

    pub fn fail(&mut self, reason: String) -> Result<(), PaymentError> {
        match &self.state {
            PaymentState::Processing { .. } => {
                self.state = PaymentState::Failed {
                    reason,
                    retry_count: 0,
                };
                Ok(())
            }
            PaymentState::Failed { retry_count, .. } if *retry_count < 3 => {
                self.state = PaymentState::Failed {
                    reason,
                    retry_count: retry_count + 1,
                };
                Ok(())
            }
            _ => Err(PaymentError::InvalidStateTransition),
        }
    }
}
```

## Async State Machines

### Async Transitions

```rust
pub struct AsyncOrder<S> {
    id: OrderId,
    user_id: UserId,
    items: Vec<OrderItem>,
    _state: std::marker::PhantomData<S>,
}

impl AsyncOrder<Pending> {
    pub async fn confirm(self) -> Result<AsyncOrder<Confirmed>, OrderError> {
        // Async validation
        validate_inventory(&self.items).await?;
        
        Ok(AsyncOrder {
            id: self.id,
            user_id: self.user_id,
            items: self.items,
            _state: std::marker::PhantomData,
        })
    }
}

impl AsyncOrder<Confirmed> {
    pub async fn ship(self) -> Result<AsyncOrder<Shipped>, OrderError> {
        // Async shipping integration
        notify_warehouse(&self.id).await?;
        
        Ok(AsyncOrder {
            id: self.id,
            user_id: self.user_id,
            items: self.items,
            _state: std::marker::PhantomData,
        })
    }
}

// Usage
let order = AsyncOrder::new(OrderId(1), UserId(1));
let order = order.confirm().await?;
let order = order.ship().await?;
```

### Timeout Handling

```rust
use tokio::time::{timeout, Duration};

pub struct TimeoutOrder<S> {
    id: OrderId,
    created_at: DateTime<Utc>,
    _state: std::marker::PhantomData<S>,
}

impl TimeoutOrder<Pending> {
    pub async fn confirm_with_timeout(self) -> Result<TimeoutOrder<Confirmed>, OrderError> {
        let result = timeout(
            Duration::from_secs(30),
            self.confirm_internal()
        ).await;

        match result {
            Ok(Ok(order)) => Ok(order),
            Ok(Err(e)) => Err(e),
            Err(_) => Err(OrderError::ConfirmationTimeout),
        }
    }

    async fn confirm_internal(self) -> Result<TimeoutOrder<Confirmed>, OrderError> {
        // Confirmation logic
        Ok(TimeoutOrder {
            id: self.id,
            created_at: self.created_at,
            _state: std::marker::PhantomData,
        })
    }
}
```

## State Machine with Guards

### Conditional Transitions

```rust
pub struct GuardedOrder<S> {
    id: OrderId,
    user_id: UserId,
    items: Vec<OrderItem>,
    total: Money,
    _state: std::marker::PhantomData<S>,
}

impl GuardedOrder<Pending> {
    pub fn confirm(self) -> Result<GuardedOrder<Confirmed>, OrderError> {
        // Guard: Order must have items
        if self.items.is_empty() {
            return Err(OrderError::EmptyOrder);
        }

        // Guard: Total must be positive
        if self.total.amount <= 0 {
            return Err(OrderError::InvalidTotal);
        }

        Ok(GuardedOrder {
            id: self.id,
            user_id: self.user_id,
            items: self.items,
            total: self.total,
            _state: std::marker::PhantomData,
        })
    }
}

impl GuardedOrder<Confirmed> {
    pub fn ship(self) -> Result<GuardedOrder<Shipped>, OrderError> {
        // Guard: All items must be in stock
        if !all_items_in_stock(&self.items) {
            return Err(OrderError::OutOfStock);
        }

        Ok(GuardedOrder {
            id: self.id,
            user_id: self.user_id,
            items: self.items,
            total: self.total,
            _state: std::marker::PhantomData,
        })
    }
}
```

## State Machine with Actions

### Side Effects During Transitions

```rust
pub trait StateAction {
    async fn execute(&self) -> Result<()>;
}

pub struct SendConfirmationEmail {
    user_email: Email,
    order_id: OrderId,
}

impl StateAction for SendConfirmationEmail {
    async fn execute(&self) -> Result<()> {
        // Send email
        println!("Sending confirmation to {}", self.user_email.0);
        Ok(())
    }
}

pub struct NotifyWarehouse {
    order_id: OrderId,
}

impl StateAction for NotifyWarehouse {
    async fn execute(&self) -> Result<()> {
        // Notify warehouse
        println!("Notifying warehouse for order {}", self.order_id.0);
        Ok(())
    }
}

pub struct ActionOrder<S> {
    id: OrderId,
    user_id: UserId,
    items: Vec<OrderItem>,
    _state: std::marker::PhantomData<S>,
}

impl ActionOrder<Pending> {
    pub async fn confirm(self) -> Result<ActionOrder<Confirmed>, OrderError> {
        let action = SendConfirmationEmail {
            user_email: Email::new("user@example.com".to_string())?,
            order_id: self.id,
        };
        action.execute().await?;

        Ok(ActionOrder {
            id: self.id,
            user_id: self.user_id,
            items: self.items,
            _state: std::marker::PhantomData,
        })
    }
}

impl ActionOrder<Confirmed> {
    pub async fn ship(self) -> Result<ActionOrder<Shipped>, OrderError> {
        let action = NotifyWarehouse {
            order_id: self.id,
        };
        action.execute().await?;

        Ok(ActionOrder {
            id: self.id,
            user_id: self.user_id,
            items: self.items,
            _state: std::marker::PhantomData,
        })
    }
}
```

## Best Practices

1. **Use Phantom Types for Safety**: Encode state in the type system when possible
2. **Keep States Simple**: Each state should have a clear, focused meaning
3. **Document Transitions**: Clearly document valid state transitions
4. **Test All Paths**: Test all valid and invalid state transitions
5. **Use Enums for Simple Cases**: Use enums for simple state machines
6. **Use Phantom Types for Complex Cases**: Use phantom types for compile-time safety
7. **Handle Timeouts**: Always handle timeouts in async state machines
8. **Implement Guards**: Validate preconditions before transitions

## Common Pitfalls

- **Over-Complication**: Don't create state machines for simple problems
- **Type Complexity**: Phantom type state machines can become complex; keep them focused
- **Missing Transitions**: Document all valid transitions; test edge cases
- **Ignoring Timeouts**: Always handle timeouts in async state machines
- **Circular Transitions**: Avoid circular state transitions; use events instead

## Related Topics

- [Domain-Driven Design](./domain-driven-design.md) - State machines for aggregates
- [Command Bus](./command-bus.md) - Commands triggering state transitions
- [Async Concurrency](../best-practices/async-concurrency.md) - Async state transitions

