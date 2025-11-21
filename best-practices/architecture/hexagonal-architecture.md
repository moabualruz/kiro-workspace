# Hexagonal Architecture Best Practices

## Overview

Hexagonal Architecture, also known as Ports and Adapters pattern, was introduced by Alistair Cockburn in 2005. It creates loosely coupled architectures where business logic is isolated from infrastructure concerns, enabling independent testing, technology flexibility, and long-term maintainability.

## Core Concepts

### The Hexagon Metaphor

Think of your application as a hexagon:

- **Inside**: Core business logic (domain and use cases)
- **Outside**: Infrastructure and interfaces (UI, databases, APIs, messaging)
- **Ports**: Abstractions defining how the core communicates with the outside
- **Adapters**: Concrete implementations of ports for specific technologies

### Key Principle

**The application core should have no knowledge of external concerns.** Business logic must not depend on frameworks, databases, or delivery mechanisms.

## Layer Responsibilities

### 1. Domain Layer (Core)

**Purpose**: Contains pure business logic and domain models

**Responsibilities**:

- Define entities and value objects
- Implement business rules and invariants
- Define domain services for complex operations
- Emit domain events
- Define repository interfaces (ports)

**Rules**:

- ✅ No framework dependencies
- ✅ No infrastructure code
- ✅ No annotations from external libraries
- ✅ Pure business logic only
- ❌ Never import from outer layers
- ❌ No database or HTTP concerns

**Example** (Pseudo-code):

```
class BankAccount {
  id: AccountId
  balance: Money
  
  deposit(amount: Money) {
    if (amount <= 0) throw InvalidAmountError
    this.balance = this.balance.add(amount)
    emit(MoneyDepositedEvent)
  }
  
  withdraw(amount: Money) {
    if (amount > this.balance) throw InsufficientFundsError
    this.balance = this.balance.subtract(amount)
    emit(MoneyWithdrawnEvent)
  }
}
```

### 2. Application Layer (Use Cases)

**Purpose**: Orchestrates domain objects to fulfill use cases

**Responsibilities**:

- Define use case interfaces (primary ports)
- Coordinate domain objects
- Manage transactions
- Handle application-level validation
- Transform between domain models and DTOs

**Rules**:

- ✅ Depends on domain layer only
- ✅ Defines interfaces for infrastructure needs
- ✅ Technology-agnostic
- ❌ No direct infrastructure dependencies
- ❌ No framework-specific code

**Example** (Pseudo-code):

```
interface DepositMoneyUseCase {
  execute(accountId: string, amount: number): Result
}

class DepositMoneyService implements DepositMoneyUseCase {
  constructor(
    private accountRepository: AccountRepository  // Port
  ) {}
  
  execute(accountId: string, amount: number): Result {
    account = this.accountRepository.findById(accountId)
    account.deposit(Money.of(amount))
    this.accountRepository.save(account)
    return Success()
  }
}
```

### 3. Infrastructure Layer (Adapters)

**Purpose**: Implements technical details and external integrations

**Responsibilities**:

- Implement repository interfaces (driven adapters)
- Integrate with databases, APIs, file systems
- Handle persistence mapping
- Implement messaging and event publishing
- Manage external service clients

**Rules**:

- ✅ Implements ports defined in domain/application
- ✅ Contains all framework-specific code
- ✅ Handles data transformation
- ❌ Never contains business logic
- ❌ Never called directly by domain

**Example** (Pseudo-code):

```
class PostgresAccountRepository implements AccountRepository {
  constructor(private db: DatabaseClient) {}
  
  findById(id: string): BankAccount {
    row = this.db.query("SELECT * FROM accounts WHERE id = ?", id)
    return this.mapToDomain(row)
  }
  
  save(account: BankAccount): void {
    data = this.mapToDatabase(account)
    this.db.execute("UPDATE accounts SET ...", data)
  }
}
```

### 4. Interfaces Layer (Entry Points)

**Purpose**: Provides entry points for external actors

**Responsibilities**:

- Implement REST/GraphQL controllers (driving adapters)
- Handle CLI commands
- Process message queue events
- Validate input data
- Map requests to use case calls
- Format responses

**Rules**:

- ✅ Calls application layer use cases
- ✅ Handles protocol-specific concerns
- ✅ Performs input validation
- ❌ No business logic
- ❌ No direct domain access

**Example** (Pseudo-code):

```
class AccountController {
  constructor(private depositUseCase: DepositMoneyUseCase) {}
  
  @POST("/accounts/:id/deposit")
  deposit(request: DepositRequest): Response {
    // Validate input
    if (!request.amount || request.amount <= 0) {
      return BadRequest("Invalid amount")
    }
    
    // Call use case
    result = this.depositUseCase.execute(
      request.accountId,
      request.amount
    )
    
    // Format response
    return result.isSuccess 
      ? OK({ message: "Deposit successful" })
      : InternalError(result.error)
  }
}
```

## Dependency Rules

### The Dependency Rule

**Dependencies point inward only:**

```
Interfaces → Application → Domain
Infrastructure → Application → Domain
```

**Never:**

```
Domain → Application ❌
Domain → Infrastructure ❌
Application → Interfaces ❌
```

### Inversion of Control

The domain defines interfaces (ports), and infrastructure implements them:

```
Domain Layer:
  interface AccountRepository {
    findById(id: string): BankAccount
    save(account: BankAccount): void
  }

Infrastructure Layer:
  class PostgresAccountRepository implements AccountRepository {
    // Implementation
  }
```

## Port and Adapter Patterns

### Primary Ports (Driving)

**Definition**: Entry points into the application (use case interfaces)

**Purpose**: Define what the application can do

**Examples**:

- Use case interfaces
- Command handlers
- Query handlers
- Service interfaces

**Pattern**:

```
// Application layer defines the port
interface CreateOrderUseCase {
  execute(command: CreateOrderCommand): OrderResult
}

// Infrastructure provides driving adapters
class RestOrderController {
  constructor(private createOrder: CreateOrderUseCase) {}
  
  @POST("/orders")
  create(request: CreateOrderRequest) {
    command = this.mapToCommand(request)
    result = this.createOrder.execute(command)
    return this.mapToResponse(result)
  }
}
```

### Secondary Ports (Driven)

**Definition**: Interfaces for external dependencies

**Purpose**: Define what the application needs from the outside

**Examples**:

- Repository interfaces
- External service interfaces
- Event publisher interfaces
- Notification interfaces

**Pattern**:

```
// Domain layer defines the port
interface OrderRepository {
  save(order: Order): void
  findById(id: OrderId): Order
}

// Infrastructure provides driven adapter
class MongoOrderRepository implements OrderRepository {
  constructor(private db: MongoClient) {}
  
  save(order: Order): void {
    document = this.mapToDocument(order)
    this.db.collection("orders").insertOne(document)
  }
}
```

## DDD Integration

Hexagonal Architecture works seamlessly with Domain-Driven Design:

### Entities in Domain Layer

```
class Order {
  private id: OrderId
  private items: OrderItem[]
  private status: OrderStatus
  
  addItem(product: Product, quantity: number) {
    // Business rule: can't modify completed orders
    if (this.status === OrderStatus.COMPLETED) {
      throw new OrderAlreadyCompletedError()
    }
    
    this.items.push(new OrderItem(product, quantity))
    this.emit(new ItemAddedToOrderEvent(this.id, product.id))
  }
}
```

### Value Objects

```
class Money {
  private constructor(
    private amount: number,
    private currency: Currency
  ) {
    if (amount < 0) throw new InvalidMoneyError()
  }
  
  static of(amount: number, currency: Currency): Money {
    return new Money(amount, currency)
  }
  
  add(other: Money): Money {
    if (this.currency !== other.currency) {
      throw new CurrencyMismatchError()
    }
    return Money.of(this.amount + other.amount, this.currency)
  }
}
```

### Aggregates

```
class Order {  // Aggregate Root
  private items: OrderItem[]  // Part of aggregate
  
  // Only aggregate root is accessed from outside
  // OrderItems are managed through Order
}
```

### Domain Services

```
class PricingService {
  calculateTotal(order: Order, discounts: Discount[]): Money {
    subtotal = order.items.reduce((sum, item) => 
      sum.add(item.price.multiply(item.quantity))
    )
    
    return discounts.reduce((total, discount) =>
      discount.apply(total)
    , subtotal)
  }
}
```

### Repositories (Ports)

```
// Domain defines the interface
interface OrderRepository {
  save(order: Order): void
  findById(id: OrderId): Order | null
  findByCustomer(customerId: CustomerId): Order[]
}

// Infrastructure implements it
class PostgresOrderRepository implements OrderRepository {
  // Implementation with SQL
}
```

## Examples by Technology

### TypeScript/NestJS

```typescript
// Domain
export class User {
  constructor(
    private readonly id: UserId,
    private email: Email,
    private name: string
  ) {}
  
  changeName(newName: string): void {
    if (!newName || newName.trim().length === 0) {
      throw new InvalidNameError();
    }
    this.name = newName;
  }
}

// Application
export interface CreateUserUseCase {
  execute(command: CreateUserCommand): Promise<UserResult>;
}

export class CreateUserService implements CreateUserUseCase {
  constructor(private userRepository: UserRepository) {}
  
  async execute(command: CreateUserCommand): Promise<UserResult> {
    const user = new User(
      UserId.generate(),
      Email.of(command.email),
      command.name
    );
    
    await this.userRepository.save(user);
    return UserResult.success(user);
  }
}

// Infrastructure
export class TypeOrmUserRepository implements UserRepository {
  constructor(
    @InjectRepository(UserEntity)
    private repository: Repository<UserEntity>
  ) {}
  
  async save(user: User): Promise<void> {
    const entity = this.toEntity(user);
    await this.repository.save(entity);
  }
}

// Interface
@Controller('users')
export class UserController {
  constructor(private createUser: CreateUserUseCase) {}
  
  @Post()
  async create(@Body() dto: CreateUserDto): Promise<UserResponse> {
    const command = new CreateUserCommand(dto.email, dto.name);
    const result = await this.createUser.execute(command);
    return this.toResponse(result);
  }
}
```

### Kotlin/Spring Boot

```kotlin
// Domain
data class Product(
    val id: ProductId,
    val name: String,
    val price: Money
) {
    fun updatePrice(newPrice: Money): Product {
        require(newPrice.amount > 0) { "Price must be positive" }
        return copy(price = newPrice)
    }
}

// Application
interface UpdateProductPriceUseCase {
    fun execute(command: UpdatePriceCommand): ProductResult
}

class UpdateProductPriceService(
    private val productRepository: ProductRepository
) : UpdateProductPriceUseCase {
    override fun execute(command: UpdatePriceCommand): ProductResult {
        val product = productRepository.findById(command.productId)
            ?: return ProductResult.notFound()
        
        val updated = product.updatePrice(Money.of(command.newPrice))
        productRepository.save(updated)
        
        return ProductResult.success(updated)
    }
}

// Infrastructure
@Repository
class JpaProductRepository(
    private val jpaRepository: ProductJpaRepository
) : ProductRepository {
    override fun save(product: Product) {
        val entity = toEntity(product)
        jpaRepository.save(entity)
    }
}

// Interface
@RestController
@RequestMapping("/products")
class ProductController(
    private val updatePrice: UpdateProductPriceUseCase
) {
    @PutMapping("/{id}/price")
    fun updatePrice(
        @PathVariable id: String,
        @RequestBody request: UpdatePriceRequest
    ): ResponseEntity<ProductResponse> {
        val command = UpdatePriceCommand(id, request.price)
        val result = updatePrice.execute(command)
        
        return when (result) {
            is ProductResult.Success -> ok(toResponse(result.product))
            is ProductResult.NotFound -> notFound().build()
        }
    }
}
```

### Python/FastAPI

```python
# Domain
class Task:
    def __init__(self, id: TaskId, title: str, status: TaskStatus):
        self.id = id
        self.title = title
        self.status = status
    
    def complete(self) -> None:
        if self.status == TaskStatus.COMPLETED:
            raise TaskAlreadyCompletedError()
        self.status = TaskStatus.COMPLETED

# Application
class CompleteTaskUseCase(ABC):
    @abstractmethod
    def execute(self, task_id: str) -> TaskResult:
        pass

class CompleteTaskService(CompleteTaskUseCase):
    def __init__(self, task_repository: TaskRepository):
        self.task_repository = task_repository
    
    def execute(self, task_id: str) -> TaskResult:
        task = self.task_repository.find_by_id(task_id)
        if not task:
            return TaskResult.not_found()
        
        task.complete()
        self.task_repository.save(task)
        
        return TaskResult.success(task)

# Infrastructure
class SqlAlchemyTaskRepository(TaskRepository):
    def __init__(self, session: Session):
        self.session = session
    
    def save(self, task: Task) -> None:
        entity = self._to_entity(task)
        self.session.add(entity)
        self.session.commit()

# Interface
@router.post("/tasks/{task_id}/complete")
async def complete_task(
    task_id: str,
    use_case: CompleteTaskUseCase = Depends(get_complete_task_use_case)
) -> TaskResponse:
    result = use_case.execute(task_id)
    
    if result.is_success:
        return TaskResponse.from_domain(result.task)
    else:
        raise HTTPException(status_code=404, detail="Task not found")
```

## Common Pitfalls

### 1. Leaking Infrastructure into Domain

❌ **Wrong**:

```
class User {
  @Column("email")  // Database annotation in domain!
  email: string
}
```

✅ **Correct**:

```
// Domain
class User {
  email: string  // Pure domain model
}

// Infrastructure
@Entity("users")
class UserEntity {
  @Column("email")
  email: string
  
  static fromDomain(user: User): UserEntity {
    // Mapping logic
  }
}
```

### 2. Business Logic in Controllers

❌ **Wrong**:

```
@POST("/orders")
createOrder(request: CreateOrderRequest) {
  // Business logic in controller!
  if (request.items.length === 0) {
    throw new Error("Order must have items")
  }
  
  total = request.items.reduce((sum, item) => sum + item.price, 0)
  
  this.db.execute("INSERT INTO orders ...")
}
```

✅ **Correct**:

```
@POST("/orders")
createOrder(request: CreateOrderRequest) {
  command = this.mapToCommand(request)
  result = this.createOrderUseCase.execute(command)
  return this.mapToResponse(result)
}
```

### 3. Domain Depending on Application

❌ **Wrong**:

```
// Domain layer
class Order {
  save() {
    // Calling application layer from domain!
    this.orderService.save(this)
  }
}
```

✅ **Correct**:

```
// Application layer calls domain
class CreateOrderService {
  execute(command: CreateOrderCommand) {
    order = new Order(...)
    this.orderRepository.save(order)  // Application orchestrates
  }
}
```

### 4. Anemic Domain Model

❌ **Wrong**:

```
class Order {
  items: OrderItem[]
  total: number
  // No behavior, just data
}

class OrderService {
  addItem(order: Order, item: OrderItem) {
    // Business logic outside domain
    order.items.push(item)
    order.total += item.price
  }
}
```

✅ **Correct**:

```
class Order {
  private items: OrderItem[]
  
  addItem(item: OrderItem) {
    // Business logic in domain
    this.validateItem(item)
    this.items.push(item)
    this.recalculateTotal()
  }
}
```

### 5. Tight Coupling to Frameworks

❌ **Wrong**:

```
// Domain depends on Spring
class UserService {
  @Autowired
  private UserRepository repository
}
```

✅ **Correct**:

```
// Domain is framework-agnostic
class UserService {
  constructor(private repository: UserRepository) {}
}

// Framework configuration in infrastructure
@Configuration
class AppConfig {
  @Bean
  fun userService(repository: UserRepository) = UserService(repository)
}
```

## Testing Strategy

### Unit Testing Domain Logic

```
describe("BankAccount", () => {
  test("deposit increases balance", () => {
    account = new BankAccount(AccountId.of("123"), Money.of(100))
    
    account.deposit(Money.of(50))
    
    expect(account.balance).toEqual(Money.of(150))
  })
  
  test("withdraw with insufficient funds throws error", () => {
    account = new BankAccount(AccountId.of("123"), Money.of(100))
    
    expect(() => account.withdraw(Money.of(150)))
      .toThrow(InsufficientFundsError)
  })
})
```

### Testing Use Cases with Mocks

```
describe("DepositMoneyService", () => {
  test("deposits money and saves account", async () => {
    // Arrange
    mockRepository = createMock<AccountRepository>()
    account = new BankAccount(AccountId.of("123"), Money.of(100))
    mockRepository.findById.mockResolvedValue(account)
    
    service = new DepositMoneyService(mockRepository)
    
    // Act
    await service.execute("123", 50)
    
    // Assert
    expect(mockRepository.save).toHaveBeenCalledWith(
      expect.objectContaining({ balance: Money.of(150) })
    )
  })
})
```

### Integration Testing Adapters

```
describe("PostgresAccountRepository", () => {
  test("saves and retrieves account", async () => {
    // Use test database
    repository = new PostgresAccountRepository(testDb)
    account = new BankAccount(AccountId.of("123"), Money.of(100))
    
    await repository.save(account)
    retrieved = await repository.findById("123")
    
    expect(retrieved.balance).toEqual(Money.of(100))
  })
})
```

### End-to-End Testing

```
describe("Account API", () => {
  test("POST /accounts/:id/deposit increases balance", async () => {
    // Arrange: Create account
    await testClient.post("/accounts", { initialBalance: 100 })
    
    // Act: Deposit money
    response = await testClient.post("/accounts/123/deposit", {
      amount: 50
    })
    
    // Assert
    expect(response.status).toBe(200)
    
    account = await testClient.get("/accounts/123")
    expect(account.balance).toBe(150)
  })
})
```

## Benefits

✅ **Testability**: Core logic tested in isolation without infrastructure
✅ **Maintainability**: Clear separation of concerns
✅ **Flexibility**: Easy to swap databases, frameworks, or UIs
✅ **Longevity**: Business logic survives technology changes
✅ **Scalability**: Independent components can scale separately
✅ **Team Productivity**: Teams can work on different layers independently

## When to Use

**Use Hexagonal Architecture when:**

- Building long-lived applications
- Multiple clients need the same business logic
- Technology stack may change over time
- High test coverage is required
- Domain logic is complex and valuable

**Consider alternatives when:**

- Building simple CRUD applications
- Prototyping or MVPs with short lifespan
- Team is unfamiliar with the pattern and time is limited
- Domain logic is trivial

## Rust Hexagonal Architecture

Rust's trait system and ownership model make it ideal for implementing hexagonal architecture. Traits naturally define ports, and the compiler enforces dependency rules.

### Ports as Traits

In Rust, ports are simply trait definitions:

```rust
// Domain Layer - Port Definition
pub trait UserRepository {
    async fn save(&self, user: &User) -> Result<(), RepositoryError>;
    async fn find_by_id(&self, id: &UserId) -> Result<Option<User>, RepositoryError>;
}

pub trait EmailService {
    async fn send(&self, email: Email) -> Result<(), EmailError>;
}

// Application Layer - Use Case
pub struct CreateUserService {
    repository: Arc<dyn UserRepository>,
    email_service: Arc<dyn EmailService>,
}

impl CreateUserService {
    pub async fn execute(&self, command: CreateUserCommand) -> Result<UserId, Error> {
        let user = User::create(command.email, command.name)?;
        let user_id = user.id().clone();
        
        self.repository.save(&user).await?;
        self.email_service.send(Email::welcome(&user)).await?;
        
        Ok(user_id)
    }
}
```

### Adapters Implementing Ports

Infrastructure adapters implement port traits:

```rust
// Infrastructure Layer - Adapter
pub struct PostgresUserRepository {
    pool: PgPool,
}

#[async_trait]
impl UserRepository for PostgresUserRepository {
    async fn save(&self, user: &User) -> Result<(), RepositoryError> {
        sqlx::query(
            "INSERT INTO users (id, email, name) VALUES ($1, $2, $3)"
        )
        .bind(user.id().to_string())
        .bind(user.email().to_string())
        .bind(user.name())
        .execute(&self.pool)
        .await?;
        
        Ok(())
    }
    
    async fn find_by_id(&self, id: &UserId) -> Result<Option<User>, RepositoryError> {
        let row = sqlx::query_as::<_, UserRow>(
            "SELECT * FROM users WHERE id = $1"
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;
        
        Ok(row.map(|r| r.to_domain()))
    }
}

// Another adapter for the same port
pub struct InMemoryUserRepository {
    users: Arc<Mutex<HashMap<String, User>>>,
}

#[async_trait]
impl UserRepository for InMemoryUserRepository {
    async fn save(&self, user: &User) -> Result<(), RepositoryError> {
        let mut users = self.users.lock().await;
        users.insert(user.id().to_string(), user.clone());
        Ok(())
    }
    
    async fn find_by_id(&self, id: &UserId) -> Result<Option<User>, RepositoryError> {
        let users = self.users.lock().await;
        Ok(users.get(&id.to_string()).cloned())
    }
}
```

### Dependency Injection in Rust

Rust's type system enables compile-time dependency verification:

```rust
// Configuration - wires up dependencies
pub struct AppConfig;

impl AppConfig {
    pub fn create_user_service(
        db_pool: PgPool,
    ) -> Arc<CreateUserService> {
        let repository = Arc::new(PostgresUserRepository { pool: db_pool });
        let email_service = Arc::new(SmtpEmailService::new());
        
        Arc::new(CreateUserService {
            repository,
            email_service,
        })
    }
}

// REST Adapter - Driving Adapter
#[post("/users")]
async fn create_user(
    service: web::Data<Arc<CreateUserService>>,
    req: web::Json<CreateUserRequest>,
) -> Result<HttpResponse, ApiError> {
    let command = CreateUserCommand {
        email: req.email.clone(),
        name: req.name.clone(),
    };
    
    let user_id = service.execute(command).await?;
    Ok(HttpResponse::Created().json(json!({ "userId": user_id })))
}
```

### Testing with Hexagonal Architecture

Hexagonal architecture makes testing straightforward in Rust:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_create_user() {
        // Arrange - use test doubles
        let repository = Arc::new(InMemoryUserRepository::new());
        let email_service = Arc::new(MockEmailService::new());
        
        let service = CreateUserService {
            repository: repository.clone(),
            email_service: email_service.clone(),
        };
        
        // Act
        let result = service.execute(CreateUserCommand {
            email: "test@example.com".to_string(),
            name: "Test User".to_string(),
        }).await;
        
        // Assert
        assert!(result.is_ok());
        let user_id = result.unwrap();
        
        let user = repository.find_by_id(&user_id).await.unwrap();
        assert!(user.is_some());
        
        assert_eq!(email_service.sent_count(), 1);
    }
}
```

For comprehensive Rust hexagonal patterns, see [architecture-patterns/rust/](../../architecture-patterns/rust/).

## Summary

Hexagonal Architecture isolates business logic from infrastructure through ports and adapters, creating maintainable, testable, and flexible applications. By enforcing strict dependency rules and separating concerns, it enables your core domain to remain stable while infrastructure evolves.

**Key Takeaways:**

- Domain layer contains pure business logic
- Application layer orchestrates use cases
- Infrastructure implements technical details
- Interfaces provide entry points
- Dependencies always point inward
- Ports define contracts, adapters implement them
- Business logic never depends on frameworks
