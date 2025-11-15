# REST Controller Templates

## Overview

REST controllers (also called handlers, routes, or endpoints) are **primary adapters** in hexagonal architecture. They sit at the interfaces layer and handle HTTP requests/responses, translating external HTTP concerns into domain operations.

## Controller Responsibilities

REST controllers should:

- **Define routes**: Map HTTP methods and paths to handler functions
- **Validate requests**: Ensure incoming data meets requirements before processing
- **Invoke use cases**: Delegate business logic to application layer use cases
- **Map responses**: Transform domain results into HTTP responses
- **Handle errors**: Catch exceptions and return appropriate HTTP status codes
- **Document APIs**: Include OpenAPI/Swagger annotations where applicable

## What Controllers Should NOT Do

Controllers should NOT:

- ❌ Contain business logic (belongs in domain/application layers)
- ❌ Access databases directly (use repositories through use cases)
- ❌ Perform complex calculations (belongs in domain services)
- ❌ Handle cross-cutting concerns like auth (use middleware/filters)
- ❌ Know about other controllers or external systems

## Separation from Business Logic

The key principle: **Controllers are thin adapters that translate HTTP to domain operations.**

```
HTTP Request → Controller → Use Case → Domain Logic → Repository → Database
                  ↓
            HTTP Response
```

Controllers should:
1. Parse and validate HTTP input
2. Call a use case with validated data
3. Map the use case result to HTTP response
4. Return appropriate status code

All business rules, validation logic, and domain operations belong in the application and domain layers.

## HTTP Status Codes

Use appropriate status codes:

- **200 OK**: Successful GET, PUT, PATCH
- **201 Created**: Successful POST (resource created)
- **204 No Content**: Successful DELETE
- **400 Bad Request**: Invalid input, validation errors
- **401 Unauthorized**: Missing or invalid authentication
- **403 Forbidden**: Authenticated but not authorized
- **404 Not Found**: Resource doesn't exist
- **409 Conflict**: Conflict with current state (e.g., duplicate)
- **422 Unprocessable Entity**: Semantic validation errors
- **500 Internal Server Error**: Unexpected server errors

## Template Structure

Each template includes:

1. **Route Definitions**: GET, POST, PUT, DELETE endpoints
2. **Request Validation**: Input validation before processing
3. **Use Case Invocation**: Calling application layer use cases
4. **Response Mapping**: Converting domain results to DTOs
5. **Error Handling**: Catching exceptions and returning errors
6. **API Documentation**: OpenAPI/Swagger annotations (where supported)

## Available Templates

- `rest-controller.kt` - Kotlin (Spring Boot / Ktor)
- `rest-controller.php` - PHP (Symfony)
- `rest-controller.rs` - Rust (Axum / Actix)
- `rest-controller.go` - Go (Gin / Echo / Fiber)
- `rest-controller.ts` - TypeScript (NestJS / Express)
- `rest-controller.py` - Python (FastAPI / Flask / Django)
- `rest-controller.java` - Java (Spring Boot / Quarkus / Micronaut)
- `rest-controller.dart` - Dart (Shelf / Serverpod)

## Usage

### 1. Choose Your Language Template

Select the template matching your technology stack.

### 2. Replace Placeholders

Each template contains placeholders:

- `{{EntityName}}` - Entity name (e.g., Task, User, Order)
- `{{entityName}}` - Camelcase entity name (e.g., task, user, order)
- `{{entity-name}}` - Kebab-case entity name (e.g., task, user, order)
- `{{UseCaseName}}` - Use case name (e.g., CreateTask, GetUser)
- `{{package}}` - Package/namespace/module name
- `{{RequestDTO}}` - Request DTO name
- `{{ResponseDTO}}` - Response DTO name

### 3. Adapt to Your Framework

Each template provides a generic structure. Adapt it to your specific framework:

- **Spring Boot**: Use `@RestController`, `@RequestMapping`, `@Valid`
- **NestJS**: Use `@Controller`, `@Get`, `@Post`, `@Body`
- **FastAPI**: Use `@app.get`, `@app.post`, dependency injection
- **Symfony**: Use attributes/annotations, return `JsonResponse`
- **Axum**: Use `Router`, extractors, `Json` wrapper
- **Gin**: Use `router.GET`, `router.POST`, `c.JSON`

### 4. Add Framework-Specific Features

Enhance with framework capabilities:

- **Validation**: Use framework validators (class-validator, Pydantic, etc.)
- **Serialization**: Use framework serializers (Jackson, Serde, etc.)
- **Middleware**: Add auth, logging, rate limiting
- **Documentation**: Add OpenAPI/Swagger annotations
- **Testing**: Write integration tests for endpoints

## Example: Creating a Task Controller

### Step 1: Copy Template

Copy `rest-controller.ts` for a TypeScript NestJS project.

### Step 2: Replace Placeholders

```typescript
// Before
export class {{EntityName}}Controller {
  constructor(private readonly {{entityName}}Service: {{EntityName}}Service) {}
  
  @Get('{{entity-name}}/:id')
  async get{{EntityName}}(@Param('id') id: string): Promise<{{ResponseDTO}}> {
    // ...
  }
}

// After
export class TaskController {
  constructor(private readonly taskService: TaskService) {}
  
  @Get('tasks/:id')
  async getTask(@Param('id') id: string): Promise<TaskResponse> {
    // ...
  }
}
```

### Step 3: Implement Use Case Calls

```typescript
@Get('tasks/:id')
async getTask(@Param('id') id: string): Promise<TaskResponse> {
  const query = new GetTaskQuery(id);
  const task = await this.taskService.getTask(query);
  return TaskResponse.fromDomain(task);
}
```

### Step 4: Add Validation and Error Handling

```typescript
@Post('tasks')
async createTask(@Body() dto: CreateTaskRequest): Promise<TaskResponse> {
  try {
    const command = new CreateTaskCommand(dto.title, dto.description);
    const task = await this.taskService.createTask(command);
    return TaskResponse.fromDomain(task);
  } catch (error) {
    if (error instanceof ValidationError) {
      throw new BadRequestException(error.message);
    }
    throw new InternalServerErrorException('Failed to create task');
  }
}
```

## Testing Controllers

Test controllers through integration tests:

```typescript
describe('TaskController', () => {
  it('should create a task', async () => {
    const response = await request(app)
      .post('/tasks')
      .send({ title: 'Test Task', description: 'Test Description' })
      .expect(201);
    
    expect(response.body).toHaveProperty('id');
    expect(response.body.title).toBe('Test Task');
  });
  
  it('should return 404 for non-existent task', async () => {
    await request(app)
      .get('/tasks/non-existent-id')
      .expect(404);
  });
});
```

## Best Practices

1. **Keep controllers thin**: Delegate to use cases immediately
2. **Use DTOs**: Don't expose domain entities directly
3. **Validate early**: Validate input before calling use cases
4. **Handle errors gracefully**: Return meaningful error messages
5. **Use proper status codes**: Follow HTTP semantics
6. **Document your API**: Use OpenAPI/Swagger annotations
7. **Version your API**: Use URL versioning (e.g., `/api/v1/tasks`)
8. **Implement pagination**: For list endpoints, support pagination
9. **Use dependency injection**: Inject use cases/services
10. **Write integration tests**: Test the full HTTP request/response cycle

## Common Patterns

### Pagination

```typescript
@Get('tasks')
async listTasks(
  @Query('page') page: number = 1,
  @Query('limit') limit: number = 10
): Promise<PaginatedResponse<TaskResponse>> {
  const query = new ListTasksQuery(page, limit);
  const result = await this.taskService.listTasks(query);
  return {
    data: result.items.map(TaskResponse.fromDomain),
    page: result.page,
    limit: result.limit,
    total: result.total,
  };
}
```

### Filtering and Sorting

```typescript
@Get('tasks')
async listTasks(
  @Query('status') status?: string,
  @Query('sortBy') sortBy?: string,
  @Query('order') order?: 'asc' | 'desc'
): Promise<TaskResponse[]> {
  const query = new ListTasksQuery({ status, sortBy, order });
  const tasks = await this.taskService.listTasks(query);
  return tasks.map(TaskResponse.fromDomain);
}
```

### Bulk Operations

```typescript
@Post('tasks/bulk')
async createTasks(@Body() dto: CreateTasksRequest): Promise<TaskResponse[]> {
  const commands = dto.tasks.map(t => new CreateTaskCommand(t.title, t.description));
  const tasks = await this.taskService.createTasks(commands);
  return tasks.map(TaskResponse.fromDomain);
}
```

### File Upload

```typescript
@Post('tasks/:id/attachment')
@UseInterceptors(FileInterceptor('file'))
async uploadAttachment(
  @Param('id') id: string,
  @UploadedFile() file: Express.Multer.File
): Promise<void> {
  const command = new UploadAttachmentCommand(id, file.buffer, file.originalname);
  await this.taskService.uploadAttachment(command);
}
```

## Framework-Specific Notes

### Spring Boot (Kotlin/Java)

- Use `@RestController` and `@RequestMapping`
- Use `@Valid` for validation
- Use `ResponseEntity<T>` for fine-grained control
- Use `@ExceptionHandler` for error handling

### NestJS (TypeScript)

- Use `@Controller` and HTTP method decorators
- Use `class-validator` for validation
- Use exception filters for error handling
- Use interceptors for cross-cutting concerns

### FastAPI (Python)

- Use function decorators (`@app.get`, `@app.post`)
- Use Pydantic models for validation
- Use dependency injection for services
- Use exception handlers for error handling

### Symfony (PHP)

- Use attributes/annotations for routing
- Use Symfony Validator for validation
- Return `JsonResponse` objects
- Use event listeners for error handling

### Axum (Rust)

- Use `Router` with method routing
- Use extractors for request parsing
- Use `Json<T>` for JSON responses
- Use middleware for error handling

### Gin/Echo/Fiber (Go)

- Use router methods (`GET`, `POST`, etc.)
- Use binding for request parsing
- Use `c.JSON` for JSON responses
- Use middleware for error handling

## Related Templates

- **Use Case Templates**: `templates/application/use-case/`
- **Command/Query Templates**: `templates/application/cqrs/`
- **DTO Templates**: Create DTOs for request/response mapping
- **Entity Templates**: `templates/domain/entity/`

## Additional Resources

- **Best Practices**: `best-practices/architecture/hexagonal-architecture.md`
- **Knowledge Base**: `knowledge-base/architecture/hexagonal-implementation-guide.md`
- **Boilerplates**: See framework-specific boilerplates for complete examples
