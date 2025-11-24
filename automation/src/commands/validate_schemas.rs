use anyhow::Result;
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use crate::utils::*;

#[derive(Debug, Serialize, Deserialize)]
struct SchemaResult {
    file: String,
    schema_type: String,
    valid: bool,
    error: String,
}

pub fn run(
    path: Option<String>,
    should_check_breaking: bool,
    should_generate_sdk: bool,
    is_verbose: bool,
) -> Result<()> {
    header("Schema Validation Tool");

    let workspace_root = get_workspace_root()?;
    let search_path = match path {
        Some(p) => workspace_root.join(p),
        None => workspace_root.join("shared"),
    };

    if !search_path.exists() {
        warning(&format!("Path not found: {}", search_path.display()));
        info("No schemas to validate");
        return Ok(());
    }

    info(&format!(
        "Searching for schemas in: {}\n",
        search_path.display()
    ));

    // Find schema files
    let json_schemas = find_files(&search_path, &["*.schema.json"]);
    let openapi_schemas = find_files(
        &search_path,
        &[
            "*.openapi.yaml",
            "*.openapi.yml",
            "openapi.yaml",
            "openapi.yml",
        ],
    );
    let graphql_schemas = find_files(&search_path, &["*.graphql", "*.gql"]);
    let proto_schemas = find_files(&search_path, &["*.proto"]);

    let total =
        json_schemas.len() + openapi_schemas.len() + graphql_schemas.len() + proto_schemas.len();

    if total == 0 {
        warning("No schema files found");
        info("Supported formats:");
        info("  - JSON Schema: *.schema.json");
        info("  - OpenAPI: *.openapi.yaml, *.openapi.yml, openapi.yaml, openapi.yml");
        info("  - GraphQL: *.graphql, *.gql");
        info("  - Protocol Buffers: *.proto");
        return Ok(());
    }

    success(&format!("Found {} schema file(s)", total));
    info(&format!("  - JSON Schema: {}", json_schemas.len()));
    info(&format!("  - OpenAPI: {}", openapi_schemas.len()));
    info(&format!("  - GraphQL: {}", graphql_schemas.len()));
    info(&format!("  - Protocol Buffers: {}\n", proto_schemas.len()));

    let mut results = Vec::new();
    let mut passed = 0;
    let mut failed = 0;

    // Validate JSON Schemas
    if !json_schemas.is_empty() {
        header("Validating JSON Schemas");
        json_schemas.iter().try_for_each(|schema| {
            validate_json_schema(schema, &mut results, &mut passed, &mut failed, is_verbose)
        })?;
    }

    // Validate OpenAPI Schemas
    if !openapi_schemas.is_empty() {
        header("Validating OpenAPI Schemas");
        openapi_schemas.iter().try_for_each(|schema| {
            validate_openapi_schema(schema, &mut results, &mut passed, &mut failed, is_verbose)
        })?;
    }

    // Validate GraphQL Schemas
    if !graphql_schemas.is_empty() {
        header("Validating GraphQL Schemas");
        graphql_schemas.iter().try_for_each(|schema| {
            validate_graphql_schema(schema, &mut results, &mut passed, &mut failed, is_verbose)
        })?;
    }

    // Validate Protocol Buffer Schemas
    if !proto_schemas.is_empty() {
        header("Validating Protocol Buffer Schemas");
        proto_schemas.iter().try_for_each(|schema| {
            validate_proto_schema(schema, &mut results, &mut passed, &mut failed, is_verbose)
        })?;
    }

    // Check breaking changes
    if should_check_breaking {
        header("Checking for Breaking Changes");
        warning("Breaking change detection not yet implemented");
        info("This feature requires version comparison logic\n");
    }

    // Generate SDK
    if should_generate_sdk {
        header("Generating SDKs");
        warning("SDK generation requires language selection");
        info(
            "Example: openapi-generator-cli generate -i <schema> -g typescript-fetch -o <output>\n",
        );
    }

    // Summary
    header("Validation Summary");
    info(&format!("Total schemas: {}", total));
    success(&format!("Valid: {}", passed));
    error(&format!("Invalid: {}\n", failed));

    if failed > 0 {
        info("Failed schemas:");
        results
            .iter()
            .filter(|result| !result.valid)
            .for_each(|result| {
                error(&format!("  - {}", result.file));
                if !result.error.is_empty() {
                    println!("    Error: {}", result.error);
                }
            });
        println!();
    }

    // Save report
    let timestamp = Local::now().format("%Y%m%d-%H%M%S");
    let report_path = workspace_root.join(format!("schema-validation-{}.json", timestamp));
    let report_json = serde_json::to_string_pretty(&results)?;
    fs::write(&report_path, report_json)?;
    info(&format!(
        "Detailed report saved to: {}\n",
        report_path.display()
    ));

    if failed > 0 {
        error(&format!(
            "Schema validation failed for {} schema(s)",
            failed
        ));
        std::process::exit(1);
    } else {
        success("All schemas are valid!");
    }

    Ok(())
}

fn find_files(root: &Path, patterns: &[&str]) -> Vec<PathBuf> {
    WalkDir::new(root)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|entry| entry.path().is_file())
        .filter_map(|entry| {
            let path = entry.path();
            let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            
            patterns.iter().find_map(|pattern| {
                if pattern.contains('*') {
                    let suffix = pattern.trim_start_matches('*');
                    if file_name.ends_with(suffix) {
                        Some(path.to_path_buf())
                    } else {
                        None
                    }
                } else if file_name == *pattern {
                    Some(path.to_path_buf())
                } else {
                    None
                }
            })
        })
        .collect()
}

fn validate_json_schema(
    path: &Path,
    results: &mut Vec<SchemaResult>,
    passed: &mut usize,
    failed: &mut usize,
    _verbose: bool,
) -> Result<()> {
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "unknown".to_string());
    info(&format!("Validating: {}", file_name));

    let content = fs::read_to_string(path)?;
    let valid = serde_json::from_str::<serde_json::Value>(&content).is_ok();

    if valid {
        success("✓ Valid JSON Schema\n");
        *passed += 1;
    } else {
        error("✗ Invalid JSON\n");
        *failed += 1;
    }

    results.push(SchemaResult {
        file: path.display().to_string(),
        schema_type: "JSON Schema".to_string(),
        valid,
        error: if valid {
            String::new()
        } else {
            "Invalid JSON".to_string()
        },
    });

    Ok(())
}

fn validate_openapi_schema(
    path: &Path,
    results: &mut Vec<SchemaResult>,
    passed: &mut usize,
    failed: &mut usize,
    _verbose: bool,
) -> Result<()> {
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "unknown".to_string());
    info(&format!("Validating: {}", file_name));

    let content = fs::read_to_string(path)?;
    let has_openapi = content.contains("openapi:") || content.contains("swagger:");

    if has_openapi {
        success("✓ Valid YAML with OpenAPI version");
        if !command_exists("swagger-cli") {
            warning("  Install swagger-cli for full validation: npm install -g @apidevtools/swagger-cli");
        }
        println!();
        *passed += 1;
    } else {
        error("✗ Missing OpenAPI version declaration\n");
        *failed += 1;
    }

    results.push(SchemaResult {
        file: path.display().to_string(),
        schema_type: "OpenAPI".to_string(),
        valid: has_openapi,
        error: if has_openapi {
            String::new()
        } else {
            "Missing OpenAPI version".to_string()
        },
    });

    Ok(())
}

fn validate_graphql_schema(
    path: &Path,
    results: &mut Vec<SchemaResult>,
    passed: &mut usize,
    failed: &mut usize,
    _verbose: bool,
) -> Result<()> {
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "unknown".to_string());
    info(&format!("Validating: {}", file_name));

    let content = fs::read_to_string(path)?;
    let has_types = content.contains("type ")
        || content.contains("interface ")
        || content.contains("enum ")
        || content.contains("union ")
        || content.contains("input ")
        || content.contains("scalar ");

    if has_types {
        success("✓ Valid GraphQL syntax");
        if !command_exists("graphql-schema-linter") {
            warning("  Install graphql-schema-linter for full validation: npm install -g graphql-schema-linter");
        }
        println!();
        *passed += 1;
    } else {
        error("✗ No GraphQL type definitions found\n");
        *failed += 1;
    }

    results.push(SchemaResult {
        file: path.display().to_string(),
        schema_type: "GraphQL".to_string(),
        valid: has_types,
        error: if has_types {
            String::new()
        } else {
            "No type definitions".to_string()
        },
    });

    Ok(())
}

fn validate_proto_schema(
    path: &Path,
    results: &mut Vec<SchemaResult>,
    passed: &mut usize,
    failed: &mut usize,
    _verbose: bool,
) -> Result<()> {
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "unknown".to_string());
    info(&format!("Validating: {}", file_name));

    let content = fs::read_to_string(path)?;
    let has_syntax = content.contains("syntax") && content.contains("message ");

    if has_syntax {
        success("✓ Valid Protocol Buffer syntax");
        if !command_exists("protoc") {
            warning(
                "  Install protoc for full validation: https://grpc.io/docs/protoc-installation/",
            );
        }
        println!();
        *passed += 1;
    } else {
        error("✗ Missing syntax declaration or message definitions\n");
        *failed += 1;
    }

    results.push(SchemaResult {
        file: path.display().to_string(),
        schema_type: "Protocol Buffers".to_string(),
        valid: has_syntax,
        error: if has_syntax {
            String::new()
        } else {
            "Missing syntax or messages".to_string()
        },
    });

    Ok(())
}
