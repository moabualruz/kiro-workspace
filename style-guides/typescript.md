# TypeScript Style Guide

## Overview

This style guide provides comprehensive coding standards for TypeScript development, covering both backend (NestJS) and frontend (SvelteKit) applications. It emphasizes type safety, modern ES6+ features, and framework-specific best practices for 2024-2025.

## Philosophy

- **Type Safety**: Leverage TypeScript's type system to catch errors at compile time
- **Strict Mode**: Always use strict TypeScript configuration
- **Explicit Over Implicit**: Make types and intentions clear
- **Modern JavaScript**: Use ES6+ features and async/await
- **Functional Patterns**: Prefer immutability and pure functions where appropriate

## Naming Conventions

### General Rules

- Use **camelCase** for variables, functions, and parameters
- Use **PascalCase** for classes, interfaces, types, and enums
- Use **SCREAMING_SNAKE_CASE** for constants
- Use **camelCase** for file names (except components: PascalCase)
- Prefix interfaces with `I` only when necessary for disambiguation
- Prefix type parameters with `T` (e.g., `TData`, `TError`)

### Types and Interfaces

```typescript
// ✅ Good
interface User {
  id: string;
  email: string;
  name: string;
}

type UserId = string;

class UserRepository {
  // implementation
}

enum TaskStatus {
  Pending = 'PENDING',
  InProgress = 'IN_PROGRESS',
  Completed = 'COMPLETED',
}

// ❌ Bad
interface user {
  // lowercase
}

interface IUser {
  // unnecessary I prefix
}

class user_repository {
  // snake_case
}
```

### Functions and Variables

```typescript
// ✅ Good
const userName = 'John Doe';
const isProcessing = true;
const MAX_RETRY_ATTEMPTS = 3;

function calculateTotalPrice(items: Item[]): Money {
  // implementation
}

const fetchUser = async (id: UserId): Promise<User> => {
  // implementation
};

// ❌ Bad
const UserName = 'John Doe';
const user_name = 'John Doe';
const maxRetryAttempts = 3; // should be SCREAMING_SNAKE_CASE

function CalculateTotalPrice(items: Item[]): Money {
  // PascalCase for functions
}
```

## TypeScript Configuration

### tsconfig.json

```json
{
  "compilerOptions": {
    "target": "ES2022",
    "module": "ESNext",
    "lib": ["ES2022"],
    "moduleResolution": "bundler",
    "strict": true,
    "esModuleInterop": true,
    "skipLibCheck": true,
    "forceConsistentCasingInFileNames": true,
    "resolveJsonModule": true,
    "isolatedModules": true,
    "noUnusedLocals": true,
    "noUnusedParameters": true,
    "noImplicitReturns": true,
    "noFallthroughCasesInSwitch": true,
    "noUncheckedIndexedAccess": true,
    "exactOptionalPropertyTypes": true
  }
}
```

## Type System

### Avoid `any`

```typescript
// ❌ Bad
function process(data: any): any {
  return data;
}

// ✅ Good - use unknown for truly unknown types
function process(data: unknown): string {
  if (typeof data === 'string') {
    return data;
  }
  return String(data);
}

// ✅ Good - use generics
function process<T>(data: T): T {
  return data;
}
```

### Use Type Inference

```typescript
// ✅ Good - let TypeScript infer
const user = {
  id: '123',
  name: 'John',
};

const numbers = [1, 2, 3];

// ❌ Bad - unnecessary type annotation
const user: { id: string; name: string } = {
  id: '123',
  name: 'John',
};
```

### Union and Intersection Types

```typescript
// ✅ Good - union types
type Result<T> = Success<T> | Failure;

interface Success<T> {
  type: 'success';
  data: T;
}

interface Failure {
  type: 'failure';
  error: Error;
}

// ✅ Good - intersection types
type UserWithTimestamps = User & {
  createdAt: Date;
  updatedAt: Date;
};
```

### Utility Types

```typescript
// ✅ Good - use built-in utility types
type PartialUser = Partial<User>;
type RequiredUser = Required<User>;
type ReadonlyUser = Readonly<User>;
type UserKeys = keyof User;
type UserEmail = Pick<User, 'email'>;
type UserWithoutEmail = Omit<User, 'email'>;
type UserRecord = Record<string, User>;
```

### Type Guards

```typescript
// ✅ Good - type guards
function isUser(value: unknown): value is User {
  return (
    typeof value === 'object' &&
    value !== null &&
    'id' in value &&
    'email' in value
  );
}

// Usage
if (isUser(data)) {
  console.log(data.email); // TypeScript knows data is User
}

// ✅ Good - discriminated unions
type Shape =
  | { kind: 'circle'; radius: number }
  | { kind: 'rectangle'; width: number; height: number };

function area(shape: Shape): number {
  switch (shape.kind) {
    case 'circle':
      return Math.PI * shape.radius ** 2;
    case 'rectangle':
      return shape.width * shape.height;
  }
}
```

## Async/Await

### Prefer async/await over Promises

```typescript
// ✅ Good - async/await
async function fetchUser(id: UserId): Promise<User> {
  const response = await fetch(`/api/users/${id}`);
  if (!response.ok) {
    throw new Error('Failed to fetch user');
  }
  return response.json();
}

// ❌ Bad - promise chains
function fetchUser(id: UserId): Promise<User> {
  return fetch(`/api/users/${id}`)
    .then((response) => {
      if (!response.ok) {
        throw new Error('Failed to fetch user');
      }
      return response.json();
    });
}
```

### Error Handling

```typescript
// ✅ Good - try/catch with async/await
async function createUser(request: CreateUserRequest): Promise<User> {
  try {
    const user = await userService.create(request);
    return user;
  } catch (error) {
    if (error instanceof ValidationError) {
      throw new BadRequestError(error.message);
    }
    throw new InternalServerError('Failed to create user');
  }
}

// ✅ Good - Promise.all for concurrent operations
async function fetchUserData(userId: UserId): Promise<UserData> {
  const [profile, settings, preferences] = await Promise.all([
    fetchProfile(userId),
    fetchSettings(userId),
    fetchPreferences(userId),
  ]);

  return { profile, settings, preferences };
}
```

## NestJS Specific Patterns

### Dependency Injection

```typescript
// ✅ Good - constructor injection
@Injectable()
export class UserService {
  constructor(
    private readonly userRepository: UserRepository,
    private readonly emailService: EmailService,
  ) {}

  async createUser(request: CreateUserRequest): Promise<User> {
    const user = new User(request.email, request.name);
    await this.userRepository.save(user);
    await this.emailService.sendWelcomeEmail(user);
    return user;
  }
}
```

### Controllers

```typescript
// ✅ Good - NestJS controller
@Controller('users')
export class UserController {
  constructor(private readonly userService: UserService) {}

  @Get(':id')
  async getUser(@Param('id') id: string): Promise<UserResponse> {
    const user = await this.userService.findById(id);
    if (!user) {
      throw new NotFoundException('User not found');
    }
    return UserResponse.from(user);
  }

  @Post()
  @HttpCode(HttpStatus.CREATED)
  async createUser(
    @Body() request: CreateUserRequest,
  ): Promise<UserResponse> {
    const user = await this.userService.createUser(request);
    return UserResponse.from(user);
  }

  @Put(':id')
  async updateUser(
    @Param('id') id: string,
    @Body() request: UpdateUserRequest,
  ): Promise<UserResponse> {
    const user = await this.userService.updateUser(id, request);
    return UserResponse.from(user);
  }
}
```

### DTOs and Validation

```typescript
// ✅ Good - DTO with class-validator
import { IsEmail, IsNotEmpty, MinLength } from 'class-validator';

export class CreateUserRequest {
  @IsEmail()
  @IsNotEmpty()
  email!: string;

  @IsNotEmpty()
  @MinLength(2)
  name!: string;
}
```

### Exception Filters

```typescript
// ✅ Good - global exception filter
@Catch()
export class GlobalExceptionFilter implements ExceptionFilter {
  catch(exception: unknown, host: ArgumentsHost): void {
    const ctx = host.switchToHttp();
    const response = ctx.getResponse<Response>();

    if (exception instanceof HttpException) {
      response.status(exception.getStatus()).json({
        statusCode: exception.getStatus(),
        message: exception.message,
      });
    } else {
      response.status(HttpStatus.INTERNAL_SERVER_ERROR).json({
        statusCode: HttpStatus.INTERNAL_SERVER_ERROR,
        message: 'Internal server error',
      });
    }
  }
}
```

## Formatting and Style

### Prettier Configuration

```json
{
  "semi": true,
  "trailingComma": "all",
  "singleQuote": true,
  "printWidth": 80,
  "tabWidth": 2,
  "arrowParens": "always"
}
```

### ESLint Configuration

```json
{
  "extends": [
    "eslint:recommended",
    "plugin:@typescript-eslint/recommended",
    "plugin:@typescript-eslint/recommended-requiring-type-checking",
    "prettier"
  ],
  "rules": {
    "@typescript-eslint/explicit-function-return-type": "error",
    "@typescript-eslint/no-explicit-any": "error",
    "@typescript-eslint/no-unused-vars": "error",
    "@typescript-eslint/strict-boolean-expressions": "error"
  }
}
```

## Testing

### Jest/Vitest Tests

```typescript
// ✅ Good - descriptive test names
describe('UserService', () => {
  let userService: UserService;
  let userRepository: jest.Mocked<UserRepository>;

  beforeEach(() => {
    userRepository = {
      save: jest.fn(),
      findById: jest.fn(),
    } as any;

    userService = new UserService(userRepository);
  });

  describe('createUser', () => {
    it('should create user when valid data provided', async () => {
      // Arrange
      const request: CreateUserRequest = {
        email: 'user@example.com',
        name: 'John Doe',
      };

      userRepository.save.mockResolvedValue(undefined);

      // Act
      const user = await userService.createUser(request);

      // Assert
      expect(user.email).toBe(request.email);
      expect(userRepository.save).toHaveBeenCalledWith(
        expect.objectContaining({
          email: request.email,
        }),
      );
    });

    it('should throw error when email is invalid', async () => {
      // Arrange
      const request: CreateUserRequest = {
        email: 'invalid-email',
        name: 'John Doe',
      };

      // Act & Assert
      await expect(userService.createUser(request)).rejects.toThrow(
        'Invalid email',
      );
    });
  });
});
```

## Documentation

### TSDoc Comments

```typescript
/**
 * Represents a user in the system.
 */
export interface User {
  /** Unique identifier */
  id: UserId;
  /** Email address */
  email: string;
  /** Full name */
  name: string;
}

/**
 * Creates a new user in the system.
 *
 * @param request - The user creation request
 * @returns The created user
 * @throws {ValidationError} If the email format is invalid
 * @throws {DuplicateEmailError} If the email already exists
 *
 * @example
 * ```typescript
 * const user = await createUser({
 *   email: 'user@example.com',
 *   name: 'John Doe',
 * });
 * ```
 */
export async function createUser(
  request: CreateUserRequest,
): Promise<User> {
  // implementation
}
```

## Common Patterns

### Readonly Properties

```typescript
// ✅ Good - readonly for immutability
interface User {
  readonly id: UserId;
  readonly email: string;
  name: string; // mutable
}

class Task {
  constructor(
    public readonly id: TaskId,
    public title: string,
  ) {}
}
```

### Optional Chaining and Nullish Coalescing

```typescript
// ✅ Good - optional chaining
const email = user?.profile?.email;

// ✅ Good - nullish coalescing
const port = config.port ?? 8080;

// ❌ Bad - old style
const email = user && user.profile && user.profile.email;
const port = config.port || 8080; // wrong for 0
```

### Array Methods

```typescript
// ✅ Good - functional array methods
const activeUsers = users.filter((u) => u.isActive);
const userEmails = users.map((u) => u.email);
const hasAdmin = users.some((u) => u.isAdmin);
const allActive = users.every((u) => u.isActive);
```

## Summary

- Use strict TypeScript configuration
- Avoid `any`, use `unknown` or generics
- Prefer async/await over promise chains
- Follow NestJS patterns for backend
- Use Prettier and ESLint for consistency
- Write comprehensive tests with Jest/Vitest
- Document public APIs with TSDoc
- Leverage TypeScript's type system fully

