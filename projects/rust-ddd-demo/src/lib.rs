//! Domain-Driven Design (DDD) Demo
//!
//! This library demonstrates DDD patterns in Rust.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use thiserror::Error;

// ============================================================================
// VALUE OBJECTS - Immutable, no identity
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Money {
    pub amount: i64,  // in cents
    pub currency: Currency,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Currency {
    USD,
    EUR,
}

impl Money {
    pub fn new(amount: i64, currency: Currency) -> Result<Self, DomainError> {
        if amount < 0 {
            return Err(DomainError::InvalidMoney("Amount cannot be negative".to_string()));
        }
        Ok(Self { amount, currency })
    }

    pub fn add(&self, other: &Money) -> Result<Money, DomainError> {
        if self.currency != other.currency {
            return Err(DomainError::InvalidMoney(
                "Cannot add different currencies".to_string(),
            ));
        }
        Money::new(self.amount + other.amount, self.currency)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Email(String);

impl Email {
    pub fn new(email: String) -> Result<Self, DomainError> {
        if !email.contains('@') {
            return Err(DomainError::InvalidEmail("Invalid email format".to_string()));
        }
        Ok(Self(email))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

// ============================================================================
// ENTITIES - Have identity, mutable
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Customer {
    id: CustomerId,
    name: String,
    email: Email,
    balance: Money,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CustomerId(u64);

impl Customer {
    pub fn new(id: u64, name: String, email: Email) -> Result<Self, DomainError> {
        if name.is_empty() {
            return Err(DomainError::InvalidCustomer("Name cannot be empty".to_string()));
        }
        Ok(Self {
            id: CustomerId(id),
            name,
            email,
            balance: Money::new(0, Currency::USD)?,
        })
    }

    pub fn id(&self) -> CustomerId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn email(&self) -> &Email {
        &self.email
    }

    pub fn balance(&self) -> Money {
        self.balance
    }

    pub fn deposit(&mut self, amount: Money) -> Result<(), DomainError> {
        self.balance = self.balance.add(&amount)?;
        Ok(())
    }

    pub fn withdraw(&mut self, amount: Money) -> Result<(), DomainError> {
        if self.balance.amount < amount.amount {
            return Err(DomainError::InsufficientFunds);
        }
        self.balance = Money::new(self.balance.amount - amount.amount, self.balance.currency)?;
        Ok(())
    }
}

// ============================================================================
// AGGREGATES - Cluster of entities and value objects
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Order {
    id: OrderId,
    customer_id: CustomerId,
    items: Vec<OrderItem>,
    total: Money,
    status: OrderStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct OrderId(u64);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderItem {
    pub product_id: u64,
    pub quantity: u32,
    pub price: Money,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OrderStatus {
    Pending,
    Confirmed,
    Shipped,
    Delivered,
}

impl Order {
    pub fn new(id: u64, customer_id: u64) -> Result<Self, DomainError> {
        Ok(Self {
            id: OrderId(id),
            customer_id: CustomerId(customer_id),
            items: Vec::new(),
            total: Money::new(0, Currency::USD)?,
            status: OrderStatus::Pending,
        })
    }

    pub fn add_item(&mut self, item: OrderItem) -> Result<(), DomainError> {
        if self.status != OrderStatus::Pending {
            return Err(DomainError::InvalidOrder(
                "Cannot add items to non-pending order".to_string(),
            ));
        }
        self.items.push(item.clone());
        self.total = self.total.add(&item.price)?;
        Ok(())
    }

    pub fn confirm(&mut self) -> Result<(), DomainError> {
        if self.status != OrderStatus::Pending {
            return Err(DomainError::InvalidOrder(
                "Order is not pending".to_string(),
            ));
        }
        self.status = OrderStatus::Confirmed;
        Ok(())
    }

    pub fn total(&self) -> Money {
        self.total
    }

    pub fn status(&self) -> OrderStatus {
        self.status
    }
}

// ============================================================================
// REPOSITORIES - Persistence abstraction
// ============================================================================

#[derive(Error, Debug)]
pub enum DomainError {
    #[error("Invalid money: {0}")]
    InvalidMoney(String),
    #[error("Invalid email: {0}")]
    InvalidEmail(String),
    #[error("Invalid customer: {0}")]
    InvalidCustomer(String),
    #[error("Invalid order: {0}")]
    InvalidOrder(String),
    #[error("Insufficient funds")]
    InsufficientFunds,
    #[error("Not found")]
    NotFound,
}

pub trait CustomerRepository: Send + Sync {
    fn save(&self, customer: &Customer) -> Result<(), DomainError>;
    fn find_by_id(&self, id: CustomerId) -> Result<Customer, DomainError>;
}

pub struct InMemoryCustomerRepository {
    customers: Arc<Mutex<HashMap<CustomerId, Customer>>>,
}

impl InMemoryCustomerRepository {
    pub fn new() -> Self {
        Self {
            customers: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

impl Default for InMemoryCustomerRepository {
    fn default() -> Self {
        Self::new()
    }
}

impl CustomerRepository for InMemoryCustomerRepository {
    fn save(&self, customer: &Customer) -> Result<(), DomainError> {
        let mut customers = self.customers.lock().unwrap();
        customers.insert(customer.id(), customer.clone());
        Ok(())
    }

    fn find_by_id(&self, id: CustomerId) -> Result<Customer, DomainError> {
        let customers = self.customers.lock().unwrap();
        customers.get(&id).cloned().ok_or(DomainError::NotFound)
    }
}

// ============================================================================
// DOMAIN SERVICES - Business logic across aggregates
// ============================================================================

pub struct OrderService {
    customer_repo: Arc<dyn CustomerRepository>,
}

impl OrderService {
    pub fn new(customer_repo: Arc<dyn CustomerRepository>) -> Self {
        Self { customer_repo }
    }

    pub fn place_order(
        &self,
        order: &mut Order,
        customer_id: CustomerId,
    ) -> Result<(), DomainError> {
        let customer = self.customer_repo.find_by_id(customer_id)?;

        if customer.balance().amount < order.total().amount {
            return Err(DomainError::InsufficientFunds);
        }

        order.confirm()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_money_creation() {
        let money = Money::new(100, Currency::USD);
        assert!(money.is_ok());
    }

    #[test]
    fn test_money_addition() {
        let m1 = Money::new(100, Currency::USD).unwrap();
        let m2 = Money::new(50, Currency::USD).unwrap();
        let result = m1.add(&m2).unwrap();
        assert_eq!(result.amount, 150);
    }

    #[test]
    fn test_email_validation() {
        let email = Email::new("test@example.com".to_string());
        assert!(email.is_ok());

        let invalid = Email::new("invalid".to_string());
        assert!(invalid.is_err());
    }

    #[test]
    fn test_customer_creation() {
        let email = Email::new("alice@example.com".to_string()).unwrap();
        let customer = Customer::new(1, "Alice".to_string(), email);
        assert!(customer.is_ok());
    }

    #[test]
    fn test_customer_deposit() {
        let email = Email::new("bob@example.com".to_string()).unwrap();
        let mut customer = Customer::new(1, "Bob".to_string(), email).unwrap();

        let money = Money::new(100, Currency::USD).unwrap();
        customer.deposit(money).unwrap();

        assert_eq!(customer.balance().amount, 100);
    }

    #[test]
    fn test_order_creation() {
        let order = Order::new(1, 1);
        assert!(order.is_ok());
    }
}
