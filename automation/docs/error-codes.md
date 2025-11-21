# AutoHelper Error Codes Reference

This document provides a comprehensive reference for all AutoHelper error codes, including HTTP status codes, descriptions, and remediation steps.

## Table of Contents

1. [Validation Errors (400)](#validation-errors-400)
2. [Authentication Errors (401)](#authentication-errors-401)
3. [Authorization Errors (403)](#authorization-errors-403)
4. [Not Found Errors (404)](#not-found-errors-404)
5. [Conflict Errors (409)](#conflict-errors-409)
6. [Server Errors (500)](#server-errors-500)
7. [Error Response Format](#error-response-format)

---

## Validation Errors (400)

Validation errors occur when input parameters are invalid or missing required fields.

### INVALID_PROJECT_NAME

**HTTP Status**: 400 Bad Request

**Description**: Project name contains invalid characters or doesn't follow naming conventions.

**Possible Causes**:

- Project name contains spaces
- Project name contains uppercase letters
- Project name contains special characters (except hyphens)
- Project name is empty

**Example Error Response**:

```json
{
  "error": {
    "code": "INVALID_PROJECT_NAME",
    "message": "Project name contains invalid characters",
    "details": "Project names must match pattern: ^[a-z0-9-]+$",
    "suggestion": "Try using 'my-project' instead of 'my project'"
  }
}
```

**Remediation**:

1. Use only lowercase letters, numbers, and hyphens
2. Start with a letter
3. Don't use spaces or special characters
4. Examples of valid names: `my-api`, `web-app`, `backend-service`

---

### INVALID_ENTITY_NAME

**HTTP Status**: 400 Bad Request

**Description**: Entity name contains invalid characters or doesn't follow naming conventions.

**Possible Causes**:

- Entity name doesn't start with uppercase letter
- Entity name contains spaces or special characters
- Entity name is empty

**Example Error Response**:

```json
{
  "error": {
    "code": "INVALID_ENTITY_NAME",
    "message": "Entity name must be PascalCase",
    "details": "Entity names must match pattern: ^[A-Z][a-zA-Z0-9]*$",
    "suggestion": "Try using 'User' instead of 'user' or 'USER'"
  }
}
```

**Remediation**:

1. Use PascalCase (capitalize first letter of each word)
2. Use only letters and numbers
3. Don't use spaces or special characters
4. Examples of valid names: `User`, `Order`, `OrderItem`

---

### INVALID_TECHNOLOGY

**HTTP Status**: 400 Bad Request

**Description**: Specified technology/boilerplate is not supported or invalid.

**Possible Causes**:

- Technology name is misspelled
- Technology is not in the list of supported technologies
- Technology name is empty

**Example Error Response**:

```json
{
  "error": {
    "code": "INVALID_TECHNOLOGY",
    "message": "Technology 'node-express' is not supported",
    "details": "Supported technologies: rust-axum, typescript-nestjs, python-fastapi, go-gin, kotlin-spring-boot, java-spring-boot",
    "suggestion": "Did you mean 'typescript-express'?"
  }
}
```

**Remediation**:

1. Check the list of supported technologies
2. Verify spelling
3. Use the exact technology name from the list
4. Supported technologies: `rust-axum`, `rust-actix`, `typescript-nestjs`, `typescript-express`, `python-fastapi`, `python-django`, `go-gin`, `go-fiber`, `kotlin-spring-boot`, `java-spring-boot`

---

### INVALID_LOCATION

**HTTP Status**: 400 Bad Request

**Description**: Specified location is invalid or not writable.

**Possible Causes**:

- Location path doesn't exist
- Location is not writable (permission denied)
- Location is outside workspace root
- Location contains invalid characters

**Example Error Response**:

```json
{
  "error": {
    "code": "INVALID_LOCATION",
    "message": "Location is not writable",
    "details": "Permission denied: /projects/my-api",
    "suggestion": "Check directory permissions or use a different location"
  }
}
```

**Remediation**:

1. Verify the location path exists
2. Check directory permissions
3. Use a location relative to workspace root
4. Ensure the location is writable

---

### INVALID_FIELD_TYPE

**HTTP Status**: 400 Bad Request

**Description**: Field type is not supported or invalid.

**Possible Causes**:

- Field type is misspelled
- Field type is not in the list of supported types
- Field type is empty

**Example Error Response**:

```json
{
  "error": {
    "code": "INVALID_FIELD_TYPE",
    "message": "Field type 'text' is not supported",
    "details": "Supported types: string, integer, decimal, boolean, timestamp, uuid, json",
    "suggestion": "Did you mean 'string'?"
  }
}
```

**Remediation**:

1. Use one of the supported field types
2. Supported types: `string`, `integer`, `decimal`, `boolean`, `timestamp`, `uuid`, `json`
3. Verify spelling

---

### MISSING_REQUIRED_FIELD

**HTTP Status**: 400 Bad Request

**Description**: A required field is missing from the request.

**Possible Causes**:

- Required parameter not provided
- Parameter is null or empty

**Example Error Response**:

```json
{
  "error": {
    "code": "MISSING_REQUIRED_FIELD",
    "message": "Missing required field: 'project'",
    "details": "The 'project' parameter is required",
    "suggestion": "Provide the project name as a parameter"
  }
}
```

**Remediation**:

1. Identify the missing required field from the error message
2. Provide the required parameter
3. Ensure the parameter is not null or empty

---

### VALIDATION_FAILED

**HTTP Status**: 400 Bad Request

**Description**: Validation of project metadata or code failed.

**Possible Causes**:

- Project metadata is incomplete
- Generated code has syntax errors
- Generated code violates workspace rules
- Generated code fails compliance checks

**Example Error Response**:

```json
{
  "error": {
    "code": "VALIDATION_FAILED",
    "message": "Validation failed with 3 errors",
    "details": "1. Entity 'User' missing required field 'created_at'\n2. API endpoint missing error handling\n3. Database migration syntax error",
    "suggestion": "Review the errors above and fix them before retrying"
  }
}
```

**Remediation**:

1. Review the validation errors in the error details
2. Fix each error according to the suggestions
3. Retry the operation

---

## Authentication Errors (401)

Authentication errors occur when the user is not authenticated or credentials are invalid.

### AUTHENTICATION_REQUIRED

**HTTP Status**: 401 Unauthorized

**Description**: Authentication is required but not provided.

**Possible Causes**:

- No authentication token provided
- Authentication token is missing or invalid
- Session has expired

**Example Error Response**:

```json
{
  "error": {
    "code": "AUTHENTICATION_REQUIRED",
    "message": "Authentication is required",
    "details": "No valid authentication token provided",
    "suggestion": "Provide a valid authentication token"
  }
}
```

**Remediation**:

1. Provide a valid authentication token
2. Check if the token has expired
3. Re-authenticate if necessary

---

### INVALID_CREDENTIALS

**HTTP Status**: 401 Unauthorized

**Description**: Provided credentials are invalid.

**Possible Causes**:

- Username or password is incorrect
- Authentication token is invalid or expired
- API key is invalid

**Example Error Response**:

```json
{
  "error": {
    "code": "INVALID_CREDENTIALS",
    "message": "Invalid credentials",
    "details": "The provided credentials are not valid",
    "suggestion": "Check your username and password and try again"
  }
}
```

**Remediation**:

1. Verify credentials are correct
2. Check if the account is active
3. Try re-authenticating

---

## Authorization Errors (403)

Authorization errors occur when the user is authenticated but lacks permission to perform the operation.

### PERMISSION_DENIED

**HTTP Status**: 403 Forbidden

**Description**: User lacks permission to perform the requested operation.

**Possible Causes**:

- User role doesn't have required permissions
- User is not the project owner
- Operation requires administrator privileges

**Example Error Response**:

```json
{
  "error": {
    "code": "PERMISSION_DENIED",
    "message": "Permission denied",
    "details": "You don't have permission to delete this project",
    "suggestion": "Contact the project owner or administrator"
  }
}
```

**Remediation**:

1. Check your user role and permissions
2. Contact the project owner or administrator
3. Request the necessary permissions

---

### INSUFFICIENT_PRIVILEGES

**HTTP Status**: 403 Forbidden

**Description**: Operation requires higher privileges than the user has.

**Possible Causes**:

- Operation requires administrator role
- Operation requires architect role
- User is a developer but operation requires reviewer role

**Example Error Response**:

```json
{
  "error": {
    "code": "INSUFFICIENT_PRIVILEGES",
    "message": "Insufficient privileges",
    "details": "This operation requires administrator privileges",
    "suggestion": "Contact your administrator to perform this operation"
  }
}
```

**Remediation**:

1. Contact your administrator
2. Request the necessary role or privileges
3. Use a different operation that matches your current privileges

---

## Not Found Errors (404)

Not found errors occur when a requested resource doesn't exist.

### PROJECT_NOT_FOUND

**HTTP Status**: 404 Not Found

**Description**: Specified project doesn't exist.

**Possible Causes**:

- Project name is misspelled
- Project has been deleted
- Project is in a different workspace

**Example Error Response**:

```json
{
  "error": {
    "code": "PROJECT_NOT_FOUND",
    "message": "Project 'my-api' not found",
    "details": "No project with name 'my-api' exists in the workspace",
    "suggestion": "Check the project name or list all projects with 'wst project list'"
  }
}
```

**Remediation**:

1. Verify the project name is correct
2. List all projects to find the correct name
3. Check if the project has been deleted

---

### ENTITY_NOT_FOUND

**HTTP Status**: 404 Not Found

**Description**: Specified entity doesn't exist in the project.

**Possible Causes**:

- Entity name is misspelled
- Entity has been deleted
- Entity is in a different project

**Example Error Response**:

```json
{
  "error": {
    "code": "ENTITY_NOT_FOUND",
    "message": "Entity 'User' not found in project 'my-api'",
    "details": "No entity with name 'User' exists in project 'my-api'",
    "suggestion": "Check the entity name or list all entities with 'wst entity list my-api'"
  }
}
```

**Remediation**:

1. Verify the entity name is correct
2. List all entities in the project
3. Check if the entity has been deleted

---

### SPECIFICATION_NOT_FOUND

**HTTP Status**: 404 Not Found

**Description**: Specifications for the project don't exist.

**Possible Causes**:

- Specifications haven't been created yet
- Specifications have been deleted
- Project doesn't have specifications

**Example Error Response**:

```json
{
  "error": {
    "code": "SPECIFICATION_NOT_FOUND",
    "message": "Specifications not found for project 'my-api'",
    "details": "No specifications exist for project 'my-api'",
    "suggestion": "Create specifications with 'wst spec create my-api'"
  }
}
```

**Remediation**:

1. Create specifications for the project
2. Check if specifications have been deleted
3. Verify the project name is correct

---

### TEMPLATE_NOT_FOUND

**HTTP Status**: 404 Not Found

**Description**: Specified template doesn't exist.

**Possible Causes**:

- Template name is misspelled
- Template has been deleted
- Template is not available for the selected technology

**Example Error Response**:

```json
{
  "error": {
    "code": "TEMPLATE_NOT_FOUND",
    "message": "Template 'domain/entity' not found",
    "details": "No template with name 'domain/entity' exists",
    "suggestion": "List available templates or check the template name"
  }
}
```

**Remediation**:

1. Verify the template name is correct
2. List available templates
3. Check if the template is available for your technology stack

---

## Conflict Errors (409)

Conflict errors occur when the operation conflicts with existing state.

### PROJECT_ALREADY_EXISTS

**HTTP Status**: 409 Conflict

**Description**: Project with the specified name already exists.

**Possible Causes**:

- Project name is already in use
- Project was created previously

**Example Error Response**:

```json
{
  "error": {
    "code": "PROJECT_ALREADY_EXISTS",
    "message": "Project 'my-api' already exists",
    "details": "A project with name 'my-api' already exists in the workspace",
    "suggestion": "Use a different project name or delete the existing project"
  }
}
```

**Remediation**:

1. Use a different project name
2. Delete the existing project if it's no longer needed
3. Check if you meant to update an existing project

---

### ENTITY_ALREADY_EXISTS

**HTTP Status**: 409 Conflict

**Description**: Entity with the specified name already exists in the project.

**Possible Causes**:

- Entity name is already in use
- Entity was created previously

**Example Error Response**:

```json
{
  "error": {
    "code": "ENTITY_ALREADY_EXISTS",
    "message": "Entity 'User' already exists in project 'my-api'",
    "details": "An entity with name 'User' already exists in project 'my-api'",
    "suggestion": "Use a different entity name or delete the existing entity"
  }
}
```

**Remediation**:

1. Use a different entity name
2. Delete the existing entity if it's no longer needed
3. Check if you meant to update an existing entity

---

### SPECIFICATION_ALREADY_EXISTS

**HTTP Status**: 409 Conflict

**Description**: Specifications already exist for the project.

**Possible Causes**:

- Specifications were already created
- Attempting to create specifications twice

**Example Error Response**:

```json
{
  "error": {
    "code": "SPECIFICATION_ALREADY_EXISTS",
    "message": "Specifications already exist for project 'my-api'",
    "details": "Specifications have already been created for project 'my-api'",
    "suggestion": "Review existing specifications or delete them to create new ones"
  }
}
```

**Remediation**:

1. Review existing specifications
2. Delete existing specifications if you want to create new ones
3. Use `--force` flag to overwrite existing specifications

---

### PENDING_CHANGES_EXIST

**HTTP Status**: 409 Conflict

**Description**: Operation cannot be performed because pending changes exist.

**Possible Causes**:

- Generated code is waiting for approval
- Workflow is in progress
- Previous operation didn't complete

**Example Error Response**:

```json
{
  "error": {
    "code": "PENDING_CHANGES_EXIST",
    "message": "Pending changes exist for project 'my-api'",
    "details": "Cannot perform this operation while pending changes exist",
    "suggestion": "Approve or reject pending changes first with 'wst approve my-api' or 'wst workflow reset my-api'"
  }
}
```

**Remediation**:

1. Approve pending changes with `wst approve <project>`
2. Reject pending changes with `wst workflow reset <project>`
3. Review pending changes with `wst diff <project>`

---

## Server Errors (500)

Server errors occur when the server encounters an unexpected error.

### GENERATION_FAILED

**HTTP Status**: 500 Internal Server Error

**Description**: Code generation failed unexpectedly.

**Possible Causes**:

- Template syntax error
- Boilerplate is corrupted
- Unexpected error during generation

**Example Error Response**:

```json
{
  "error": {
    "code": "GENERATION_FAILED",
    "message": "Code generation failed",
    "details": "Error rendering template 'entity': undefined variable 'entity_name'",
    "suggestion": "Check the template syntax and try again"
  }
}
```

**Remediation**:

1. Check the template syntax
2. Verify all required variables are defined
3. Try again or contact support

---

### INTERNAL_ERROR

**HTTP Status**: 500 Internal Server Error

**Description**: An unexpected internal error occurred.

**Possible Causes**:

- Server bug
- Unexpected error condition
- System resource exhaustion

**Example Error Response**:

```json
{
  "error": {
    "code": "INTERNAL_ERROR",
    "message": "Internal server error",
    "details": "An unexpected error occurred: out of memory",
    "suggestion": "Try again later or contact support"
  }
}
```

**Remediation**:

1. Try the operation again
2. Check server logs for more details
3. Contact support if the error persists

---

### DATABASE_ERROR

**HTTP Status**: 500 Internal Server Error

**Description**: Database operation failed.

**Possible Causes**:

- Database connection lost
- Database is corrupted
- Database is out of space

**Example Error Response**:

```json
{
  "error": {
    "code": "DATABASE_ERROR",
    "message": "Database operation failed",
    "details": "Connection to database failed: connection refused",
    "suggestion": "Check database connection and try again"
  }
}
```

**Remediation**:

1. Check database connection
2. Verify database is running
3. Check database logs for errors
4. Contact your database administrator

---

### FILE_SYSTEM_ERROR

**HTTP Status**: 500 Internal Server Error

**Description**: File system operation failed.

**Possible Causes**:

- File system is read-only
- Disk is full
- File permissions are incorrect

**Example Error Response**:

```json
{
  "error": {
    "code": "FILE_SYSTEM_ERROR",
    "message": "File system operation failed",
    "details": "No space left on device",
    "suggestion": "Free up disk space and try again"
  }
}
```

**Remediation**:

1. Check available disk space
2. Free up disk space if needed
3. Check file permissions
4. Try the operation again

---

## Error Response Format

All AutoHelper errors use a consistent JSON response format:

```json
{
  "error": {
    "code": "ERROR_CODE",
    "message": "Human-readable error message",
    "details": "Additional error details or context",
    "suggestion": "Suggested remediation or next steps"
  }
}
```

### Fields

| Field | Type | Description |
|-------|------|-------------|
| `code` | string | Machine-readable error code (e.g., `INVALID_PROJECT_NAME`) |
| `message` | string | Human-readable error message |
| `details` | string | Additional error details or context |
| `suggestion` | string | Suggested remediation or next steps |

### Example Error Response

```json
{
  "error": {
    "code": "PROJECT_NOT_FOUND",
    "message": "Project 'my-api' not found",
    "details": "No project with name 'my-api' exists in the workspace",
    "suggestion": "Check the project name or list all projects with 'wst project list'"
  }
}
```

---

## Error Handling Best Practices

### 1. Always Check Error Codes

```bash
# Check exit code
if [ $? -ne 0 ]; then
  echo "Command failed"
fi
```

### 2. Parse Error Responses

```json
{
  "error": {
    "code": "VALIDATION_FAILED",
    "message": "...",
    "details": "...",
    "suggestion": "..."
  }
}
```

### 3. Implement Retry Logic

```bash
# Retry on transient errors
for i in {1..3}; do
  wst generate-code my-api && break
  sleep 2
done
```

### 4. Provide User Feedback

Use the `suggestion` field to guide users on how to fix the error.

### 5. Log Errors

Log error codes and details for debugging and monitoring.

---

## See Also

- [CLI Commands Reference](cli-commands.md)
- [MCP Tools Reference](mcp-tools.md)
- [Code Examples](examples/)
- [API Reference](api-reference.md)
