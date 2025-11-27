//! Full generation pipeline benchmark
//!
//! Measures the time for the complete end-to-end generation pipeline.
//! This includes template loading, pattern extraction, and code generation.

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use workspace_tools::infrastructure::generation::{Template, TemplateContext, TemplateRenderer};
use regex::Regex;
use std::collections::HashMap;

/// Simulate full generation pipeline
struct GenerationPipeline;

impl GenerationPipeline {
    /// Execute full generation pipeline
    fn execute(
        input_code: &str,
        templates: &[Template],
        context: &TemplateContext,
    ) -> Result<Vec<String>, String> {
        // Step 1: Extract patterns from input
        let _patterns = Self::extract_patterns(input_code)?;

        // Step 2: Render templates with context
        let generated_files = templates
            .iter()
            .map(|template| {
                TemplateRenderer::render(template, context)
                    .map_err(|e| format!("Render error: {:?}", e))
            })
            .collect::<Result<Vec<_>, _>>()?;

        // Step 3: Validate generated code
        Self::validate_generated_code(&generated_files)?;

        Ok(generated_files)
    }

    /// Extract patterns from input code
    fn extract_patterns(code: &str) -> Result<Vec<String>, String> {
        let struct_regex = Regex::new(r"pub\s+struct\s+(\w+)")
            .map_err(|e| format!("Regex error: {}", e))?;
        let patterns: Vec<String> = struct_regex
            .captures_iter(code)
            .filter_map(|cap| cap.get(1).map(|m| m.as_str().to_string()))
            .collect();
        Ok(patterns)
    }

    /// Validate generated code
    fn validate_generated_code(files: &[String]) -> Result<(), String> {
        for file in files {
            if file.is_empty() {
                return Err("Generated file is empty".to_string());
            }
            if !file.contains("pub") {
                return Err("Generated file missing public items".to_string());
            }
        }
        Ok(())
    }
}

/// Create comprehensive templates for pipeline
fn create_pipeline_templates() -> Vec<Template> {
    vec![
        create_entity_template(),
        create_repository_template(),
        create_service_template(),
        create_dto_template(),
        create_error_template(),
    ]
}

fn create_entity_template() -> Template {
    let content = r#"
/// {{NamePascal}} entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct {{NamePascal}} {
    pub id: String,
    pub name: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl {{NamePascal}} {
    pub fn new(name: impl Into<String>) -> Self {
        let now = Utc::now();
        {{NamePascal}} {
            id: uuid::Uuid::new_v4().to_string(),
            name: name.into(),
            created_at: now,
            updated_at: now,
        }
    }
}
"#;

    let mut template = Template::new("entity", "1.0.0", content, "entity");
    template.required_placeholders = vec!["NamePascal".to_string()];
    template
}

fn create_repository_template() -> Template {
    let content = r#"
pub trait {{NamePascal}}Repository {
    fn get(&self, id: &str) -> Result<{{NamePascal}}, String>;
    fn create(&mut self, item: {{NamePascal}}) -> Result<String, String>;
    fn update(&mut self, item: {{NamePascal}}) -> Result<(), String>;
    fn delete(&mut self, id: &str) -> Result<(), String>;
    fn list(&self) -> Result<Vec<{{NamePascal}}>>, String>;
}
"#;

    let mut template = Template::new("repository", "1.0.0", content, "repository");
    template.required_placeholders = vec!["NamePascal".to_string()];
    template
}

fn create_service_template() -> Template {
    let content = r#"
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
}
"#;

    let mut template = Template::new("service", "1.0.0", content, "service");
    template.required_placeholders = vec!["NamePascal".to_string(), "name".to_string()];
    template
}

fn create_dto_template() -> Template {
    let content = r#"
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct {{NamePascal}}Dto {
    pub id: String,
    pub name: String,
}

impl From<{{NamePascal}}> for {{NamePascal}}Dto {
    fn from(item: {{NamePascal}}) -> Self {
        {{NamePascal}}Dto {
            id: item.id,
            name: item.name,
        }
    }
}
"#;

    let mut template = Template::new("dto", "1.0.0", content, "dto");
    template.required_placeholders = vec!["NamePascal".to_string()];
    template
}

fn create_error_template() -> Template {
    let content = r#"
#[derive(Debug, thiserror::Error)]
pub enum {{NamePascal}}Error {
    #[error("{{NamePascal}} not found: {0}")]
    NotFound(String),

    #[error("{{NamePascal}} already exists: {0}")]
    AlreadyExists(String),

    #[error("Invalid {{name}}: {0}")]
    Invalid(String),

    #[error("Database error: {0}")]
    DatabaseError(String),
}
"#;

    let mut template = Template::new("error", "1.0.0", content, "error");
    template.required_placeholders = vec!["NamePascal".to_string(), "name".to_string()];
    template
}

/// Create sample input code
fn create_sample_input_code() -> String {
    r#"
pub struct User {
    pub id: String,
    pub name: String,
}

pub struct Product {
    pub id: String,
    pub name: String,
}

pub struct Order {
    pub id: String,
    pub user_id: String,
}
"#.to_string()
}

/// Create representative context
fn create_context() -> TemplateContext {
    let mut variables = HashMap::new();
    variables.insert("NamePascal".to_string(), "User".to_string());
    variables.insert("name".to_string(), "user".to_string());

    TemplateContext::new().with_variables(variables)
}

/// Benchmark full generation pipeline
fn full_generation_pipeline_benchmark(c: &mut Criterion) {
    let input_code = black_box(create_sample_input_code());
    let templates = black_box(create_pipeline_templates());
    let context = black_box(create_context());

    c.bench_function("core_pipeline_full_generation", |b| {
        b.iter(|| {
            GenerationPipeline::execute(&input_code, &templates, &context)
        });
    });

    // Benchmark with larger input
    let mut large_input = String::new();
    for i in 0..20 {
        large_input.push_str(&format!(
            "pub struct Entity{} {{ pub id: String, pub name: String }}\n",
            i
        ));
    }
    let large_input = black_box(large_input);

    c.bench_function("core_pipeline_large_input", |b| {
        b.iter(|| {
            GenerationPipeline::execute(&large_input, &templates, &context)
        });
    });

    // Benchmark with multiple contexts
    let mut contexts = vec![];
    for i in 0..5 {
        let mut vars = HashMap::new();
        vars.insert("NamePascal".to_string(), format!("Entity{}", i));
        vars.insert("name".to_string(), format!("entity{}", i));
        contexts.push(TemplateContext::new().with_variables(vars));
    }

    c.bench_function("core_pipeline_multiple_contexts", |b| {
        b.iter(|| {
            contexts
                .iter()
                .map(|ctx| GenerationPipeline::execute(&input_code, &templates, ctx))
                .collect::<Result<Vec<_>, _>>()
        });
    });
}

criterion_group!(benches, full_generation_pipeline_benchmark);
criterion_main!(benches);
