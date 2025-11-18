# AutoHelper MCP Tools Reference

This document provides a comprehensive reference for all AutoHelper MCP (Model Context Protocol) tools, including input/output schemas, examples, and error handling.

## Table of Contents

1. [Overview](#overview)
2. [Project Tools](#project-tools)
3. [Entity Tools](#entity-tools)
4. [Generation Tools](#generation-tools)
5. [Specification Tools](#specification-tools)
6. [Workspace Tools](#workspace-tools)
7. [Error Handling](#error-handling)

---

## Overview

AutoHelper exposes all CLI commands as MCP tools, allowing AI assistants and other tools to interact with the workspace programmatically. Each tool has:

- **Input Schema**: JSON Schema defining required and optional parameters
- **Output Schema**: JSON Schema defining the response structure
- **Examples**: Request/response pairs showing typical usage
- **Error Handling**: Possible errors and how to handle them

### Connecting to MCP Server

```bash
# Start the MCP server
wst mcp --port 3000

# Connect your AI assistant or tool to http://localhost:3000
```

---

## Project Tools

### create_project

Create a new project from a boilerplate template.

**Input Schema:**

```json
{
  "type": "object",
  "properties": {
    "name": {
      "type": "string",
      "description": "Project name (kebab-case recommended)",
      "pattern": "^[a-z0-9-]+$"
    },
    "technology": {
      "type": "string",
      "description": "Technology/boilerplate to use",
      "enum": [
        "rust-axum",
        "rust-actix",
        "typescript-nestjs",
        "typescript-express",
        "python-fastapi",
        "python-django",
        "go-gin",
        "go-fiber",
        "kotlin-spring-boot",
        "java-spring-boot"
      ]
    },
    "location": {
      "type": "string",
      "description": "Target location relative to workspace root",
      "default": "projects/"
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
  "required": ["name", "technology"]
}
```

**Output Schema:**

```json
{
  "type": "object",
  "properties": {
    "project_id": {
      "type": "string",
      "description": "Unique project identifier"
    },
    "name": {
      "type": "string",
      "description": "Project name"
    },
    "technology": {
      "type": "string",
      "description": "Technology stack used"
    },
    "location": {
      "type": "string",
      "description": "Project location in workspace"
    },
    "status": {
      "type": "string",
      "enum": ["created", "initializing", "ready"],
      "description": "Project creation status"
    },
    "message": {
      "type": "string",
      "description": "Status message"
    }
  }
}
```

**Example Request:**

```json
{
  "name": "my-api",
  "technology": "rust-axum",
  "location": "projects/",
  "skip_deps": false,
  "skip_tests": false
}
```

**Example Response:**

```json
{
  "project_id": "proj-123abc",
  "name": "my-api",
  "technology": "rust-axum",
  "location": "projects/my-api",
  "status": "ready",
  "message": "Project created successfully"
}
```

**Possible Errors:**

- `INVALID_PROJECT_NAME`: Project name contains invalid characters
- `PROJECT_ALREADY_EXISTS`: Project with this name already exists
- `TECHNOLOGY_NOT_FOUND`: Specified technology/boilerplate not found
- `INVALID_LOCATION`: Location is invalid or not writable
- `DEPENDENCY_INSTALLATION_FAILED`: Failed to install dependencies
- `INITIAL_TESTS_FAILED`: Initial tests failed

---

### list_projects

List all projects in the workspace.

**Input Schema:**

```json
{
  "type": "object",
  "properties": {
    "filter": {
      "type": "string",
      "description": "Filter projects by name pattern"
    },
    "detailed": {
      "type": "boolean",
      "description": "Include detailed information",
      "default": false
    }
  }
}
```

**Output Schema:**

```json
{
  "type": "object",
  "properties": {
    "projects": {
      "type": "array",
      "items": {
        "type": "object",
        "properties": {
          "project_id": {
            "type": "string"
          },
          "name": {
            "type": "string"
          },
          "technology": {
            "type": "string"
          },
          "location": {
            "type": "string"
          },
          "status": {
            "type": "string",
            "enum": ["active", "archived", "initializing"]
          },
          "entity_count": {
            "type": "integer"
          },
          "created_at": {
            "type": "string",
            "format": "date-time"
          }
        }
      }
    },
    "total": {
      "type": "integer",
      "description": "Total number of projects"
    }
  }
}
```

**Example Request:**

```json
{
  "filter": "api",
  "detailed": true
}
```

**Example Response:**

```json
{
  "projects": [
    {
      "project_id": "proj-123abc",
      "name": "my-api",
      "technology": "rust-axum",
      "location": "projects/my-api",
      "status": "active",
      "entity_count": 5,
      "created_at": "2024-01-15T10:30:00Z"
    },
    {
      "project_id": "proj-456def",
      "name": "api-gateway",
      "technology": "typescript-nestjs",
      "location": "projects/api-gateway",
      "status": "active",
      "entity_count": 3,
      "created_at": "2024-01-14T14:20:00Z"
    }
  ],
  "total": 2
}
```

---

### get_project

Get details of a specific project.

**Input Schema:**

```json
{
  "type": "object",
  "properties": {
    "project": {
      "type": "string",
      "description": "Project name"
    }
  },
  "required": ["project"]
}
```

**Output Schema:**

```json
{
  "type": "object",
  "properties": {
    "project_id": {
      "type": "string"
    },
    "name": {
      "type": "string"
    },
    "technology": {
      "type": "string"
    },
    "location": {
      "type": "string"
    },
    "status": {
      "type": "string"
    },
    "entities": {
      "type": "array",
      "items": {
        "type": "string"
      }
    },
    "metadata": {
      "type": "object"
    },
    "created_at": {
      "type": "string",
      "format": "date-time"
    },
    "updated_at": {
      "type": "string",
      "format": "date-time"
    }
  }
}
```

**Example Request:**

```json
{
  "project": "my-api"
}
```

**Example Response:**

```json
{
  "project_id": "proj-123abc",
  "name": "my-api",
  "technology": "rust-axum",
  "location": "projects/my-api",
  "status": "active",
  "entities": ["User", "Order", "Product"],
  "metadata": {
    "architecture": "microservices",
    "database": "postgresql",
    "api_type": "rest"
  },
  "created_at": "2024-01-15T10:30:00Z",
  "updated_at": "2024-01-15T14:30:00Z"
}
```

---

## Entity Tools

### add_entity

Add a new entity to a project.

**Input Schema:**

```json
{
  "type": "object",
  "properties": {
    "project": {
      "type": "string",
      "description": "Project name"
    },
    "name": {
      "type": "string",
      "description": "Entity name (PascalCase)",
      "pattern": "^[A-Z][a-zA-Z0-9]*$"
    },
    "fields": {
      "type": "array",
      "items": {
        "type": "object",
        "properties": {
          "name": {
            "type": "string"
          },
          "type": {
            "type": "string",
            "enum": ["string", "integer", "decimal", "boolean", "timestamp", "uuid", "json"]
          },
          "required": {
            "type": "boolean"
          },
          "unique": {
            "type": "boolean"
          }
        },
        "required": ["name", "type"]
      }
    },
    "relationships": {
      "type": "array",
      "items": {
        "type": "object",
        "properties": {
          "type": {
            "type": "string",
            "enum": ["has_many", "belongs_to", "many_to_many"]
          },
          "target_entity": {
            "type": "string"
          }
        }
      }
    }
  },
  "required": ["project", "name"]
}
```

**Output Schema:**

```json
{
  "type": "object",
  "properties": {
    "entity_id": {
      "type": "string"
    },
    "name": {
      "type": "string"
    },
    "project": {
      "type": "string"
    },
    "status": {
      "type": "string",
      "enum": ["created", "generating", "ready"]
    },
    "generated_artifacts": {
      "type": "array",
      "items": {
        "type": "string"
      }
    },
    "message": {
      "type": "string"
    }
  }
}
```

**Example Request:**

```json
{
  "project": "my-api",
  "name": "User",
  "fields": [
    {
      "name": "id",
      "type": "uuid",
      "required": true,
      "unique": true
    },
    {
      "name": "email",
      "type": "string",
      "required": true,
      "unique": true
    },
    {
      "name": "name",
      "type": "string",
      "required": true
    }
  ],
  "relationships": []
}
```

**Example Response:**

```json
{
  "entity_id": "ent-789ghi",
  "name": "User",
  "project": "my-api",
  "status": "ready",
  "generated_artifacts": [
    "src/entities/user.entity.ts",
    "src/services/user.service.ts",
    "src/controllers/user.controller.ts",
    "migrations/2024_01_15_create_users_table.sql"
  ],
  "message": "Entity created and code generated successfully"
}
```

---

### list_entities

List all entities in a project.

**Input Schema:**

```json
{
  "type": "object",
  "properties": {
    "project": {
      "type": "string",
      "description": "Project name"
    },
    "detailed": {
      "type": "boolean",
      "description": "Include detailed information",
      "default": false
    }
  },
  "required": ["project"]
}
```

**Output Schema:**

```json
{
  "type": "object",
  "properties": {
    "entities": {
      "type": "array",
      "items": {
        "type": "object",
        "properties": {
          "entity_id": {
            "type": "string"
          },
          "name": {
            "type": "string"
          },
          "field_count": {
            "type": "integer"
          },
          "relationship_count": {
            "type": "integer"
          }
        }
      }
    },
    "total": {
      "type": "integer"
    }
  }
}
```

**Example Request:**

```json
{
  "project": "my-api",
  "detailed": true
}
```

**Example Response:**

```json
{
  "entities": [
    {
      "entity_id": "ent-789ghi",
      "name": "User",
      "field_count": 5,
      "relationship_count": 2
    },
    {
      "entity_id": "ent-012jkl",
      "name": "Order",
      "field_count": 4,
      "relationship_count": 1
    }
  ],
  "total": 2
}
```

---

### get_entity

Get details of a specific entity.

**Input Schema:**

```json
{
  "type": "object",
  "properties": {
    "project": {
      "type": "string",
      "description": "Project name"
    },
    "entity": {
      "type": "string",
      "description": "Entity name"
    }
  },
  "required": ["project", "entity"]
}
```

**Output Schema:**

```json
{
  "type": "object",
  "properties": {
    "entity_id": {
      "type": "string"
    },
    "name": {
      "type": "string"
    },
    "fields": {
      "type": "array",
      "items": {
        "type": "object"
      }
    },
    "relationships": {
      "type": "array",
      "items": {
        "type": "object"
      }
    },
    "generated_artifacts": {
      "type": "array",
      "items": {
        "type": "string"
      }
    }
  }
}
```

**Example Request:**

```json
{
  "project": "my-api",
  "entity": "User"
}
```

**Example Response:**

```json
{
  "entity_id": "ent-789ghi",
  "name": "User",
  "fields": [
    {
      "name": "id",
      "type": "uuid",
      "required": true,
      "unique": true
    },
    {
      "name": "email",
      "type": "string",
      "required": true,
      "unique": true
    }
  ],
  "relationships": [
    {
      "type": "has_many",
      "target_entity": "Order"
    }
  ],
  "generated_artifacts": [
    "src/entities/user.entity.ts",
    "src/services/user.service.ts",
    "src/controllers/user.controller.ts"
  ]
}
```

---

### remove_entity

Remove an entity from a project.

**Input Schema:**

```json
{
  "type": "object",
  "properties": {
    "project": {
      "type": "string",
      "description": "Project name"
    },
    "entity": {
      "type": "string",
      "description": "Entity name"
    },
    "force": {
      "type": "boolean",
      "description": "Skip confirmation",
      "default": false
    }
  },
  "required": ["project", "entity"]
}
```

**Output Schema:**

```json
{
  "type": "object",
  "properties": {
    "status": {
      "type": "string",
      "enum": ["removed", "cancelled"]
    },
    "message": {
      "type": "string"
    },
    "removed_artifacts": {
      "type": "array",
      "items": {
        "type": "string"
      }
    }
  }
}
```

**Example Request:**

```json
{
  "project": "my-api",
  "entity": "User",
  "force": true
}
```

**Example Response:**

```json
{
  "status": "removed",
  "message": "Entity removed successfully",
  "removed_artifacts": [
    "src/entities/user.entity.ts",
    "src/services/user.service.ts",
    "src/controllers/user.controller.ts",
    "migrations/2024_01_15_create_users_table.sql"
  ]
}
```

---

## Generation Tools

### generate_code

Generate code for a project based on its metadata.

**Input Schema:**

```json
{
  "type": "object",
  "properties": {
    "project": {
      "type": "string",
      "description": "Project name"
    },
    "skip_validation": {
      "type": "boolean",
      "description": "Skip validation phase",
      "default": false
    },
    "skip_approval": {
      "type": "boolean",
      "description": "Skip approval checkpoint",
      "default": false
    }
  },
  "required": ["project"]
}
```

**Output Schema:**

```json
{
  "type": "object",
  "properties": {
    "status": {
      "type": "string",
      "enum": ["generated", "pending_approval", "failed"]
    },
    "files_generated": {
      "type": "integer"
    },
    "files_modified": {
      "type": "integer"
    },
    "validation_errors": {
      "type": "array",
      "items": {
        "type": "string"
      }
    },
    "message": {
      "type": "string"
    }
  }
}
```

**Example Request:**

```json
{
  "project": "my-api",
  "skip_validation": false,
  "skip_approval": false
}
```

**Example Response:**

```json
{
  "status": "pending_approval",
  "files_generated": 3,
  "files_modified": 2,
  "validation_errors": [],
  "message": "Code generated successfully. Awaiting approval."
}
```

---

### validate_code

Validate generated code for a project.

**Input Schema:**

```json
{
  "type": "object",
  "properties": {
    "project": {
      "type": "string",
      "description": "Project name"
    }
  },
  "required": ["project"]
}
```

**Output Schema:**

```json
{
  "type": "object",
  "properties": {
    "status": {
      "type": "string",
      "enum": ["passed", "failed"]
    },
    "errors": {
      "type": "array",
      "items": {
        "type": "object",
        "properties": {
          "file": {
            "type": "string"
          },
          "line": {
            "type": "integer"
          },
          "message": {
            "type": "string"
          }
        }
      }
    },
    "warnings": {
      "type": "array",
      "items": {
        "type": "object"
      }
    }
  }
}
```

**Example Request:**

```json
{
  "project": "my-api"
}
```

**Example Response:**

```json
{
  "status": "passed",
  "errors": [],
  "warnings": [
    {
      "file": "src/services/user.service.ts",
      "line": 42,
      "message": "Unused variable 'temp'"
    }
  ]
}
```

---

### approve_changes

Approve pending generation changes.

**Input Schema:**

```json
{
  "type": "object",
  "properties": {
    "project": {
      "type": "string",
      "description": "Project name"
    }
  },
  "required": ["project"]
}
```

**Output Schema:**

```json
{
  "type": "object",
  "properties": {
    "status": {
      "type": "string",
      "enum": ["approved", "no_pending_changes"]
    },
    "message": {
      "type": "string"
    }
  }
}
```

**Example Request:**

```json
{
  "project": "my-api"
}
```

**Example Response:**

```json
{
  "status": "approved",
  "message": "Changes approved and applied successfully"
}
```

---

## Specification Tools

### create_spec

Create specifications for a project.

**Input Schema:**

```json
{
  "type": "object",
  "properties": {
    "project": {
      "type": "string",
      "description": "Project name"
    },
    "force": {
      "type": "boolean",
      "description": "Skip confirmation",
      "default": false
    }
  },
  "required": ["project"]
}
```

**Output Schema:**

```json
{
  "type": "object",
  "properties": {
    "status": {
      "type": "string",
      "enum": ["created", "already_exists"]
    },
    "requirements_count": {
      "type": "integer"
    },
    "design_sections": {
      "type": "integer"
    },
    "task_count": {
      "type": "integer"
    },
    "message": {
      "type": "string"
    }
  }
}
```

**Example Request:**

```json
{
  "project": "my-api",
  "force": false
}
```

**Example Response:**

```json
{
  "status": "created",
  "requirements_count": 8,
  "design_sections": 12,
  "task_count": 15,
  "message": "Specifications created successfully"
}
```

---

### get_spec

Get specifications for a project.

**Input Schema:**

```json
{
  "type": "object",
  "properties": {
    "project": {
      "type": "string",
      "description": "Project name"
    },
    "section": {
      "type": "string",
      "enum": ["requirements", "design", "tasks"],
      "description": "Specification section to retrieve"
    }
  },
  "required": ["project"]
}
```

**Output Schema:**

```json
{
  "type": "object",
  "properties": {
    "project": {
      "type": "string"
    },
    "section": {
      "type": "string"
    },
    "content": {
      "type": "string",
      "description": "Markdown content of the specification section"
    }
  }
}
```

**Example Request:**

```json
{
  "project": "my-api",
  "section": "requirements"
}
```

**Example Response:**

```json
{
  "project": "my-api",
  "section": "requirements",
  "content": "# Requirements\n\n## Requirement 1\n\n**User Story**: As a developer, I want...\n\n#### Acceptance Criteria\n\n1. WHEN..., THE system SHALL..."
}
```

---

## Workspace Tools

### run_tests

Run tests across projects.

**Input Schema:**

```json
{
  "type": "object",
  "properties": {
    "filter": {
      "type": "string",
      "description": "Filter projects by name pattern"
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
  }
}
```

**Output Schema:**

```json
{
  "type": "object",
  "properties": {
    "status": {
      "type": "string",
      "enum": ["passed", "failed"]
    },
    "total_tests": {
      "type": "integer"
    },
    "passed": {
      "type": "integer"
    },
    "failed": {
      "type": "integer"
    },
    "duration_seconds": {
      "type": "number"
    },
    "results": {
      "type": "array",
      "items": {
        "type": "object"
      }
    }
  }
}
```

**Example Request:**

```json
{
  "filter": "api",
  "verbose": false,
  "stop_on_failure": false
}
```

**Example Response:**

```json
{
  "status": "passed",
  "total_tests": 105,
  "passed": 105,
  "failed": 0,
  "duration_seconds": 5.6,
  "results": [
    {
      "project": "my-api",
      "tests": 45,
      "passed": 45,
      "failed": 0
    }
  ]
}
```

---

### run_linters

Run linters across projects.

**Input Schema:**

```json
{
  "type": "object",
  "properties": {
    "filter": {
      "type": "string",
      "description": "Filter projects by name pattern"
    },
    "fix": {
      "type": "boolean",
      "description": "Auto-fix issues where possible",
      "default": false
    },
    "verbose": {
      "type": "boolean",
      "description": "Show verbose output",
      "default": false
    }
  }
}
```

**Output Schema:**

```json
{
  "type": "object",
  "properties": {
    "status": {
      "type": "string",
      "enum": ["passed", "failed"]
    },
    "total_issues": {
      "type": "integer"
    },
    "errors": {
      "type": "integer"
    },
    "warnings": {
      "type": "integer"
    },
    "fixed": {
      "type": "integer"
    },
    "results": {
      "type": "array",
      "items": {
        "type": "object"
      }
    }
  }
}
```

**Example Request:**

```json
{
  "filter": "api",
  "fix": true,
  "verbose": false
}
```

**Example Response:**

```json
{
  "status": "passed",
  "total_issues": 3,
  "errors": 0,
  "warnings": 3,
  "fixed": 2,
  "results": [
    {
      "project": "my-api",
      "issues": 3,
      "warnings": 3,
      "fixed": 2
    }
  ]
}
```

---

## Error Handling

All MCP tools use a consistent error response format:

**Error Response Schema:**

```json
{
  "type": "object",
  "properties": {
    "error": {
      "type": "object",
      "properties": {
        "code": {
          "type": "string",
          "description": "Error code (e.g., INVALID_PROJECT_NAME)"
        },
        "message": {
          "type": "string",
          "description": "Human-readable error message"
        },
        "details": {
          "type": "string",
          "description": "Additional error details"
        },
        "suggestion": {
          "type": "string",
          "description": "Suggested remediation"
        }
      }
    }
  }
}
```

**Example Error Response:**

```json
{
  "error": {
    "code": "INVALID_PROJECT_NAME",
    "message": "Project name contains invalid characters",
    "details": "Project names must match pattern: [a-z0-9-]+",
    "suggestion": "Try using 'my-project' instead of 'my project'"
  }
}
```

### Common Error Codes

| Code | HTTP Status | Description |
|------|-------------|-------------|
| `INVALID_PROJECT_NAME` | 400 | Project name contains invalid characters |
| `PROJECT_NOT_FOUND` | 404 | Project does not exist |
| `PROJECT_ALREADY_EXISTS` | 409 | Project with this name already exists |
| `INVALID_ENTITY_NAME` | 400 | Entity name contains invalid characters |
| `ENTITY_NOT_FOUND` | 404 | Entity does not exist |
| `ENTITY_ALREADY_EXISTS` | 409 | Entity with this name already exists |
| `TECHNOLOGY_NOT_FOUND` | 404 | Specified technology/boilerplate not found |
| `INVALID_LOCATION` | 400 | Location is invalid or not writable |
| `PERMISSION_DENIED` | 403 | User lacks permission to perform operation |
| `VALIDATION_FAILED` | 400 | Validation failed with errors |
| `GENERATION_FAILED` | 500 | Code generation failed |
| `INTERNAL_ERROR` | 500 | Internal server error |

---

## See Also

- [CLI Commands Reference](cli-commands.md)
- [Error Codes Reference](error-codes.md)
- [Code Examples](examples/)
- [API Reference](api-reference.md)
