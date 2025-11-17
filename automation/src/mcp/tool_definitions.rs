use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Represents a tool definition with metadata and schemas
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolDefinition {
    pub name: String,
    pub description: String,
    pub category: String,
    pub version: String,
    pub input_schema: Value,
    pub output_schema: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub examples: Option<Vec<ToolExample>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolExample {
    pub description: String,
    pub input: Value,
    pub output: Value,
}

/// Get all tool definitions
pub fn get_all_tools() -> Vec<ToolDefinition> {
    vec![
        discover_projects_tool(),
        list_boilerplates_tool(),
        list_templates_tool(),
        scaffold_tool(),
        generate_tool(),
        test_tool(),
        lint_tool(),
        validate_schemas_tool(),
    ]
}

/// Get a specific tool definition by name
pub fn get_tool(name: &str) -> Option<ToolDefinition> {
    get_all_tools().into_iter().find(|t| t.name == name)
}

fn discover_projects_tool() -> ToolDefinition {
    ToolDefinition {
        name: "discover_projects".to_string(),
        description: "Discover all projects in the workspace".to_string(),
        category: "project".to_string(),
        version: "1.0.0".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "filter": {
                    "type": "string",
                    "description": "Filter projects by name pattern"
                }
            },
            "additionalProperties": false
        }),
        output_schema: json!({
            "type": "object",
            "properties": {
                "projects": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "name": { "type": "string" },
                            "path": { "type": "string" },
                            "type": { "type": "string" }
                        },
                        "required": ["name", "path", "type"]
                    }
                },
                "count": { "type": "integer" }
            },
            "required": ["projects", "count"]
        }),
        examples: Some(vec![
            ToolExample {
                description: "Discover all projects".to_string(),
                input: json!({}),
                output: json!({
                    "projects": [
                        {
                            "name": "my-api",
                            "path": "projects/my-api",
                            "type": "application"
                        }
                    ],
                    "count": 1
                }),
            }
        ]),
    }
}

fn list_boilerplates_tool() -> ToolDefinition {
    ToolDefinition {
        name: "list_boilerplates".to_string(),
        description: "List all available boilerplates".to_string(),
        category: "generation".to_string(),
        version: "1.0.0".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {},
            "additionalProperties": false
        }),
        output_schema: json!({
            "type": "object",
            "properties": {
                "boilerplates": {
                    "type": "array",
                    "items": { "type": "string" }
                },
                "count": { "type": "integer" }
            },
            "required": ["boilerplates", "count"]
        }),
        examples: Some(vec![
            ToolExample {
                description: "List all boilerplates".to_string(),
                input: json!({}),
                output: json!({
                    "boilerplates": ["nestjs-service", "react-app"],
                    "count": 2
                }),
            }
        ]),
    }
}

fn list_templates_tool() -> ToolDefinition {
    ToolDefinition {
        name: "list_templates".to_string(),
        description: "List all available templates".to_string(),
        category: "generation".to_string(),
        version: "1.0.0".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "category": {
                    "type": "string",
                    "description": "Filter by category (e.g., 'domain', 'application')"
                }
            },
            "additionalProperties": false
        }),
        output_schema: json!({
            "type": "object",
            "properties": {
                "templates": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "category": { "type": "string" },
                            "name": { "type": "string" },
                            "full_name": { "type": "string" },
                            "languages": {
                                "type": "array",
                                "items": { "type": "string" }
                            }
                        },
                        "required": ["category", "name", "full_name", "languages"]
                    }
                },
                "count": { "type": "integer" }
            },
            "required": ["templates", "count"]
        }),
        examples: Some(vec![
            ToolExample {
                description: "List all templates".to_string(),
                input: json!({}),
                output: json!({
                    "templates": [
                        {
                            "category": "domain",
                            "name": "entity",
                            "full_name": "domain/entity",
                            "languages": ["TypeScript", "Python"]
                        }
                    ],
                    "count": 1
                }),
            }
        ]),
    }
}

fn scaffold_tool() -> ToolDefinition {
    ToolDefinition {
        name: "scaffold".to_string(),
        description: "Scaffold a new project from a boilerplate".to_string(),
        category: "project".to_string(),
        version: "1.0.0".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "name": {
                    "type": "string",
                    "description": "Project name (kebab-case recommended)"
                },
                "technology": {
                    "type": "string",
                    "description": "Technology/boilerplate to use"
                },
                "location": {
                    "type": "string",
                    "description": "Target location relative to workspace root"
                },
                "skip_deps": {
                    "type": "boolean",
                    "description": "Skip dependency installation",
                    "default": false
                },
                "skip_tests": {
                    "type": "boolean",
                    "description": "Skip initial tests",
                    "default": false
                }
            },
            "required": ["name", "technology"],
            "additionalProperties": false
        }),
        output_schema: json!({
            "type": "object",
            "properties": {
                "success": { "type": "boolean" },
                "message": { "type": "string" },
                "project_path": { "type": "string" }
            },
            "required": ["success", "message"]
        }),
        examples: Some(vec![
            ToolExample {
                description: "Scaffold a NestJS project".to_string(),
                input: json!({
                    "name": "my-api",
                    "technology": "nestjs-service"
                }),
                output: json!({
                    "success": true,
                    "message": "Project scaffolded successfully",
                    "project_path": "projects/my-api"
                }),
            }
        ]),
    }
}

fn generate_tool() -> ToolDefinition {
    ToolDefinition {
        name: "generate".to_string(),
        description: "Generate code from a template".to_string(),
        category: "generation".to_string(),
        version: "1.0.0".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "template": {
                    "type": "string",
                    "description": "Template type (e.g., 'domain/entity')"
                },
                "language": {
                    "type": "string",
                    "description": "Target language"
                },
                "name": {
                    "type": "string",
                    "description": "Name for the generated code"
                },
                "output": {
                    "type": "string",
                    "description": "Output file path"
                }
            },
            "required": ["template", "language", "name"],
            "additionalProperties": false
        }),
        output_schema: json!({
            "type": "object",
            "properties": {
                "success": { "type": "boolean" },
                "message": { "type": "string" },
                "generated_files": {
                    "type": "array",
                    "items": { "type": "string" }
                }
            },
            "required": ["success", "message"]
        }),
        examples: Some(vec![
            ToolExample {
                description: "Generate a domain entity".to_string(),
                input: json!({
                    "template": "domain/entity",
                    "language": "TypeScript",
                    "name": "User"
                }),
                output: json!({
                    "success": true,
                    "message": "Code generated successfully",
                    "generated_files": ["src/domain/user.entity.ts"]
                }),
            }
        ]),
    }
}

fn test_tool() -> ToolDefinition {
    ToolDefinition {
        name: "test".to_string(),
        description: "Run tests across all projects".to_string(),
        category: "validation".to_string(),
        version: "1.0.0".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "filter": {
                    "type": "string",
                    "description": "Filter projects by name"
                },
                "verbose": {
                    "type": "boolean",
                    "description": "Show verbose output",
                    "default": false
                },
                "stop_on_failure": {
                    "type": "boolean",
                    "description": "Stop on first failure",
                    "default": false
                }
            },
            "additionalProperties": false
        }),
        output_schema: json!({
            "type": "object",
            "properties": {
                "success": { "type": "boolean" },
                "message": { "type": "string" },
                "tests_run": { "type": "integer" },
                "tests_passed": { "type": "integer" },
                "tests_failed": { "type": "integer" }
            },
            "required": ["success", "message", "tests_run", "tests_passed", "tests_failed"]
        }),
        examples: Some(vec![
            ToolExample {
                description: "Run all tests".to_string(),
                input: json!({}),
                output: json!({
                    "success": true,
                    "message": "Tests completed",
                    "tests_run": 42,
                    "tests_passed": 42,
                    "tests_failed": 0
                }),
            }
        ]),
    }
}

fn lint_tool() -> ToolDefinition {
    ToolDefinition {
        name: "lint".to_string(),
        description: "Run linters across all projects".to_string(),
        category: "validation".to_string(),
        version: "1.0.0".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "filter": {
                    "type": "string",
                    "description": "Filter projects by name"
                },
                "fix": {
                    "type": "boolean",
                    "description": "Enable auto-fix mode",
                    "default": false
                },
                "verbose": {
                    "type": "boolean",
                    "description": "Show verbose output",
                    "default": false
                },
                "stop_on_failure": {
                    "type": "boolean",
                    "description": "Stop on first failure",
                    "default": false
                }
            },
            "additionalProperties": false
        }),
        output_schema: json!({
            "type": "object",
            "properties": {
                "success": { "type": "boolean" },
                "message": { "type": "string" },
                "issues_found": { "type": "integer" },
                "issues_fixed": { "type": "integer" }
            },
            "required": ["success", "message", "issues_found", "issues_fixed"]
        }),
        examples: Some(vec![
            ToolExample {
                description: "Run linters with auto-fix".to_string(),
                input: json!({
                    "fix": true
                }),
                output: json!({
                    "success": true,
                    "message": "Linting completed",
                    "issues_found": 5,
                    "issues_fixed": 5
                }),
            }
        ]),
    }
}

fn validate_schemas_tool() -> ToolDefinition {
    ToolDefinition {
        name: "validate_schemas".to_string(),
        description: "Validate shared schemas".to_string(),
        category: "validation".to_string(),
        version: "1.0.0".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "path": {
                    "type": "string",
                    "description": "Path to schemas (default: shared/)"
                },
                "check_breaking": {
                    "type": "boolean",
                    "description": "Check for breaking changes",
                    "default": false
                },
                "generate_sdk": {
                    "type": "boolean",
                    "description": "Generate SDK from schemas",
                    "default": false
                },
                "verbose": {
                    "type": "boolean",
                    "description": "Show verbose output",
                    "default": false
                }
            },
            "additionalProperties": false
        }),
        output_schema: json!({
            "type": "object",
            "properties": {
                "success": { "type": "boolean" },
                "message": { "type": "string" },
                "schemas_validated": { "type": "integer" },
                "breaking_changes": {
                    "type": "array",
                    "items": { "type": "string" }
                }
            },
            "required": ["success", "message", "schemas_validated"]
        }),
        examples: Some(vec![
            ToolExample {
                description: "Validate schemas with breaking change detection".to_string(),
                input: json!({
                    "check_breaking": true
                }),
                output: json!({
                    "success": true,
                    "message": "Schema validation completed",
                    "schemas_validated": 3,
                    "breaking_changes": []
                }),
            }
        ]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_all_tools() {
        let tools = get_all_tools();
        assert_eq!(tools.len(), 8);
        assert!(tools.iter().any(|t| t.name == "discover_projects"));
        assert!(tools.iter().any(|t| t.name == "scaffold"));
    }

    #[test]
    fn test_get_tool() {
        let tool = get_tool("scaffold");
        assert!(tool.is_some());
        assert_eq!(tool.unwrap().name, "scaffold");
    }

    #[test]
    fn test_tool_schemas_are_valid() {
        let tools = get_all_tools();
        for tool in tools {
            // Verify input_schema is an object
            assert!(tool.input_schema.is_object(), "Tool {} input_schema must be an object", tool.name);
            // Verify output_schema is an object
            assert!(tool.output_schema.is_object(), "Tool {} output_schema must be an object", tool.name);
        }
    }
}
