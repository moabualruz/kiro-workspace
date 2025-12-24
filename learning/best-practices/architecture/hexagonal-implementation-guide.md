# Hexagonal Architecture Implementation Guide

**Purpose**: Comprehensive guide to implementing hexagonal (ports and adapters) architecture.

**Applies To**: All projects seeking clean architecture with technology independence.

---

## Core Concepts

### Hexagon Structure
```
┌─────────────────────────────────────────┐
│         Application Core                │
│  (Business Logic, Domain Models)        │
├─────────────────────────────────────────┤
│  Ports (Interfaces)                     │
│  ├─ Input Ports (Use Cases)             │
│  └─ Output Ports (Repositories, etc.)   │
├─────────────────────────────────────────┤
│  Adapters (Implementations)             │
│  ├─ Input Adapters (Controllers, CLI)   │
│  └─ Output Adapters (DB, APIs, etc.)    │
└─────────────────────────────────────────┘
```

### Key Principles

1. **Independence**: Core logic independent of frameworks
2. **Testability**: Easy to test without external dependencies
3. **Flexibility**: Easy to swap implementations
4. **Clarity**: Clear separation of concerns

---

## Layer Structure

### 1. Domain Layer (Core)
```typescript
// Domain entities
export class User {
  constructor(
    public id: string,
    public email: string,
    public name: string
  ) {}

  isValid(): boolean {
    return this.email.includes('@') && this.name.length > 0;
  }
}

// Domain services
export class UserDomainService {
  canCreateUser(email: string): boolean {
    return email.includes('@');
  }
}

// Domain events
export class UserCreatedEvent {
  constructor(
    public userId: string,
    public email: string,
    public timestamp: Date
  ) {}
}
```

### 2. Application Layer (Use Cases)
```typescript
// Input ports (interfaces)
export interface CreateUserUseCase {
  execute(request: CreateUserRequest): Promise<CreateUserResponse>;
}

export interface UserRepository {
  save(user: User): Promise<void>;
  findById(id: string): Promise<User | null>;
}

export interface EmailService {
  send(to: string, subject: string, body: string): Promise<void>;
}

// Use case implementation
export class CreateUserUseCaseImpl implements CreateUserUseCase {
  constructor(
    private userRepository: UserRepository,
    private emailService: EmailService,
    private domainService: UserDomainService
  ) {}

  async execute(request: CreateUserRequest): Promise<CreateUserResponse> {
    // Validate
    if (!this.domainService.canCreateUser(request.email)) {
      throw new InvalidEmailError();
    }

    // Create domain entity
    const user = new User(
      generateId(),
      request.email,
      request.name
    );

    // Persist
    await this.userRepository.save(user);

    // Send email
    await this.emailService.send(
      user.email,
      'Welcome',
      'Welcome to our app'
    );

    return {
      userId: user.id,
      email: user.email
    };
  }
}
```

### 3. Infrastructure Layer (Adapters)

**Input Adapter (HTTP Controller)**:
```typescript
@Controller('/users')
export class UserController {
  constructor(private createUserUseCase: CreateUserUseCase) {}

  @Post()
  async create(@Body() request: CreateUserRequest): Promise<CreateUserResponse> {
    return this.createUserUseCase.execute(request);
  }
}
```

**Output Adapter (Database Repository)**:
```typescript
@Injectable()
export class UserRepositoryImpl implements UserRepository {
  constructor(private db: Database) {}

  async save(user: User): Promise<void> {
    await this.db.query(
      'INSERT INTO users (id, email, name) VALUES (?, ?, ?)',
      [user.id, user.email, user.name]
    );
  }

  async findById(id: string): Promise<User | null> {
    const row = await this.db.queryOne(
      'SELECT * FROM users WHERE id = ?',
      [id]
    );
    
    if (!row) return null;
    
    return new User(row.id, row.email, row.name);
  }
}
```

**Output Adapter (Email Service)**:
```typescript
@Injectable()
export class EmailServiceImpl implements EmailService {
  constructor(private mailer: Mailer) {}

  async send(to: string, subject: string, body: string): Promise<void> {
    await this.mailer.send({
      to,
      subject,
      body
    });
  }
}
```

---

## Dependency Injection

### Configuration
```typescript
// app.module.ts
@Module({
  controllers: [UserController],
  providers: [
    // Use cases
    {
      provide: CreateUserUseCase,
      useClass: CreateUserUseCaseImpl
    },
    
    // Domain services
    UserDomainService,
    
    // Output adapters
    {
      provide: UserRepository,
      useClass: UserRepositoryImpl
    },
    {
      provide: EmailService,
      useClass: EmailServiceImpl
    },
    
    // Infrastructure
    Database,
    Mailer
  ]
})
export class AppModule {}
```

### Testing with Mocks
```typescript
describe('CreateUserUseCase', () => {
  let useCase: CreateUserUseCase;
  let userRepository: UserRepository;
  let emailService: EmailService;

  beforeEach(() => {
    // Create mocks
    userRepository = {
      save: jest.fn(),
      findById: jest.fn()
    };
    
    emailService = {
      send: jest.fn()
    };
    
    const domainService = new UserDomainService();
    
    useCase = new CreateUserUseCaseImpl(
      userRepository,
      emailService,
      domainService
    );
  });

  it('should create user and send email', async () => {
    const request = {
      email: 'user@example.com',
      name: 'John Doe'
    };

    const response = await useCase.execute(request);

    expect(userRepository.save).toHaveBeenCalled();
    expect(emailService.send).toHaveBeenCalledWith(
      'user@example.com',
      expect.any(String),
      expect.any(String)
    );
    expect(response.email).toBe('user@example.com');
  });
});
```

---

## Project Structure

### Recommended Layout
```
src/
├── domain/
│   ├── entities/
│   │   ├── user.ts
│   │   └── order.ts
│   ├── services/
│   │   ├── user-domain.service.ts
│   │   └── order-domain.service.ts
│   └── events/
│       ├── user-created.event.ts
│       └── order-placed.event.ts
├── application/
│   ├── use-cases/
│   │   ├── create-user/
│   │   │   ├── create-user.use-case.ts
│   │   │   ├── create-user.request.ts
│   │   │   └── create-user.response.ts
│   │   └── place-order/
│   │       ├── place-order.use-case.ts
│   │       ├── place-order.request.ts
│   │       └── place-order.response.ts
│   └── ports/
│       ├── user.repository.ts
│       ├── order.repository.ts
│       ├── email.service.ts
│       └── payment.gateway.ts
├── infrastructure/
│   ├── adapters/
│   │   ├── repositories/
│   │   │   ├── user.repository.impl.ts
│   │   │   └── order.repository.impl.ts
│   │   ├── services/
│   │   │   ├── email.service.impl.ts
│   │   │   └── payment.gateway.impl.ts
│   │   └── persistence/
│   │       └── database.ts
│   └── config/
│       └── dependency-injection.ts
├── interfaces/
│   ├── http/
│   │   ├── controllers/
│   │   │   ├── user.controller.ts
│   │   │   └── order.controller.ts
│   │   └── dto/
│   │       ├── create-user.dto.ts
│   │       └── place-order.dto.ts
│   ├── cli/
│   │   └── commands/
│   │       └── create-user.command.ts
│   └── graphql/
│       ├── resolvers/
│       │   ├── user.resolver.ts
│       │   └── order.resolver.ts
│       └── types/
│           ├── user.type.ts
│           └── order.type.ts
└── app.module.ts
```

---

## Multi-Adapter Pattern

### Multiple Input Adapters
```typescript
// HTTP Adapter
@Controller('/users')
export class UserHttpController {
  constructor(private createUserUseCase: CreateUserUseCase) {}

  @Post()
  async create(@Body() dto: CreateUserDto): Promise<CreateUserResponse> {
    return this.createUserUseCase.execute(dto);
  }
}

// CLI Adapter
@Command({
  name: 'create-user',
  description: 'Create a new user'
})
export class CreateUserCommand {
  constructor(private createUserUseCase: CreateUserUseCase) {}

  @Option({
    flags: '-e, --email <email>',
    description: 'User email'
  })
  email: string;

  @Option({
    flags: '-n, --name <name>',
    description: 'User name'
  })
  name: string;

  async run(): Promise<void> {
    const response = await this.createUserUseCase.execute({
      email: this.email,
      name: this.name
    });
    console.log(`User created: ${response.userId}`);
  }
}

// GraphQL Adapter
@Resolver()
export class UserResolver {
  constructor(private createUserUseCase: CreateUserUseCase) {}

  @Mutation()
  async createUser(@Args() args: CreateUserArgs): Promise<User> {
    return this.createUserUseCase.execute(args);
  }
}
```

### Multiple Output Adapters
```typescript
// Database Repository
@Injectable()
export class UserRepositoryDb implements UserRepository {
  constructor(private db: Database) {}

  async save(user: User): Promise<void> {
    // Save to database
  }
}

// Cache Repository (Decorator)
@Injectable()
export class UserRepositoryCache implements UserRepository {
  constructor(
    private db: UserRepositoryDb,
    private cache: Cache
  ) {}

  async save(user: User): Promise<void> {
    await this.db.save(user);
    await this.cache.set(`user:${user.id}`, user);
  }

  async findById(id: string): Promise<User | null> {
    const cached = await this.cache.get(`user:${id}`);
    if (cached) return cached;

    const user = await this.db.findById(id);
    if (user) {
      await this.cache.set(`user:${id}`, user);
    }
    return user;
  }
}

// Configuration
@Module({
  providers: [
    UserRepositoryDb,
    {
      provide: UserRepository,
      useClass: UserRepositoryCache
    }
  ]
})
export class RepositoryModule {}
```

---

## Language-Specific Implementation

### TypeScript/NestJS
```typescript
// Domain
export class User {
  constructor(
    public id: string,
    public email: string,
    public name: string
  ) {}
}

// Application
export interface UserRepository {
  save(user: User): Promise<void>;
}

@Injectable()
export class CreateUserUseCase {
  constructor(private userRepository: UserRepository) {}

  async execute(request: CreateUserRequest): Promise<void> {
    const user = new User(generateId(), request.email, request.name);
    await this.userRepository.save(user);
  }
}

// Infrastructure
@Injectable()
export class UserRepositoryImpl implements UserRepository {
  constructor(private db: Database) {}

  async save(user: User): Promise<void> {
    await this.db.query('INSERT INTO users VALUES (?, ?, ?)', [user.id, user.email, user.name]);
  }
}

// Interface
@Controller('/users')
export class UserController {
  constructor(private createUserUseCase: CreateUserUseCase) {}

  @Post()
  async create(@Body() dto: CreateUserDto): Promise<void> {
    await this.createUserUseCase.execute(dto);
  }
}
```

### Python/FastAPI
```python
# Domain
class User:
    def __init__(self, id: str, email: str, name: str):
        self.id = id
        self.email = email
        self.name = name

# Application
class UserRepository(ABC):
    @abstractmethod
    async def save(self, user: User) -> None:
        pass

class CreateUserUseCase:
    def __init__(self, user_repository: UserRepository):
        self.user_repository = user_repository

    async def execute(self, request: CreateUserRequest) -> None:
        user = User(generate_id(), request.email, request.name)
        await self.user_repository.save(user)

# Infrastructure
class UserRepositoryImpl(UserRepository):
    def __init__(self, db: Database):
        self.db = db

    async def save(self, user: User) -> None:
        await self.db.query(
            'INSERT INTO users VALUES (?, ?, ?)',
            [user.id, user.email, user.name]
        )

# Interface
@app.post('/users')
async def create_user(request: CreateUserRequest, use_case: CreateUserUseCase = Depends()):
    await use_case.execute(request)
```

### Rust/Axum
```rust
// Domain
pub struct User {
    pub id: String,
    pub email: String,
    pub name: String,
}

// Application
#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn save(&self, user: &User) -> Result<()>;
}

pub struct CreateUserUseCase {
    user_repository: Arc<dyn UserRepository>,
}

impl CreateUserUseCase {
    pub async fn execute(&self, request: CreateUserRequest) -> Result<()> {
        let user = User {
            id: generate_id(),
            email: request.email,
            name: request.name,
        };
        self.user_repository.save(&user).await
    }
}

// Infrastructure
pub struct UserRepositoryImpl {
    db: Arc<Database>,
}

#[async_trait]
impl UserRepository for UserRepositoryImpl {
    async fn save(&self, user: &User) -> Result<()> {
        self.db.query(
            "INSERT INTO users VALUES (?, ?, ?)",
            [&user.id, &user.email, &user.name],
        ).await
    }
}

// Interface
async fn create_user(
    State(use_case): State<Arc<CreateUserUseCase>>,
    Json(request): Json<CreateUserRequest>,
) -> Result<()> {
    use_case.execute(request).await
}
```

---

## Testing Strategy

### Unit Tests (Domain)
```typescript
describe('User', () => {
  it('should create valid user', () => {
    const user = new User('1', 'user@example.com', 'John');
    expect(user.isValid()).toBe(true);
  });

  it('should reject invalid email', () => {
    const user = new User('1', 'invalid', 'John');
    expect(user.isValid()).toBe(false);
  });
});
```

### Integration Tests (Use Cases)
```typescript
describe('CreateUserUseCase', () => {
  it('should create user with mocked repository', async () => {
    const mockRepository: UserRepository = {
      save: jest.fn(),
      findById: jest.fn()
    };

    const useCase = new CreateUserUseCase(mockRepository);
    await useCase.execute({ email: 'user@example.com', name: 'John' });

    expect(mockRepository.save).toHaveBeenCalled();
  });
});
```

### End-to-End Tests (Full Stack)
```typescript
describe('User API', () => {
  it('should create user via HTTP', async () => {
    const response = await request(app)
      .post('/users')
      .send({ email: 'user@example.com', name: 'John' });

    expect(response.status).toBe(201);
    expect(response.body.userId).toBeDefined();
  });
});
```

---

## Related Documents

- [Architecture Standards](../../.ai/control-sack/architecture-standards.md) - Architectural guidance
- [Quality Standards](../../.ai/control-sack/quality-standards.md) - Quality and testing requirements
- [Templates and Boilerplates](../../.ai/control-sack/templates-boilerplates.md) - Project templates
