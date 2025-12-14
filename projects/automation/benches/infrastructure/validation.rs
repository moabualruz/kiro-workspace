//! Standards validation benchmark
//!
//! Measures the time to validate code against standards.
//! This benchmark tests the performance of standards validation operations.

use criterion::{black_box, criterion_group, criterion_main, Criterion};

/// Create sample code for validation
fn create_sample_code() -> String {
    r#"
/// User entity
///
/// Represents a user in the system.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub name: String,
    pub email: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl User {
    /// Create a new user
    pub fn new(name: impl Into<String>, email: impl Into<String>) -> Self {
        let now = Utc::now();
        User {
            id: uuid::Uuid::new_v4().to_string(),
            name: name.into(),
            email: email.into(),
            created_at: now,
            updated_at: now,
        }
    }

    /// Get the user ID
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Get the user name
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Get the user email
    pub fn email(&self) -> &str {
        &self.email
    }

    /// Update the user name
    pub fn set_name(&mut self, name: impl Into<String>) {
        self.name = name.into();
        self.updated_at = Utc::now();
    }

    /// Update the user email
    pub fn set_email(&mut self, email: impl Into<String>) {
        self.email = email.into();
        self.updated_at = Utc::now();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_creation() {
        let user = User::new("John Doe", "john@example.com");
        assert_eq!(user.name(), "John Doe");
        assert_eq!(user.email(), "john@example.com");
    }

    #[test]
    fn test_user_update_name() {
        let mut user = User::new("John Doe", "john@example.com");
        user.set_name("Jane Doe");
        assert_eq!(user.name(), "Jane Doe");
    }

    #[test]
    fn test_user_update_email() {
        let mut user = User::new("John Doe", "john@example.com");
        user.set_email("jane@example.com");
        assert_eq!(user.email(), "jane@example.com");
    }
}
"#
    .to_string()
}

/// Benchmark standards validation
fn standards_validation_benchmark(c: &mut Criterion) {
    let code = black_box(create_sample_code());

    c.bench_function("infrastructure_standards_validation_simple", |b| {
        b.iter(|| {
            // Simulate standards validation by checking code length and structure
            let lines: Vec<&str> = code.lines().collect();
            let has_docs = code.contains("///");
            let has_tests = code.contains("#[test]");
            (lines.len(), has_docs, has_tests)
        });
    });

    // Benchmark with larger code sample (multiple entities)
    let mut large_code = String::new();
    for i in 0..10 {
        large_code.push_str(&format!(
            "/// Entity {}\npub struct Entity{} {{\n    pub id: String,\n    pub name: String,\n}}\n\n",
            i, i
        ));
    }

    let large_code = black_box(large_code);

    c.bench_function("infrastructure_standards_validation_large", |b| {
        b.iter(|| {
            // Simulate standards validation on larger code
            let lines: Vec<&str> = large_code.lines().collect();
            let has_docs = large_code.contains("///");
            let has_tests = large_code.contains("#[test]");
            (lines.len(), has_docs, has_tests)
        });
    });
}

criterion_group!(benches, standards_validation_benchmark);
criterion_main!(benches);
