# TypeScript NestJS Hexagonal Architecture Boilerplate

This boilerplate provides a complete NestJS application following hexagonal architecture (ports and adapters) with CQRS patterns.

## Architecture Overview

The project is organized into four main layers:

```
src/
├── domain/              # Core business logic (framework-independent)
│   ├── model/          # Entities and value objects
│   ├── port/           # Port interfaces (contracts)
│   └── service/        # Domain services
├── application/         # Use cases and orchestration
│   ├── command/        # Command handlers (CQRS)
│   ├── query/          # Query handlers (CQRS)
│   └── dto/            # Data Transfer Objects
├── infrastructure/      # External concerns (adapters)
│   ├── persistence/    # Database implementations
│   ├── config/         # Configuration modules
│   └── exception/      # Exception filters
└── interfaces/          # Entry points (primary adapters)
    └── http/           # REST controllers
```

### Layer Responsibilities

- **Domain**: Pure business logic, entities, value objects, and port interfaces
- **Application**: CQRS command/query handlers that orchestrate domain logic
- **Infrastructure**: Implementations of ports (TypeORM, external APIs, etc.)
- **Interfaces**: Entry points (REST controllers, GraphQL resolvers, etc.)

## Technology Stack

- **TypeScript** 5.0+
- **NestJS** 10.0+
- **TypeORM** for persistence
- **PostgreSQL** as database
- **CQRS** pattern with @nestjs/cqrs
- **Class Validator** for validation
- **Docker** for containerization

## Prerequisites

- Node.js 18+ and npm/yarn/pnpm
- Docker and Docker Compose (optional)

## Getting Started

### 1. Clone or Copy This Boilerplate

```bash
cp -r boilerplates/typescript-nestjs/ projects/your-project-name/
cd projects/your-project-name/
```

### 2. Install Dependencies

```bash
npm install
# or
yarn install
# or
pnpm install
```

### 3. Configure Environment

Create a `.env` file:

```env
DATABASE_HOST=localhost
DATABASE_PORT=5432
DATABASE_USER=demo
DATABASE_PASSWORD=demo
DATABASE_NAME=demo
PORT=3000
```

### 4. Run Database Migrations

```bash
npm run migration:run
```

### 5. Start the Application

Development mode:

```bash
npm run start:dev
```

Production mode:

```bash
npm run build
npm run start:prod
```

With Docker:

```bash
docker-compose up
```

## Project Structure Details

### Domain Layer

**Entities** (`domain/model/entity/`):

- Pure TypeScript classes
- No framework dependencies
- Business logic and validation
- Emit domain events

**Value Objects** (`domain/model/value-object/`):

- Immutable objects
- Validation in constructor
- Equality by value

**Ports** (`domain/port/`):

- TypeScript interfaces
- Input ports: Command/Query handler interfaces
- Output ports: Repository interfaces

**Domain Services** (`domain/service/`):

- Stateless operations
- Complex business logic
- Coordinate multiple entities

### Application Layer

**Command Handlers** (`application/command/`):

- Implement command processing
- Write operations
- Use @CommandHandler decorator
- Transaction boundaries

**Query Handlers** (`application/query/`):

- Implement query processing
- Read operations
- Use @QueryHandler decorator
- Return DTOs

**DTOs** (`application/dto/`):

- Data transfer objects
- Used for API responses
- Separate from domain entities

### Infrastructure Layer

**Persistence** (`infrastructure/persistence/`):

- TypeORM entities (separate from domain)
- Repository implementations
- Entity mappers (domain ↔ TypeORM)

**Configuration** (`infrastructure/config/`):

- NestJS modules
- Database configuration
- CQRS configuration

### Interfaces Layer

**HTTP Controllers** (`interfaces/http/`):

- Handle HTTP requests
- Use NestJS decorators
- Dispatch commands/queries
- Return DTOs

## Example: Product Management

The boilerplate includes a complete example of product management using CQRS:

### Create a Product

```bash
POST /products
Content-Type: application/json

{
  "name": "Example Product",
  "price": 29.99,
  "sku": "PROD-001"
}
```

### Get a Product

```bash
GET /products/{id}
```

### List All Products

```bash
GET /products
```

### Update a Product

```bash
PUT /products/{id}
Content-Type: application/json

{
  "name": "Updated Product",
  "price": 39.99
}
```

## Testing

Run all tests:

```bash
npm run test
```

Run e2e tests:

```bash
npm run test:e2e
```

Run tests with coverage:

```bash
npm run test:cov
```

## Key Principles

### Dependency Rule

Dependencies point inward:

- Domain has no dependencies on other layers
- Application depends only on domain
- Infrastructure and interfaces depend on application and domain

### CQRS Pattern

- **Commands**: Modify state, return void or simple acknowledgment
- **Queries**: Return data, never modify state
- Separate handlers for commands and queries
- Clear separation of concerns

### Ports and Adapters

- **Ports**: Interfaces defined in domain/application
- **Adapters**: Implementations in infrastructure/interfaces
- Core logic is independent of NestJS and external systems

## Customization

### Adding a New Entity

1. Create domain entity in `src/domain/model/entity/`
2. Create value objects in `src/domain/model/value-object/`
3. Define repository port in `src/domain/port/`
4. Create command/query handlers in `src/application/`
5. Implement repository in `src/infrastructure/persistence/`
6. Add controller in `src/interfaces/http/`
7. Register in appropriate modules

### Adding External Service Integration

1. Define service port in `src/domain/port/`
2. Create adapter in `src/infrastructure/adapter/`
3. Register in module

## Docker Support

### Build Docker Image

```bash
docker build -t your-app-name .
```

### Run with Docker Compose

```bash
docker-compose up
```

This starts:

- Application on port 3000
- PostgreSQL on port 5432

## Configuration

### Environment Variables

- `DATABASE_HOST`: Database host
- `DATABASE_PORT`: Database port
- `DATABASE_USER`: Database username
- `DATABASE_PASSWORD`: Database password
- `DATABASE_NAME`: Database name
- `PORT`: Application port

## Best Practices

1. **Keep domain pure**: No NestJS decorators in domain layer
2. **Use dependency injection**: NestJS handles wiring automatically
3. **Test through ports**: Mock adapters for unit tests
4. **Validate at boundaries**: Use class-validator in DTOs
5. **Map at boundaries**: Don't expose domain entities in responses
6. **Use value objects**: For concepts without identity
7. **Emit domain events**: For cross-aggregate communication
8. **Separate commands and queries**: Follow CQRS strictly

## Common Patterns

### Repository Pattern

```typescript
// Port (domain)
export interface ProductRepository {
  save(product: Product): Promise<Product>;
  findById(id: ProductId): Promise<Product | null>;
}

// Adapter (infrastructure)
@Injectable()
export class TypeOrmProductRepository implements ProductRepository {
  constructor(
    @InjectRepository(ProductEntity)
    private readonly repository: Repository<ProductEntity>,
  ) {}

  async save(product: Product): Promise<Product> {
    const entity = ProductMapper.toEntity(product);
    const saved = await this.repository.save(entity);
    return ProductMapper.toDomain(saved);
  }
}
```

### Command Handler Pattern

```typescript
// Command
export class CreateProductCommand {
  constructor(
    public readonly name: string,
    public readonly price: number,
    public readonly sku: string,
  ) {}
}

// Handler
@CommandHandler(CreateProductCommand)
export class CreateProductHandler implements ICommandHandler<CreateProductCommand> {
  constructor(private readonly repository: ProductRepository) {}

  async execute(command: CreateProductCommand): Promise<ProductDto> {
    const product = Product.create(
      new ProductName(command.name),
      new Money(command.price),
      new SKU(command.sku),
    );
    
    const saved = await this.repository.save(product);
    return ProductDto.from(saved);
  }
}
```

### Query Handler Pattern

```typescript
// Query
export class GetProductQuery {
  constructor(public readonly id: string) {}
}

// Handler
@QueryHandler(GetProductQuery)
export class GetProductHandler implements IQueryHandler<GetProductQuery> {
  constructor(private readonly repository: ProductRepository) {}

  async execute(query: GetProductQuery): Promise<ProductDto> {
    const product = await this.repository.findById(ProductId.from(query.id));
    if (!product) {
      throw new NotFoundException(`Product ${query.id} not found`);
    }
    return ProductDto.from(product);
  }
}
```

## Scripts

- `npm run start`: Start in development mode
- `npm run start:dev`: Start with watch mode
- `npm run start:prod`: Start in production mode
- `npm run build`: Build for production
- `npm run test`: Run unit tests
- `npm run test:e2e`: Run e2e tests
- `npm run test:cov`: Run tests with coverage
- `npm run lint`: Lint code
- `npm run format`: Format code with Prettier

## Troubleshooting

### Database Connection Issues

- Ensure PostgreSQL is running
- Check `.env` configuration
- Verify credentials

### Build Failures

- Clean node_modules: `rm -rf node_modules && npm install`
- Check TypeScript version compatibility
- Verify all dependencies are installed

## Resources

- [NestJS Documentation](https://docs.nestjs.com/)
- [TypeORM Documentation](https://typeorm.io/)
- [CQRS Pattern](https://docs.nestjs.com/recipes/cqrs)
- [Hexagonal Architecture](https://alistair.cockburn.us/hexagonal-architecture/)

## License

This boilerplate is provided as-is for use in your projects.
