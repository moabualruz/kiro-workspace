//! Metadata processing benchmark
//!
//! Measures the time to process metadata.
//! This benchmark tests the performance of metadata extraction and processing operations.

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use std::collections::HashMap;

/// Create representative metadata for benchmarking
fn create_sample_metadata() -> HashMap<String, String> {
    let mut metadata = HashMap::new();
    metadata.insert("name".to_string(), "test-project".to_string());
    metadata.insert("version".to_string(), "1.0.0".to_string());
    metadata.insert("description".to_string(), "A test project".to_string());
    metadata.insert("author".to_string(), "Test Author".to_string());
    metadata.insert("license".to_string(), "MIT".to_string());
    metadata.insert(
        "repository".to_string(),
        "https://github.com/test/repo".to_string(),
    );
    metadata.insert("homepage".to_string(), "https://example.com".to_string());
    metadata.insert(
        "documentation".to_string(),
        "https://docs.example.com".to_string(),
    );
    metadata.insert(
        "keywords".to_string(),
        "test,benchmark,performance".to_string(),
    );
    metadata.insert("categories".to_string(), "development-tools".to_string());
    metadata
}

/// Create sample code for metadata extraction
fn create_sample_code_with_metadata() -> String {
    r#"
/// User entity
///
/// Represents a user in the system.
/// 
/// # Examples
///
/// ```
/// let user = User::new("John Doe", "john@example.com");
/// assert_eq!(user.name(), "John Doe");
/// ```
///
/// # Panics
///
/// Panics if the email is invalid.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    /// Unique identifier
    pub id: String,

    /// User name
    pub name: String,

    /// User email
    pub email: String,

    /// Creation timestamp
    pub created_at: DateTime<Utc>,

    /// Last update timestamp
    pub updated_at: DateTime<Utc>,
}

impl User {
    /// Create a new user
    ///
    /// # Arguments
    ///
    /// * `name` - The user's name
    /// * `email` - The user's email address
    ///
    /// # Returns
    ///
    /// A new User instance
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

/// Benchmark metadata processing
fn metadata_processing_benchmark(c: &mut Criterion) {
    let metadata = black_box(create_sample_metadata());

    c.bench_function("infrastructure_metadata_processing_simple", |b| {
        b.iter(|| {
            // Simulate metadata processing by iterating and collecting
            metadata
                .iter()
                .map(|(k, v)| (k.len(), v.len()))
                .collect::<Vec<_>>()
        });
    });

    // Benchmark with larger metadata (more fields)
    let mut large_metadata = HashMap::new();
    for i in 0..50 {
        large_metadata.insert(format!("field_{}", i), format!("value_{}", i));
    }

    let large_metadata = black_box(large_metadata);

    c.bench_function("infrastructure_metadata_processing_large", |b| {
        b.iter(|| {
            // Simulate metadata processing on larger dataset
            large_metadata
                .iter()
                .map(|(k, v)| (k.len(), v.len()))
                .collect::<Vec<_>>()
        });
    });
}

/// Benchmark metadata extraction from code
fn metadata_extraction_benchmark(c: &mut Criterion) {
    let code = black_box(create_sample_code_with_metadata());

    c.bench_function("infrastructure_metadata_extraction_simple", |b| {
        b.iter(|| {
            // Simulate metadata extraction by finding doc comments
            let doc_count = code.matches("///").count();
            let example_count = code.matches("# Examples").count();
            (doc_count, example_count)
        });
    });

    // Benchmark with larger code sample (multiple entities with metadata)
    let mut large_code = String::new();
    for i in 0..10 {
        large_code.push_str(&format!(
            r#"
/// Entity {}
///
/// This is entity number {}.
/// It has comprehensive documentation.
///
/// # Examples
///
/// ```
/// let entity = Entity{}::new();
/// ```
pub struct Entity{} {{
    pub id: String,
    pub name: String,
}}

"#,
            i, i, i, i
        ));
    }

    let large_code = black_box(large_code);

    c.bench_function("infrastructure_metadata_extraction_large", |b| {
        b.iter(|| {
            // Simulate metadata extraction on larger code
            let doc_count = large_code.matches("///").count();
            let example_count = large_code.matches("# Examples").count();
            (doc_count, example_count)
        });
    });
}

criterion_group!(
    benches,
    metadata_processing_benchmark,
    metadata_extraction_benchmark
);
criterion_main!(benches);
