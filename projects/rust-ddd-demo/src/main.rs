use rust_ddd_demo::{
    Currency, Customer, Email, Money, Order, OrderItem, OrderService, InMemoryCustomerRepository,
    CustomerRepository,
};
use std::sync::Arc;

fn main() {
    println!("=== Domain-Driven Design Demo ===\n");

    // Create repository
    let repo: Arc<dyn CustomerRepository> = Arc::new(InMemoryCustomerRepository::new());

    // Create customer
    println!("Creating customer...");
    let email = Email::new("alice@example.com".to_string()).expect("Invalid email");
    let mut customer = Customer::new(1, "Alice".to_string(), email).expect("Invalid customer");

    // Deposit money
    println!("Depositing $100.00...");
    let deposit = Money::new(10000, Currency::USD).expect("Invalid money");
    customer.deposit(deposit).expect("Deposit failed");
    println!("Balance: ${:.2}", customer.balance().amount as f64 / 100.0);

    // Save customer
    repo.save(&customer).expect("Save failed");

    // Create order
    println!("\nCreating order...");
    let mut order = Order::new(1, 1).expect("Invalid order");

    // Add items
    println!("Adding items...");
    let item1 = OrderItem {
        product_id: 1,
        quantity: 2,
        price: Money::new(2500, Currency::USD).expect("Invalid money"),
    };
    order.add_item(item1).expect("Add item failed");

    let item2 = OrderItem {
        product_id: 2,
        quantity: 1,
        price: Money::new(3000, Currency::USD).expect("Invalid money"),
    };
    order.add_item(item2).expect("Add item failed");

    println!("Order total: ${:.2}", order.total().amount as f64 / 100.0);

    // Place order
    println!("\nPlacing order...");
    let service = OrderService::new(repo);
    match service.place_order(&mut order, customer.id()) {
        Ok(_) => {
            println!("Order confirmed!");
            println!("Order status: {:?}", order.status());
        }
        Err(e) => println!("Order failed: {}", e),
    }

    println!("\n=== Demo Complete ===");
}
