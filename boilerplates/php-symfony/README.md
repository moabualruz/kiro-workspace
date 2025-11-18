# PHP Symfony Hexagonal Architecture Boilerplate

A production-ready PHP Symfony boilerplate implementing hexagonal architecture (ports and adapters pattern) with clean separation of concerns.

## Technology Stack

- **Framework**: Symfony 7.2
- **Language**: PHP 8.3+
- **Database**: PostgreSQL with Doctrine ORM
- **Dependency Injection**: Symfony DI Container
- **Build Tool**: Composer
- **Testing**: PHPUnit, Symfony Test Pack
- **API**: Symfony Serializer
- **Validation**: Symfony Validator

## Architecture Overview

This boilerplate follows hexagonal architecture with four main layers:

```
src/
├── Domain/              # Core business logic (framework-agnostic)
│   ├── Entity/          # Business entities with behavior
│   ├── ValueObject/     # Immutable value objects
│   ├── Repository/      # Repository interfaces (ports)
│   └── Service/         # Domain services
├── Application/         # Use cases and orchestration
│   ├── UseCase/         # Application use cases
│   └── DTO/             # Data Transfer Objects
├── Infrastructure/      # External concerns (adapters)
│   ├── Persistence/     # Doctrine implementations
│   └── Config/          # Configuration
└── UserInterface/       # Entry points (primary adapters)
    └── Controller/      # REST API controllers
```

### Dependency Rules

- **Domain** depends on nothing (pure PHP)
- **Application** depends only on Domain
- **Infrastructure** depends on Domain and Application
- **UserInterface** depends on Application

## Project Structure

```
php-symfony/
├── config/
│   ├── packages/
│   ├── routes.yaml
│   └── services.yaml
├── src/
│   ├── Domain/
│   │   ├── Entity/
│   │   │   └── Task.php
│   │   ├── ValueObject/
│   │   │   ├── TaskId.php
│   │   │   └── TaskStatus.php
│   │   └── Repository/
│   │       └── TaskRepositoryInterface.php
│   ├── Application/
│   │   ├── UseCase/
│   │   │   ├── CreateTaskUseCase.php
│   │   │   ├── GetTaskUseCase.php
│   │   │   ├── ListTasksUseCase.php
│   │   │   ├── CompleteTaskUseCase.php
│   │   │   └── DeleteTaskUseCase.php
│   │   └── DTO/
│   │       ├── CreateTaskRequest.php
│   │       └── TaskResponse.php
│   ├── Infrastructure/
│   │   └── Persistence/
│   │       ├── DoctrineTaskRepository.php
│   │       └── Doctrine/
│   │           └── TaskIdType.php
│   ├── UserInterface/
│   │   └── Controller/
│   │       └── TaskController.php
│   └── Kernel.php
├── tests/
│   ├── Unit/
│   │   └── Domain/
│   │       └── Entity/
│   │           └── TaskTest.php
│   └── Functional/
│       └── Controller/
│           └── TaskControllerTest.php
├── composer.json
├── Dockerfile
├── docker-compose.yml
├── .env
└── README.md
```

## Getting Started

### Prerequisites

- PHP 8.3 or higher
- Composer 2.0+
- Docker and Docker Compose (for database)
- Symfony CLI (optional, for local development)

### Setup

1. **Install dependencies**

   ```bash
   composer install
   ```

2. **Configure environment**

   ```bash
   cp .env .env.local
   # Edit .env.local with your database credentials
   ```

3. **Start the database**

   ```bash
   docker-compose up -d
   ```

4. **Create database schema**

   ```bash
   php bin/console doctrine:database:create
   php bin/console doctrine:schema:create
   ```

5. **Run the application**

   ```bash
   symfony server:start
   # or
   php -S localhost:8000 -t public/
   ```

6. **Run tests**

   ```bash
   php bin/phpunit
   ```

## API Endpoints

### Tasks API

- **POST /api/tasks** - Create a new task

  ```json
  {
    "title": "Complete project",
    "description": "Finish the Symfony boilerplate"
  }
  ```

- **GET /api/tasks/{id}** - Get a task by ID

  ```json
  {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "title": "Complete project",
    "description": "Finish the Symfony boilerplate",
    "status": "PENDING",
    "createdAt": "2024-11-15T10:30:00+00:00",
    "updatedAt": "2024-11-15T10:30:00+00:00"
  }
  ```

- **GET /api/tasks** - List all tasks

- **PATCH /api/tasks/{id}/complete** - Mark task as completed

- **DELETE /api/tasks/{id}** - Delete a task

## Testing Strategy

### Unit Tests

Test domain entities and use cases in isolation:

```php
class TaskTest extends TestCase
{
    public function testCreateTaskWithValidData(): void
    {
        $task = Task::create('Test Task', 'Description');
        
        $this->assertNotNull($task->getId());
        $this->assertEquals('Test Task', $task->getTitle());
    }
}
```

### Functional Tests

Test HTTP endpoints with test database:

```php
class TaskControllerTest extends WebTestCase
{
    public function testCreateTask(): void
    {
        $client = static::createClient();
        $client->request('POST', '/api/tasks', [], [], 
            ['CONTENT_TYPE' => 'application/json'],
            json_encode(['title' => 'Test'])
        );
        
        $this->assertResponseIsSuccessful();
    }
}
```

## Docker Support

### Build Docker Image

```bash
docker build -t php-symfony-app .
```

### Run with Docker Compose

```bash
docker-compose up
```

This starts both the application and PostgreSQL database.

## Key Design Patterns

### Repository Pattern

Abstracts data access behind interfaces defined in the domain layer.

### Use Case Pattern

Each use case represents a single business operation with clear inputs and outputs.

### Dependency Injection

Symfony's DI container provides automatic wiring and service configuration.

### Value Objects

Immutable objects that represent domain concepts (TaskId, TaskStatus).

### Doctrine XML Mapping

Keeps domain entities free from ORM annotations.

## Adding New Features

### 1. Define Domain Entity

```php
// src/Domain/Entity/YourEntity.php
class YourEntity
{
    private YourEntityId $id;
    private string $name;
    
    public function __construct(YourEntityId $id, string $name)
    {
        $this->id = $id;
        $this->setName($name);
    }
    
    private function setName(string $name): void
    {
        if (empty($name)) {
            throw new \InvalidArgumentException('Name cannot be empty');
        }
        $this->name = $name;
    }
}
```

### 2. Create Repository Interface

```php
// src/Domain/Repository/YourEntityRepositoryInterface.php
interface YourEntityRepositoryInterface
{
    public function save(YourEntity $entity): void;
    public function findById(YourEntityId $id): ?YourEntity;
}
```

### 3. Implement Use Case

```php
// src/Application/UseCase/YourUseCase.php
class YourUseCase
{
    public function __construct(
        private YourEntityRepositoryInterface $repository
    ) {}
    
    public function execute(YourRequest $request): YourResponse
    {
        // Orchestrate domain logic
        return new YourResponse(/* ... */);
    }
}
```

### 4. Implement Repository

```php
// src/Infrastructure/Persistence/DoctrineYourEntityRepository.php
class DoctrineYourEntityRepository implements YourEntityRepositoryInterface
{
    public function __construct(
        private EntityManagerInterface $entityManager
    ) {}
    
    public function save(YourEntity $entity): void
    {
        $this->entityManager->persist($entity);
        $this->entityManager->flush();
    }
}
```

### 5. Add Controller

```php
// src/UserInterface/Controller/YourController.php
#[Route('/api/your-resource')]
class YourController extends AbstractController
{
    public function __construct(
        private YourUseCase $useCase
    ) {}
    
    #[Route('', methods: ['POST'])]
    public function create(Request $request): JsonResponse
    {
        $data = json_decode($request->getContent(), true);
        $response = $this->useCase->execute(new YourRequest($data));
        return $this->json($response, Response::HTTP_CREATED);
    }
}
```

### 6. Configure Service

```yaml
# config/services.yaml
services:
    App\Infrastructure\Persistence\DoctrineYourEntityRepository:
        tags: ['app.repository']
    
    App\Application\UseCase\YourUseCase:
        arguments:
            $repository: '@App\Infrastructure\Persistence\DoctrineYourEntityRepository'
```

## Best Practices

1. **Keep domain pure** - No framework dependencies in domain layer
2. **Use value objects** - Wrap primitives in meaningful types
3. **Test through ports** - Test use cases without infrastructure
4. **Fail fast** - Validate at boundaries (Controller layer)
5. **Use type hints** - Leverage PHP 8.3 type system
6. **Handle errors gracefully** - Use exceptions and error handlers
7. **Log appropriately** - Use Monolog for structured logging
8. **Version your API** - Plan for API evolution

## Common Pitfalls

- ❌ Putting business logic in controllers
- ❌ Domain entities depending on Doctrine
- ❌ Skipping validation at boundaries
- ❌ Not using transactions for multi-step operations
- ❌ Exposing internal domain models as API responses

## Resources

- [Symfony Documentation](https://symfony.com/doc/current/index.html)
- [Doctrine ORM Documentation](https://www.doctrine-project.org/projects/orm.html)
- [Hexagonal Architecture](https://alistair.cockburn.us/hexagonal-architecture/)
- [PHP Standards](https://www.php-fig.org/psr/)

## License

MIT License - feel free to use this boilerplate for your projects.
