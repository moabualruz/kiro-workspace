//! Code generation benchmark
//!
//! Measures the time to generate code output from templates and patterns.
//! This benchmark tests the performance of the code generation pipeline.

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use workspace_tools::infrastructure::generation::{Template, TemplateContext, TemplateRenderer};
use std::collections::HashMap;

/// Generate a simple code file from template
fn generate_simple_code(template: &Template, context: &TemplateContext) -> Result<String, String> {
    TemplateRenderer::render(template, context)
        .map_err(|e| format!("Generation error: {:?}", e))
}

/// Generate multiple code files from templates
fn generate_multiple_files(
    templates: &[Template],
    context: &TemplateContext,
) -> Result<Vec<String>, String> {
    templates
        .iter()
        .map(|template| generate_simple_code(template, context))
        .collect()
}

/// Create entity template
fn create_entity_template() -> Template {
    let content = r#"
/// {{NamePascal}} entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct {{NamePascal}} {
    pub id: String,
    pub name: String,
    pub created_at: DateTime<Utc>,
}

impl {{NamePascal}} {
    pub fn new(name: impl Into<String>) -> Self {
        {{NamePascal}} {
            id: uuid::Uuid::new_v4().to_string(),
            name: name.into(),
            created_at: Utc::now(),
        }
    }
}
"#;

    let mut template = Template::new(
        "entity",
        "1.0.0",
        content,
        "entity",
    );
    template.required_placeholders = vec!["NamePascal".to_string()];
    template
}

/// Create repository template
fn create_repository_template() -> Template {
    let content = r#"
/// {{NamePascal}} repository trait
pub trait {{NamePascal}}Repository {
    fn get(&self, id: &str) -> Result<{{NamePascal}}, String>;
    fn create(&mut self, item: {{NamePascal}}) -> Result<String, String>;
    fn update(&mut self, item: {{NamePascal}}) -> Result<(), String>;
    fn delete(&mut self, id: &str) -> Result<(), String>;
    fn list(&self) -> Result<Vec<{{NamePascal}}>>, String>;
}

/// In-memory {{NamePascal}} repository implementation
pub struct In{{NamePascal}}Repository {
    items: HashMap<String, {{NamePascal}}>,
}

impl In{{NamePascal}}Repository {
    pub fn new() -> Self {
        In{{NamePascal}}Repository {
            items: HashMap::new(),
        }
    }
}

impl {{NamePascal}}Repository for In{{NamePascal}}Repository {
    fn get(&self, id: &str) -> Result<{{NamePascal}}, String> {
        self.items.get(id).cloned()
            .ok_or_else(|| format!("{{NamePascal}} not found: {}", id))
    }

    fn create(&mut self, item: {{NamePascal}}) -> Result<String, String> {
        let id = item.id.clone();
        self.items.insert(id.clone(), item);
        Ok(id)
    }

    fn update(&mut self, item: {{NamePascal}}) -> Result<(), String> {
        if self.items.contains_key(&item.id) {
            self.items.insert(item.id.clone(), item);
            Ok(())
        } else {
            Err(format!("{{NamePascal}} not found: {}", item.id))
        }
    }

    fn delete(&mut self, id: &str) -> Result<(), String> {
        self.items.remove(id)
            .ok_or_else(|| format!("{{NamePascal}} not found: {}", id))
            .map(|_| ())
    }

    fn list(&self) -> Result<Vec<{{NamePascal}}>>, String> {
        Ok(self.items.values().cloned().collect())
    }
}
"#;

    let mut template = Template::new(
        "repository",
        "1.0.0",
        content,
        "repository",
    );
    template.required_placeholders = vec!["NamePascal".to_string()];
    template
}

/// Create service template
fn create_service_template() -> Template {
    let content = r#"
/// {{NamePascal}} service
pub struct {{NamePascal}}Service {
    repository: Box<dyn {{NamePascal}}Repository>,
}

impl {{NamePascal}}Service {
    pub fn new(repository: Box<dyn {{NamePascal}}Repository>) -> Self {
        {{NamePascal}}Service { repository }
    }

    pub fn get_{{name}}(&self, id: &str) -> Result<{{NamePascal}}, String> {
        self.repository.get(id)
    }

    pub fn create_{{name}}(&mut self, {{name}}: {{NamePascal}}) -> Result<String, String> {
        self.repository.create({{name}})
    }

    pub fn update_{{name}}(&mut self, {{name}}: {{NamePascal}}) -> Result<(), String> {
        self.repository.update({{name}})
    }

    pub fn delete_{{name}}(&mut self, id: &str) -> Result<(), String> {
        self.repository.delete(id)
    }

    pub fn list_{{name_plural}}(&self) -> Result<Vec<{{NamePascal}}>>, String> {
        self.repository.list()
    }
}
"#;

    let mut template = Template::new(
        "service",
        "1.0.0",
        content,
        "service",
    );
    template.required_placeholders = vec!["NamePascal".to_string(), "name".to_string()];
    template
}

/// Create representative context
fn create_context() -> TemplateContext {
    let mut variables = HashMap::new();
    variables.insert("NamePascal".to_string(), "User".to_string());
    variables.insert("name".to_string(), "user".to_string());
    variables.insert("name_plural".to_string(), "users".to_string());

    TemplateContext::new().with_variables(variables)
}

/// Benchmark code generation
fn code_generation_benchmark(c: &mut Criterion) {
    let entity_template = black_box(create_entity_template());
    let repository_template = black_box(create_repository_template());
    let service_template = black_box(create_service_template());
    let context = black_box(create_context());

    c.bench_function("core_generation_entity", |b| {
        b.iter(|| {
            generate_simple_code(&entity_template, &context)
        });
    });

    c.bench_function("core_generation_repository", |b| {
        b.iter(|| {
            generate_simple_code(&repository_template, &context)
        });
    });

    c.bench_function("core_generation_service", |b| {
        b.iter(|| {
            generate_simple_code(&service_template, &context)
        });
    });

    // Benchmark generating multiple files
    let templates = vec![
        entity_template.clone(),
        repository_template.clone(),
        service_template.clone(),
    ];

    c.bench_function("core_generation_multiple_files", |b| {
        b.iter(|| {
            generate_multiple_files(&templates, &context)
        });
    });

    // Benchmark with different contexts
    let mut contexts = vec![];
    for i in 0..5 {
        let mut vars = HashMap::new();
        vars.insert("NamePascal".to_string(), format!("Entity{}", i));
        vars.insert("name".to_string(), format!("entity{}", i));
        vars.insert("name_plural".to_string(), format!("entities{}", i));
        contexts.push(TemplateContext::new().with_variables(vars));
    }

    c.bench_function("core_generation_multiple_contexts", |b| {
        b.iter(|| {
            contexts
                .iter()
                .map(|ctx| generate_simple_code(&entity_template, ctx))
                .collect::<Result<Vec<_>, _>>()
        });
    });
}

criterion_group!(benches, code_generation_benchmark);
criterion_main!(benches);
