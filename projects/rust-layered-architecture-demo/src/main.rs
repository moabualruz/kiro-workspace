use rust_layered_architecture_demo::{
    CreateUserRequest, InMemoryUserRepository, UserApi, UserService,
};
use std::sync::Arc;

fn main() {
    println!("=== Layered Architecture Demo ===\n");

    // Infrastructure layer
    let repository = Arc::new(InMemoryUserRepository::new());

    // Application layer
    let service = UserService::new(repository);

    // Interface layer
    let api = UserApi::new(service);

    // Create users
    println!("Creating users...");
    let req1 = CreateUserRequest {
        id: 1,
        name: "Alice".to_string(),
        email: "alice@example.com".to_string(),
    };

    match api.create_user(req1) {
        Ok(user) => println!("  Created: {} ({})", user.name, user.email),
        Err(e) => println!("  Error: {}", e),
    }

    let req2 = CreateUserRequest {
        id: 2,
        name: "Bob".to_string(),
        email: "bob@example.com".to_string(),
    };

    match api.create_user(req2) {
        Ok(user) => println!("  Created: {} ({})", user.name, user.email),
        Err(e) => println!("  Error: {}", e),
    }

    // List users
    println!("\nListing all users:");
    match api.list_users() {
        Ok(users) => {
            for user in users {
                println!("  - {} ({})", user.name, user.email);
            }
        }
        Err(e) => println!("  Error: {}", e),
    }

    // Get specific user
    println!("\nGetting user 1:");
    match api.get_user(1) {
        Ok(user) => println!("  Found: {} ({})", user.name, user.email),
        Err(e) => println!("  Error: {}", e),
    }

    // Delete user
    println!("\nDeleting user 2...");
    match api.delete_user(2) {
        Ok(_) => println!("  Deleted successfully"),
        Err(e) => println!("  Error: {}", e),
    }

    // List users again
    println!("\nListing users after deletion:");
    match api.list_users() {
        Ok(users) => {
            for user in users {
                println!("  - {} ({})", user.name, user.email);
            }
        }
        Err(e) => println!("  Error: {}", e),
    }

    println!("\n=== Demo Complete ===");
}
