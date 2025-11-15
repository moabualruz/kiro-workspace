# Cross-Platform Schema Sharing Guide

## Overview

This guide covers strategies for sharing schemas and data models across platforms using JSON Schema, OpenAPI, GraphQL SDL, Protocol Buffers, SDK generation, domain event schemas, and versioning strategies.

## JSON Schema Usage

### Define Schema

```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "Task",
  "type": "object",
  "properties": {
    "id": { "type": "string", "format": "uuid" },
    "title": { "type": "string", "minLength": 1, "maxLength": 200 },
    "description": { "type": "string" },
    "status": { "enum": ["pending", "in-progress", "completed"] },
    "assigneeId": { "type": "string", "format": "uuid" },
    "createdAt": { "type": "string", "format": "date-time" },
    "updatedAt": { "type": "string", "format": "date-time" }
  },
  "required": ["id", "title", "status", "createdAt", "updatedAt"]
}
```

### Validate Data

**TypeScript:**
```typescript
import Ajv from 'ajv';
import taskSchema from './schemas/task.json';

const ajv = new Ajv();
const validate = ajv.compile(taskSchema);

const task = { id: '123', title: 'Buy milk', status: 'pending' };
const valid = validate(task);

if (!valid) {
    console.error(validate.errors);
}
```

## OpenAPI Generation/Consumption

### Define API Schema

```yaml
# openapi.yaml
openapi: 3.0.0
info:
  title: Task API
  version: 1.0.0
paths:
  /tasks:
    get:
      summary: List tasks
      responses:
        '200':
          description: Success
          content:
            application/json:
              schema:
                type: array
                items:
                  $ref: '#/components/schemas/Task'
    post:
      summary: Create task
      requestBody:
        content:
          application/json:
            schema:
              $ref: '#/components/schemas/CreateTaskRequest'
      responses:
        '201':
          description: Created
components:
  schemas:
    Task:
      type: object
      properties:
        id: { type: string }
        title: { type: string }
        status: { type: string }
```

### Generate Client SDK

```bash
# Generate TypeScript client
npx openapi-generator-cli generate \
  -i openapi.yaml \
  -g typescript-axios \
  -o ./generated/api-client

# Generate Python client
openapi-generator-cli generate \
  -i openapi.yaml \
  -g python \
  -o ./generated/api-client
```

## GraphQL SDL Usage

### Define Schema

```graphql
# schema.graphql
type Task {
  id: ID!
  title: String!
  description: String
  status: TaskStatus!
  assignee: User
  createdAt: DateTime!
  updatedAt: DateTime!
}

enum TaskStatus {
  PENDING
  IN_PROGRESS
  COMPLETED
}

type Query {
  task(id: ID!): Task
  tasks(status: TaskStatus): [Task!]!
}

type Mutation {
  createTask(input: CreateTaskInput!): Task!
  updateTask(id: ID!, input: UpdateTaskInput!): Task!
}

input CreateTaskInput {
  title: String!
  description: String
  assigneeId: ID
}
```

### Generate Types

```bash
# Generate TypeScript types
npx graphql-codegen --config codegen.yml
```

## Protocol Buffers Usage

### Define Schema

```protobuf
// task.proto
syntax = "proto3";

package app.tasks;

message Task {
  string id = 1;
  string title = 2;
  string description = 3;
  TaskStatus status = 4;
  string assignee_id = 5;
  int64 created_at = 6;
  int64 updated_at = 7;
}

enum TaskStatus {
  PENDING = 0;
  IN_PROGRESS = 1;
  COMPLETED = 2;
}

message TaskList {
  repeated Task tasks = 1;
}
```

### Generate Code

```bash
# TypeScript
protoc --plugin=protoc-gen-ts=./node_modules/.bin/protoc-gen-ts \
  --ts_out=./generated \
  task.proto

# Python
protoc --python_out=./generated task.proto

# Rust
protoc --rust_out=./generated task.proto
```

## SDK Generation Examples

### TypeScript SDK from OpenAPI

```typescript
// generated/api-client/TasksApi.ts
export class TasksApi {
    async getTasks(status?: string): Promise<Task[]> {
        const response = await fetch(`/api/tasks?status=${status}`);
        return await response.json();
    }
    
    async createTask(request: CreateTaskRequest): Promise<Task> {
        const response = await fetch('/api/tasks', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify(request)
        });
        return await response.json();
    }
}
```

## Domain Event Schemas

### Define Event Schema

```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "TaskCompletedEvent",
  "type": "object",
  "properties": {
    "eventId": { "type": "string", "format": "uuid" },
    "eventType": { "const": "TaskCompleted" },
    "version": { "const": "1.0" },
    "timestamp": { "type": "string", "format": "date-time" },
    "data": {
      "type": "object",
      "properties": {
        "taskId": { "type": "string", "format": "uuid" },
        "completedBy": { "type": "string", "format": "uuid" },
        "completedAt": { "type": "string", "format": "date-time" }
      },
      "required": ["taskId", "completedBy", "completedAt"]
    }
  },
  "required": ["eventId", "eventType", "version", "timestamp", "data"]
}
```

## Versioning Strategies

### Semantic Versioning

```
v1.0.0 - Initial release
v1.1.0 - Add optional field (backward compatible)
v2.0.0 - Remove field (breaking change)
```

### API Versioning

```
/api/v1/tasks
/api/v2/tasks
```

### Schema Evolution

```protobuf
// v1
message Task {
  string id = 1;
  string title = 2;
}

// v2 (backward compatible)
message Task {
  string id = 1;
  string title = 2;
  string description = 3; // New optional field
}
```

## Summary

Cross-platform schema sharing enables:

- **Consistency**: Same data models across platforms
- **Type Safety**: Generated types prevent errors
- **Documentation**: Self-documenting APIs
- **Validation**: Automatic data validation

Key takeaways:

1. Use JSON Schema for data validation
2. Use OpenAPI for REST API contracts
3. Use GraphQL SDL for GraphQL APIs
4. Use Protocol Buffers for efficient serialization
5. Generate SDKs from schemas
6. Version schemas carefully
7. Share domain event schemas across systems

