//! Pattern extraction benchmark
//!
//! Measures the time to extract patterns from input code.
//! This benchmark tests the performance of pattern recognition and extraction.

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use regex::Regex;

/// Extract struct patterns from Rust code
fn extract_struct_patterns(code: &str) -> Vec<String> {
    let struct_regex = Regex::new(r"pub\s+struct\s+(\w+)\s*\{").unwrap();
    struct_regex
        .captures_iter(code)
        .filter_map(|cap| cap.get(1).map(|m| m.as_str().to_string()))
        .collect()
}

/// Extract function patterns from Rust code
fn extract_function_patterns(code: &str) -> Vec<String> {
    let fn_regex = Regex::new(r"pub\s+(?:async\s+)?fn\s+(\w+)\s*\(").unwrap();
    fn_regex
        .captures_iter(code)
        .filter_map(|cap| cap.get(1).map(|m| m.as_str().to_string()))
        .collect()
}

/// Extract trait patterns from Rust code
fn extract_trait_patterns(code: &str) -> Vec<String> {
    let trait_regex = Regex::new(r"pub\s+trait\s+(\w+)").unwrap();
    trait_regex
        .captures_iter(code)
        .filter_map(|cap| cap.get(1).map(|m| m.as_str().to_string()))
        .collect()
}

/// Create representative code sample for pattern extraction
fn create_sample_code() -> String {
    r#"
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use std::collections::HashMap;

/// User entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub name: String,
    pub email: String,
    pub created_at: DateTime<Utc>,
}

/// Product entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Product {
    pub id: String,
    pub name: String,
    pub price: f64,
    pub inventory: i32,
}

/// Order entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Order {
    pub id: String,
    pub user_id: String,
    pub items: Vec<OrderItem>,
    pub total: f64,
    pub created_at: DateTime<Utc>,
}

/// Order item
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderItem {
    pub product_id: String,
    pub quantity: i32,
    pub price: f64,
}

/// User repository trait
pub trait UserRepository {
    fn get_user(&self, id: &str) -> Result<User, String>;
    fn create_user(&mut self, user: User) -> Result<String, String>;
    fn update_user(&mut self, user: User) -> Result<(), String>;
    fn delete_user(&mut self, id: &str) -> Result<(), String>;
}

/// Product repository trait
pub trait ProductRepository {
    fn get_product(&self, id: &str) -> Result<Product, String>;
    fn list_products(&self) -> Result<Vec<Product>, String>;
    fn create_product(&mut self, product: Product) -> Result<String, String>;
}

/// Order service
pub struct OrderService {
    user_repo: Box<dyn UserRepository>,
    product_repo: Box<dyn ProductRepository>,
}

impl OrderService {
    pub fn new(
        user_repo: Box<dyn UserRepository>,
        product_repo: Box<dyn ProductRepository>,
    ) -> Self {
        OrderService {
            user_repo,
            product_repo,
        }
    }

    pub fn create_order(&self, user_id: &str, items: Vec<OrderItem>) -> Result<Order, String> {
        let user = self.user_repo.get_user(user_id)?;
        let total = items.iter().map(|item| item.price * item.quantity as f64).sum();

        Ok(Order {
            id: uuid::Uuid::new_v4().to_string(),
            user_id: user.id,
            items,
            total,
            created_at: Utc::now(),
        })
    }

    pub async fn process_order(&self, order: &Order) -> Result<(), String> {
        // Process order asynchronously
        Ok(())
    }

    pub fn get_order_total(&self, order: &Order) -> f64 {
        order.total
    }
}

/// User service
pub struct UserService {
    repository: Box<dyn UserRepository>,
}

impl UserService {
    pub fn new(repository: Box<dyn UserRepository>) -> Self {
        UserService { repository }
    }

    pub fn get_user(&self, id: &str) -> Result<User, String> {
        self.repository.get_user(id)
    }

    pub fn create_user(&mut self, name: String, email: String) -> Result<String, String> {
        let user = User {
            id: uuid::Uuid::new_v4().to_string(),
            name,
            email,
            created_at: Utc::now(),
        };
        self.repository.create_user(user)
    }
}
"#.to_string()
}

/// Benchmark pattern extraction from code
fn pattern_extraction_benchmark(c: &mut Criterion) {
    let code = black_box(create_sample_code());

    c.bench_function("core_pattern_extraction_structs", |b| {
        b.iter(|| {
            extract_struct_patterns(&code)
        });
    });

    c.bench_function("core_pattern_extraction_functions", |b| {
        b.iter(|| {
            extract_function_patterns(&code)
        });
    });

    c.bench_function("core_pattern_extraction_traits", |b| {
        b.iter(|| {
            extract_trait_patterns(&code)
        });
    });

    // Benchmark combined pattern extraction
    c.bench_function("core_pattern_extraction_combined", |b| {
        b.iter(|| {
            let structs = extract_struct_patterns(&code);
            let functions = extract_function_patterns(&code);
            let traits = extract_trait_patterns(&code);
            (structs, functions, traits)
        });
    });

    // Benchmark with larger code sample (repeated)
    let mut large_code = String::new();
    for i in 0..10 {
        large_code.push_str(&format!(
            "pub struct Entity{} {{ pub id: String, pub name: String }}\n",
            i
        ));
        large_code.push_str(&format!(
            "pub fn process_entity{}(entity: &Entity{}) {{}}\n",
            i, i
        ));
    }

    let large_code = black_box(large_code);

    c.bench_function("core_pattern_extraction_large", |b| {
        b.iter(|| {
            let structs = extract_struct_patterns(&large_code);
            let functions = extract_function_patterns(&large_code);
            (structs, functions)
        });
    });
}

criterion_group!(benches, pattern_extraction_benchmark);
criterion_main!(benches);
