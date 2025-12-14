use anyhow::{Context, Result};
use dialoguer::{Input, Select};
use std::fs;
use std::sync::Arc;

use crate::core::abstractions::CodeGenerator;
use crate::utils::*;

/// Generate command handler with dependency injection
pub struct GenerateCommandHandler {
    /// Code generator service
    code_generator: Arc<dyn CodeGenerator>,
}

impl GenerateCommandHandler {
    /// Create a new generate command handler with injected code generator
    pub fn new(code_generator: Arc<dyn CodeGenerator>) -> Self {
        Self { code_generator }
    }

    /// Get the code generator service
    pub fn code_generator(&self) -> Arc<dyn CodeGenerator> {
        Arc::clone(&self.code_generator)
    }
}

pub fn run(
    template: Option<String>,
    language: Option<String>,
    name: Option<String>,
    output: Option<String>,
    should_print: bool,
) -> Result<()> {
    header("Template Generation Tool");

    let workspace_root = get_workspace_root()?;
    let templates_dir = workspace_root.join("templates");

    if !templates_dir.exists() {
        error(&format!(
            "Templates directory not found: {}",
            templates_dir.display()
        ));
        return Ok(());
    }

    // Discover templates
    let all_templates: Vec<_> = fs::read_dir(&templates_dir)?
        .filter_map(|e| e.ok())
        .filter(|category| category.path().is_dir())
        .flat_map(|category| {
            let category_name = category.file_name().to_string_lossy().to_string();
            fs::read_dir(category.path())
                .ok()
                .into_iter()
                .flat_map(move |entries| {
                    let category_name = category_name.clone();
                    entries
                        .filter_map(|e| e.ok())
                        .filter(|template_dir| template_dir.path().is_dir())
                        .map(move |template_dir| {
                            let template_name =
                                template_dir.file_name().to_string_lossy().to_string();
                            (
                                format!("{}/{}", category_name, template_name),
                                template_dir.path(),
                            )
                        })
                })
        })
        .collect();

    if all_templates.is_empty() {
        error("No templates found");
        return Ok(());
    }

    // Select template
    let (template_type, template_path) = match template {
        Some(t) => {
            let found = all_templates
                .iter()
                .find(|(name, _)| name == &t)
                .context("Template not found")?;
            (found.0.clone(), found.1.clone())
        },
        None => {
            let items: Vec<String> = all_templates
                .iter()
                .map(|(name, _)| name)
                .cloned()
                .collect();
            let selection = Select::new()
                .with_prompt("Select template type")
                .items(&items)
                .interact()?;
            all_templates[selection].clone()
        },
    };

    success(&format!("Selected template: {}", template_type));

    // Discover template files
    let template_files: Vec<_> = fs::read_dir(&template_path)?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_file())
        .filter(|e| {
            matches!(
                e.path().extension().and_then(|s| s.to_str()),
                Some("kt" | "php" | "rs" | "go" | "ts" | "py" | "java" | "dart")
            )
        })
        .collect();

    if template_files.is_empty() {
        error("No template files found");
        return Ok(());
    }

    // Select language
    let (lang, template_file) = match language {
        Some(l) => {
            let ext = match l.to_lowercase().as_str() {
                "kotlin" => "kt",
                "php" => "php",
                "rust" => "rs",
                "go" => "go",
                "typescript" => "ts",
                "python" => "py",
                "java" => "java",
                "dart" => "dart",
                _ => &l,
            };

            let file = template_files
                .iter()
                .find(|f| f.path().extension().and_then(|s| s.to_str()) == Some(ext))
                .context("No template found for language")?;

            (l, file.path())
        },
        None => {
            let items: Vec<String> = template_files
                .iter()
                .map(|f| {
                    let path = f.path();
                    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");
                    match ext {
                        "kt" => "Kotlin",
                        "php" => "PHP",
                        "rs" => "Rust",
                        "go" => "Go",
                        "ts" => "TypeScript",
                        "py" => "Python",
                        "java" => "Java",
                        "dart" => "Dart",
                        _ => ext,
                    }
                    .to_string()
                })
                .collect();

            let selection = Select::new()
                .with_prompt("Select language")
                .items(&items)
                .interact()?;

            (items[selection].clone(), template_files[selection].path())
        },
    };

    success(&format!("Selected language: {}", lang));

    // Get name
    let entity_name = match name {
        Some(n) => n,
        None => Input::<String>::new()
            .with_prompt("Enter name (e.g., User, CreateUser, UserRepository)")
            .interact_text()?,
    };

    success(&format!("Name: {}", entity_name));

    // Generate name variations
    let placeholders = generate_name_variations(&entity_name);

    // Read template
    let template_content = fs::read_to_string(&template_file)?;

    // Replace placeholders
    let mut generated_content = template_content;
    for (placeholder, value) in &placeholders {
        generated_content = generated_content.replace(placeholder, value);
    }

    // Handle output
    if should_print {
        info("\nGenerated code:");
        info("===============");
        println!("{}", generated_content);
        info("===============");
    } else {
        let output_path = match output {
            Some(o) => workspace_root.join(o),
            None => {
                let path_str = Input::<String>::new()
                    .with_prompt("Enter output path (relative to workspace root)")
                    .interact_text()?;
                workspace_root.join(path_str)
            },
        };

        // Create directory if needed
        if let Some(parent) = output_path.parent() {
            fs::create_dir_all(parent)?;
        }

        fs::write(&output_path, generated_content)?;
        let relative_path = output_path
            .strip_prefix(&workspace_root)
            .unwrap_or(&output_path);
        success(&format!("✓ Generated file: {}", relative_path.display()));
    }

    header("Template generation complete!");
    info(&format!("Template: {}", template_type));
    info(&format!("Language: {}", lang));
    info(&format!("Name: {}\n", entity_name));

    Ok(())
}
