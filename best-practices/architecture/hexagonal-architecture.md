# Standard: Hexagonal Architecture

## Description

Hexagonal Architecture (also known as Ports and Adapters) is an architectural pattern that isolates the core domain logic from external concerns. It allows the application to be equally driven by users, programs, automated test suites, or batch scripts.

## Applicability

This standard applies to:

- Projects requiring technology independence
- Systems with multiple integration points
- Applications where testability is critical
- Long-term maintainable projects
- Systems with evolving external dependencies

## Requirements

1. **Define Core Domain**
   - Isolate business logic
   - Remove external dependencies
   - Support multiple implementations
   - Enable independent testing

2. **Implement Ports**
   - Define interfaces for external interactions
   - Separate inbound and outbound ports
   - Support multiple implementations
   - Enable technology switching

3. **Implement Adapters**
   - Adapt external systems to ports
   - Handle protocol translation
   - Support multiple adapters per port
   - Enable testing with mock adapters

4. **Support Multiple Implementations**
   - REST adapter for HTTP
   - Database adapter for persistence
   - Message queue adapter for async
   - CLI adapter for command-line

## Implementation

### Step 1: Separate Domain from Infrastructure

```
src/
├── domain/
│   ├── entities/
│   ├── value-objects/
│   ├── services/
│   └── ports/
├── adapters/
│   ├── inbound/
│   │   ├── rest/
│   │   └── cli/
│   └── outbound/
│       ├── database/
│       └── messaging/
└── application/
    └── use-cases/
```

### Step 2: Define Port Interfaces

```typescript
// Outbound port
interface UserRepository {
  findById(id: string): Promise<User>;
  save(user: User): Promise<User>;
}

// Inbound port
interface CreateUserUseCase {
  execute(email: string, name: string): Promise<User>;
}
```

### Step 3: Implement Adapters

Create adapters for each external system.

### Step 4: Support Testing

- Use mock adapters for testing
- Test domain logic independently
- Test adapters independently
- Support integration testing

## Examples

### TypeScript/NestJS Hexagonal

```typescript
// Domain (core)
export class User {
  constructor(public id: string, public email: string, public name: string) {}
}

// Port (interface)
export interface IUserRepository {
  findById(id: string): Promise<User | null>;
  save(user: User): Promise<User>;
}

// Use Case
export class CreateUserUseCase {
  constructor(private userRepository: IUserRepository) {}

  async execute(email: string, name: string): Promise<User> {
    const user = new User(uuid(), email, name);
    return this.userRepository.save(user);
  }
}

// Adapter (REST)
@Controller('users')
export class UserController {
  constructor(private createUserUseCase: CreateUserUseCase) {}

  @Post()
  async create(@Body() dto: CreateUserDto) {
    return this.createUserUseCase.execute(dto.email, dto.name);
  }
}

// Adapter (Database)
@Injectable()
export class UserRepositoryAdapter implements IUserRepository {
  constructor(private db: Database) {}

  async findById(id: string): Promise<User | null> {
    return this.db.query('SELECT * FROM users WHERE id = ?', [id]);
  }

  async save(user: User): Promise<User> {
    await this.db.query(
      'INSERT INTO users (id, email, name) VALUES (?, ?, ?)',
      [user.id, user.email, user.name]
    );
    return user;
  }
}
```

## Related Standards

- [Layered Architecture](./layered-architecture.md)
- [Dependency Injection](./dependency-injection.md)
- [Repository Pattern](./repository-pattern.md)

## Sources

- **Pattern**: Hexagonal Architecture by Alistair Cockburn
- **Extracted from**: 2 workspace documents
- **Industry Standard**: Recommended for long-term maintainability
- **References**:
  - Hexagonal Architecture by Alistair Cockburn
  - Clean Architecture by Robert C. Martin

## Traceability

**Source Requirements**:
- Requirement 3.2: Generalize patterns into reusable standards
- Requirement 3.3: Convert specific requirements into best practices
- Requirement 3.4: Ensure standards are measurable and actionable

**Related Acceptance Criteria**:
- 3.2.1: Patterns identified and generalized
- 3.3.1: Standards converted to best practices
- 3.4.1: Standards are traceable to source requirements
