//! Template generation benchmark
//!
//! Measures the time to generate code from templates.
//! This benchmark tests the performance of template rendering with placeholder substitution.

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use workspace_tools::infrastructure::generation::{Template, TemplateContext, TemplateRenderer};
use std::collections::HashMap;

/// Create a representative template for benchmarking
fn create_sample_template() -> Template {
    let content = r#"
/// {{NamePascal}} entity
///
/// Represents a {{name}} in the system.
/// This entity is responsible for managing {{name}} data and operations.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct {{NamePascal}} {
    /// Unique identifier
    pub id: String,

    /// Entity name
    pub name: String,

    /// Entity description
    pub description: Option<String>,

    /// Creation timestamp
    pub created_at: DateTime<Utc>,

    /// Last update timestamp
    pub updated_at: DateTime<Utc>,

    /// Entity status
    pub status: {{NamePascal}}Status,

    /// Additional metadata
    pub metadata: HashMap<String, serde_json::Value>,
}

impl {{NamePascal}} {
    /// Create a new {{name}}
    pub fn new(name: impl Into<String>) -> Self {
        let now = Utc::now();
        {{NamePascal}} {
            id: uuid::Uuid::new_v4().to_string(),
            name: name.into(),
            description: None,
            created_at: now,
            updated_at: now,
            status: {{NamePascal}}Status::Active,
            metadata: HashMap::new(),
        }
    }

    /// Get the {{name}} ID
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Get the {{name}} name
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Update the {{name}} description
    pub fn set_description(&mut self, description: impl Into<String>) {
        self.description = Some(description.into());
        self.updated_at = Utc::now();
    }

    /// Mark {{name}} as inactive
    pub fn deactivate(&mut self) {
        self.status = {{NamePascal}}Status::Inactive;
        self.updated_at = Utc::now();
    }
}

/// {{NamePascal}} status enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum {{NamePascal}}Status {
    /// Active status
    Active,

    /// Inactive status
    Inactive,

    /// Archived status
    Archived,
}

impl Display for {{NamePascal}}Status {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            {{NamePascal}}Status::Active => write!(f, "Active"),
            {{NamePascal}}Status::Inactive => write!(f, "Inactive"),
            {{NamePascal}}Status::Archived => write!(f, "Archived"),
        }
    }
}
"#;

    let mut template = Template::new(
        "entity_template",
        "1.0.0",
        content,
        "entity",
    );

    template.required_placeholders = vec![
        "NamePascal".to_string(),
        "name".to_string(),
    ];

    template
}

/// Create representative template context for benchmarking
fn create_sample_context() -> TemplateContext {
    let mut variables = HashMap::new();
    variables.insert("NamePascal".to_string(), "User".to_string());
    variables.insert("name".to_string(), "user".to_string());
    variables.insert("nameCamel".to_string(), "user".to_string());
    variables.insert("name_snake".to_string(), "user".to_string());

    TemplateContext::new().with_variables(variables)
}

/// Benchmark template rendering with placeholder substitution
fn template_generation_benchmark(c: &mut Criterion) {
    let template = black_box(create_sample_template());
    let context = black_box(create_sample_context());

    c.bench_function("core_template_generation_simple", |b| {
        b.iter(|| {
            TemplateRenderer::render(&template, &context)
        });
    });

    // Benchmark with larger template (multiple entities)
    let mut large_content = String::new();
    for i in 0..10 {
        large_content.push_str(&format!(
            "// Entity {}\npub struct Entity{} {{\n    pub id: String,\n    pub name: {{name}},\n}}\n\n",
            i, i
        ));
    }

    let mut large_template = Template::new(
        "large_entity_template",
        "1.0.0",
        large_content,
        "entity",
    );
    large_template.required_placeholders = vec!["name".to_string()];

    let large_template = black_box(large_template);

    c.bench_function("core_template_generation_large", |b| {
        b.iter(|| {
            TemplateRenderer::render(&large_template, &context)
        });
    });
}

criterion_group!(benches, template_generation_benchmark);
criterion_main!(benches);
