use anyhow::{anyhow, Result};
use serde_json::Value;
use std::fs;

use crate::utils::*;

pub async fn execute(tool: &str, params: Value) -> Result<Value> {
    // Validate tool name
    if tool.is_empty() {
        return Err(anyhow!("Tool name cannot be empty"));
    }

    // Validate params is an object
    if !params.is_object() && !params.is_null() {
        return Err(anyhow!("Tool parameters must be an object"));
    }

    match tool {
        "discover_projects" => discover_projects_tool(params).await,
        "list_boilerplates" => list_boilerplates_tool(params).await,
        "list_templates" => list_templates_tool(params).await,
        "scaffold" => scaffold_tool(params).await,
        "generate" => generate_tool(params).await,
        "test" => test_tool(params).await,
        "lint" => lint_tool(params).await,
        "validate_schemas" => validate_schemas_tool(params).await,
        _ => Err(anyhow!("Unknown tool: '{}'. Available tools: discover_projects, list_boilerplates, list_templates, scaffold, generate, test, lint, validate_schemas", tool)),
    }
}

async fn discover_projects_tool(params: Value) -> Result<Value> {
    let filter = params
        .get("filter")
        .and_then(|v| v.as_str())
        .map(String::from);

    let workspace_root = get_workspace_root()?;
    let projects_dir = workspace_root.join("projects");

    if !projects_dir.exists() {
        return Ok(serde_json::json!({
            "projects": [],
            "message": "No projects directory found"
        }));
    }

    let mut projects = discover_projects(&projects_dir)?;
    projects = filter_projects(projects, filter);

    let project_list: Vec<_> = projects
        .iter()
        .map(|p| {
            serde_json::json!({
                "name": p.name,
                "path": p.path.display().to_string(),
                "type": p.project_type.as_str()
            })
        })
        .collect();

    Ok(serde_json::json!({
        "projects": project_list,
        "count": project_list.len()
    }))
}

async fn list_boilerplates_tool(_params: Value) -> Result<Value> {
    let workspace_root = get_workspace_root()?;
    let boilerplates_dir = workspace_root.join("boilerplates");

    if !boilerplates_dir.exists() {
        return Ok(serde_json::json!({
            "boilerplates": [],
            "message": "No boilerplates directory found"
        }));
    }

    let boilerplates: Vec<_> = fs::read_dir(&boilerplates_dir)?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .filter(|e| e.file_name() != ".gitkeep")
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();

    Ok(serde_json::json!({
        "boilerplates": boilerplates,
        "count": boilerplates.len()
    }))
}

async fn list_templates_tool(params: Value) -> Result<Value> {
    let category_filter = params.get("category").and_then(|v| v.as_str());

    let workspace_root = get_workspace_root()?;
    let templates_dir = workspace_root.join("templates");

    if !templates_dir.exists() {
        return Ok(serde_json::json!({
            "templates": [],
            "message": "No templates directory found"
        }));
    }

    let mut templates = Vec::new();

    for category in fs::read_dir(&templates_dir)?.filter_map(|e| e.ok()) {
        if !category.path().is_dir() {
            continue;
        }

        let category_name = category.file_name().to_string_lossy().to_string();

        if let Some(filter) = category_filter {
            if category_name != filter {
                continue;
            }
        }

        for template_dir in fs::read_dir(category.path())?.filter_map(|e| e.ok()) {
            if !template_dir.path().is_dir() {
                continue;
            }

            let template_name = template_dir.file_name().to_string_lossy().to_string();

            // Find available languages
            let languages: Vec<_> = fs::read_dir(template_dir.path())?
                .filter_map(|e| e.ok())
                .filter(|e| e.path().is_file())
                .filter_map(|e| {
                    e.path().extension().and_then(|ext| {
                        let ext_str = ext.to_str()?;
                        match ext_str {
                            "kt" => Some("Kotlin"),
                            "php" => Some("PHP"),
                            "rs" => Some("Rust"),
                            "go" => Some("Go"),
                            "ts" => Some("TypeScript"),
                            "py" => Some("Python"),
                            "java" => Some("Java"),
                            "dart" => Some("Dart"),
                            _ => None,
                        }
                    })
                })
                .map(String::from)
                .collect();

            templates.push(serde_json::json!({
                "category": category_name,
                "name": template_name,
                "full_name": format!("{}/{}", category_name, template_name),
                "languages": languages
            }));
        }
    }

    Ok(serde_json::json!({
        "templates": templates,
        "count": templates.len()
    }))
}

async fn scaffold_tool(params: Value) -> Result<Value> {
    let name = params
        .get("name")
        .and_then(|v| v.as_str())
        .map(String::from);
    let technology = params
        .get("technology")
        .and_then(|v| v.as_str())
        .map(String::from);
    let location = params
        .get("location")
        .and_then(|v| v.as_str())
        .map(String::from);
    let skip_deps = params
        .get("skip_deps")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let skip_tests = params
        .get("skip_tests")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    // Validate required parameters using pattern matching
    match (&name, &technology) {
        (None, _) => {
            return Err(anyhow!(
                "Missing required parameter 'name': Project name (kebab-case recommended)"
            ));
        },
        (_, None) => {
            return Err(anyhow!(
                "Missing required parameter 'technology': Technology/boilerplate to use"
            ));
        },
        _ => {},
    }

    crate::commands::scaffold::run(name, technology, location, skip_deps, skip_tests)?;

    Ok(serde_json::json!({
        "success": true,
        "message": "Project scaffolded successfully"
    }))
}

async fn generate_tool(params: Value) -> Result<Value> {
    let template = params
        .get("template")
        .and_then(|v| v.as_str())
        .map(String::from);
    let language = params
        .get("language")
        .and_then(|v| v.as_str())
        .map(String::from);
    let name = params
        .get("name")
        .and_then(|v| v.as_str())
        .map(String::from);
    let output = params
        .get("output")
        .and_then(|v| v.as_str())
        .map(String::from);

    // Validate required parameters using pattern matching
    match (&template, &language, &name) {
        (None, _, _) => {
            return Err(anyhow!(
                "Missing required parameter 'template': Template type (e.g., 'domain/entity')"
            ));
        },
        (_, None, _) => {
            return Err(anyhow!(
                "Missing required parameter 'language': Target language"
            ));
        },
        (_, _, None) => {
            return Err(anyhow!(
                "Missing required parameter 'name': Name for the generated code"
            ));
        },
        _ => {},
    }

    crate::commands::generate::run(template, language, name, output, false)?;

    Ok(serde_json::json!({
        "success": true,
        "message": "Code generated successfully"
    }))
}

async fn test_tool(params: Value) -> Result<Value> {
    let filter = params
        .get("filter")
        .and_then(|v| v.as_str())
        .map(String::from);
    let verbose = params
        .get("verbose")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let stop_on_failure = params
        .get("stop_on_failure")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    crate::commands::test::run(filter, verbose, stop_on_failure)?;

    Ok(serde_json::json!({
        "success": true,
        "message": "Tests completed"
    }))
}

async fn lint_tool(params: Value) -> Result<Value> {
    let filter = params
        .get("filter")
        .and_then(|v| v.as_str())
        .map(String::from);
    let fix = params.get("fix").and_then(|v| v.as_bool()).unwrap_or(false);
    let verbose = params
        .get("verbose")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let stop_on_failure = params
        .get("stop_on_failure")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    crate::commands::lint::run(filter, fix, verbose, stop_on_failure)?;

    Ok(serde_json::json!({
        "success": true,
        "message": "Linting completed"
    }))
}

async fn validate_schemas_tool(params: Value) -> Result<Value> {
    let path = params
        .get("path")
        .and_then(|v| v.as_str())
        .map(String::from);
    let check_breaking = params
        .get("check_breaking")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let generate_sdk = params
        .get("generate_sdk")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let verbose = params
        .get("verbose")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    crate::commands::validate_schemas::run(path, check_breaking, generate_sdk, verbose)?;

    Ok(serde_json::json!({
        "success": true,
        "message": "Schema validation completed"
    }))
}
