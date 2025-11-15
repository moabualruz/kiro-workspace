# PHP Style Guide

## Overview

This style guide provides comprehensive coding standards for PHP development, with a focus on Symfony framework patterns. It follows PSR-1 (Basic Coding Standard), PSR-12 (Extended Coding Style), and PSR-4 (Autoloading) standards while incorporating Symfony-specific best practices for 2024-2025.

## Philosophy

- **Standards Compliance**: Adhere to PHP-FIG PSR standards for interoperability
- **Type Safety**: Use strict types and type declarations throughout
- **Immutability**: Prefer readonly properties and immutable objects where possible
- **Dependency Injection**: Use constructor injection and avoid service locators
- **Separation of Concerns**: Follow hexagonal architecture principles

## PSR Standards

### PSR-1: Basic Coding Standard

- Files MUST use only `<?php` tags
- Files MUST use only UTF-8 without BOM for PHP code
- Files SHOULD either declare symbols (classes, functions, constants) OR cause side-effects, but SHOULD NOT do both
- Class names MUST be declared in `PascalCase`
- Class constants MUST be declared in `UPPER_CASE` with underscore separators
- Method names MUST be declared in `camelCase`

### PSR-12: Extended Coding Style

- Code MUST follow PSR-1
- Code MUST use 4 spaces for indenting, not tabs
- There MUST NOT be a hard limit on line length; soft limit MUST be 120 characters
- There MUST be one blank line after the namespace declaration
- Opening braces for classes MUST go on the next line
- Opening braces for methods MUST go on the next line
- Visibility MUST be declared on all properties and methods

## Naming Conventions

### Classes and Interfaces

```php
// ✅ Good
class UserRepository
{
}

interface TaskServiceInterface
{
}

abstract class AbstractController
{
}

trait TimestampableTrait
{
}

enum TaskStatus: string
{
    case PENDING = 'pending';
    case COMPLETED = 'completed';
}

// ❌ Bad
class user_repository
{
}

interface taskService
{
}
```

### Methods and Functions

```php
// ✅ Good
public function calculateTotalPrice(array $items): Money
{
}

private function validateEmail(string $email): bool
{
}

protected function getUserById(UserId $id): ?User
{
}

// ❌ Bad
public function CalculateTotalPrice(array $items): Money
{
}

private function validate_email(string $email): bool
{
}
```

### Properties and Variables

```php
// ✅ Good
private string $userName;
private readonly UserId $userId;
private const MAX_RETRY_ATTEMPTS = 3;
public const string DEFAULT_LOCALE = 'en';

// ❌ Bad
private string $UserName;
private string $user_name;
private const max_retry_attempts = 3;
```

### Namespaces

```php
// ✅ Good
namespace App\Domain\Entity;
namespace App\Application\UseCase;
namespace App\Infrastructure\Persistence;

// ❌ Bad
namespace app\domain\entity;
namespace App_Domain_Entity;
```

## File Structure

### Basic Structure

```php
<?php

declare(strict_types=1);

namespace App\Domain\Entity;

use App\Domain\ValueObject\TaskId;
use App\Domain\ValueObject\TaskStatus;
use DateTimeImmutable;

final class Task
{
    public function __construct(
        private readonly TaskId $id,
        private string $title,
        private TaskStatus $status,
        private readonly DateTimeImmutable $createdAt,
    ) {
    }

    public function getId(): TaskId
    {
        return $this->id;
    }

    public function getTitle(): string
    {
        return $this->title;
    }

    public function updateTitle(string $title): void
    {
        $this->title = $title;
    }
}
```

### File Organization

1. Opening PHP tag with `declare(strict_types=1)`
2. Namespace declaration
3. Use statements (grouped and sorted)
4. Class declaration
5. Class constants
6. Properties
7. Constructor
8. Public methods
9. Protected methods
10. Private methods

## Formatting

### Indentation and Line Length

```php
// ✅ Good - 4 spaces
class UserService
{
    public function createUser(CreateUserRequest $request): User
    {
        if (!$this->validator->validate($request)) {
            throw new ValidationException('Invalid request');
        }

        return $this->repository->save(
            new User(
                UserId::generate(),
                $request->email,
                $request->name
            )
        );
    }
}

// ❌ Bad - tabs or 2 spaces
class UserService
{
  public function createUser(CreateUserRequest $request): User
  {
    // implementation
  }
}
```

### Braces

```php
// ✅ Good - opening brace on next line for classes and methods
class User
{
    public function save(): void
    {
        // implementation
    }
}

// ✅ Good - opening brace on same line for control structures
if ($condition) {
    // implementation
} elseif ($otherCondition) {
    // implementation
} else {
    // implementation
}

// ❌ Bad
class User {
    public function save(): void {
        // implementation
    }
}
```

### Method and Function Declarations

```php
// ✅ Good - short parameter list
public function findById(UserId $id): ?User
{
    return $this->repository->find($id);
}

// ✅ Good - long parameter list on multiple lines
public function createUser(
    string $email,
    string $name,
    int $age,
    Address $address,
    array $preferences = []
): User {
    // implementation
}

// ✅ Good - return type on same line
public function getUsers(): array
{
    return $this->repository->findAll();
}
```

### Arrays

```php
// ✅ Good - short array syntax
$items = [1, 2, 3];
$user = ['name' => 'John', 'email' => 'john@example.com'];

// ✅ Good - multiline arrays
$config = [
    'host' => 'localhost',
    'port' => 5432,
    'database' => 'myapp',
    'username' => 'user',
    'password' => 'pass',
];

// ❌ Bad - old array syntax
$items = array(1, 2, 3);
```

### Control Structures

```php
// ✅ Good
if ($user->isActive()) {
    $this->processUser($user);
}

foreach ($items as $item) {
    $this->processItem($item);
}

while ($condition) {
    $this->doSomething();
}

switch ($status) {
    case TaskStatus::PENDING:
        $this->processPending();
        break;
    case TaskStatus::COMPLETED:
        $this->processCompleted();
        break;
    default:
        throw new InvalidStatusException();
}

// ✅ Good - match expression (PHP 8+)
$result = match ($status) {
    TaskStatus::PENDING => $this->processPending(),
    TaskStatus::COMPLETED => $this->processCompleted(),
    default => throw new InvalidStatusException(),
};
```

## Type Declarations

### Strict Types

Always use strict types:

```php
<?php

declare(strict_types=1);

namespace App\Domain\Service;

// ✅ Good - strict types enforced
```

### Property Types

```php
// ✅ Good - typed properties (PHP 7.4+)
class User
{
    private string $email;
    private int $age;
    private ?Address $address;
    private array $roles;
}

// ✅ Good - readonly properties (PHP 8.1+)
class User
{
    public function __construct(
        private readonly UserId $id,
        private readonly string $email,
        private readonly DateTimeImmutable $createdAt,
    ) {
    }
}
```

### Method Return Types

```php
// ✅ Good - always declare return types
public function findUser(UserId $id): ?User
{
    return $this->repository->find($id);
}

public function getUsers(): array
{
    return $this->repository->findAll();
}

public function deleteUser(UserId $id): void
{
    $this->repository->delete($id);
}

// ❌ Bad - missing return type
public function findUser(UserId $id)
{
    return $this->repository->find($id);
}
```

### Union and Intersection Types (PHP 8+)

```php
// ✅ Good - union types
public function process(int|float $value): string
{
    return (string) $value;
}

public function findById(string|UserId $id): ?User
{
    $userId = $id instanceof UserId ? $id : new UserId($id);
    return $this->repository->find($userId);
}

// ✅ Good - intersection types (PHP 8.1+)
public function process(Countable&Iterator $collection): int
{
    return count($collection);
}
```

## Modern PHP Features

### Constructor Property Promotion (PHP 8.0+)

```php
// ✅ Good - promoted properties
class User
{
    public function __construct(
        private readonly UserId $id,
        private string $email,
        private string $name,
        private DateTimeImmutable $createdAt,
    ) {
    }
}

// ❌ Bad - verbose traditional approach
class User
{
    private UserId $id;
    private string $email;
    private string $name;
    private DateTimeImmutable $createdAt;

    public function __construct(
        UserId $id,
        string $email,
        string $name,
        DateTimeImmutable $createdAt
    ) {
        $this->id = $id;
        $this->email = $email;
        $this->name = $name;
        $this->createdAt = $createdAt;
    }
}
```

### Named Arguments (PHP 8.0+)

```php
// ✅ Good - named arguments for clarity
$user = new User(
    id: UserId::generate(),
    email: 'user@example.com',
    name: 'John Doe',
    createdAt: new DateTimeImmutable(),
);

// ✅ Good - skip optional parameters
$result = $this->service->process(
    data: $data,
    validate: true,
    // skip other optional parameters
);
```

### Enums (PHP 8.1+)

```php
// ✅ Good - backed enums
enum TaskStatus: string
{
    case PENDING = 'pending';
    case IN_PROGRESS = 'in_progress';
    case COMPLETED = 'completed';
    case CANCELLED = 'cancelled';

    public function label(): string
    {
        return match ($this) {
            self::PENDING => 'Pending',
            self::IN_PROGRESS => 'In Progress',
            self::COMPLETED => 'Completed',
            self::CANCELLED => 'Cancelled',
        };
    }

    public function isTerminal(): bool
    {
        return $this === self::COMPLETED || $this === self::CANCELLED;
    }
}

// Usage
$status = TaskStatus::PENDING;
echo $status->value; // 'pending'
echo $status->label(); // 'Pending'
```

### Attributes (PHP 8.0+)

```php
// ✅ Good - use attributes for metadata
#[Route('/api/users', methods: ['GET'])]
#[IsGranted('ROLE_USER')]
class UserController extends AbstractController
{
    #[Route('/{id}', methods: ['GET'])]
    public function show(User $user): Response
    {
        return $this->json($user);
    }
}
```

## Symfony Specific Patterns

### Dependency Injection

```php
// ✅ Good - constructor injection with autowiring
namespace App\Application\Service;

use App\Domain\Repository\UserRepositoryInterface;
use App\Infrastructure\Email\EmailServiceInterface;

final class UserService
{
    public function __construct(
        private readonly UserRepositoryInterface $userRepository,
        private readonly EmailServiceInterface $emailService,
    ) {
    }

    public function createUser(CreateUserRequest $request): User
    {
        $user = new User(
            UserId::generate(),
            $request->email,
            $request->name
        );

        $this->userRepository->save($user);
        $this->emailService->sendWelcomeEmail($user);

        return $user;
    }
}

// ❌ Bad - service locator pattern
final class UserService
{
    public function __construct(
        private ContainerInterface $container
    ) {
    }

    public function createUser(CreateUserRequest $request): User
    {
        $repository = $this->container->get('user.repository');
        // implementation
    }
}
```

### Controllers

```php
// ✅ Good - slim controllers
namespace App\Interfaces\Http\Controller;

use App\Application\UseCase\CreateUserUseCase;
use App\Application\DTO\CreateUserRequest;
use Symfony\Bundle\FrameworkBundle\Controller\AbstractController;
use Symfony\Component\HttpFoundation\JsonResponse;
use Symfony\Component\HttpFoundation\Request;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\Routing\Annotation\Route;

#[Route('/api/users')]
final class UserController extends AbstractController
{
    public function __construct(
        private readonly CreateUserUseCase $createUserUseCase,
    ) {
    }

    #[Route('', methods: ['POST'])]
    public function create(Request $request): JsonResponse
    {
        $data = json_decode($request->getContent(), true);

        $userRequest = new CreateUserRequest(
            email: $data['email'],
            name: $data['name']
        );

        $user = $this->createUserUseCase->execute($userRequest);

        return $this->json($user, Response::HTTP_CREATED);
    }

    #[Route('/{id}', methods: ['GET'])]
    public function show(string $id): JsonResponse
    {
        // Use ParamConverter or manual fetching
        $user = $this->userRepository->findById(new UserId($id));

        if (!$user) {
            throw $this->createNotFoundException('User not found');
        }

        return $this->json($user);
    }
}
```

### Entities and Doctrine

```php
// ✅ Good - entity with Doctrine attributes
namespace App\Infrastructure\Persistence\Entity;

use App\Domain\ValueObject\UserId;
use Doctrine\ORM\Mapping as ORM;

#[ORM\Entity]
#[ORM\Table(name: 'users')]
class UserEntity
{
    #[ORM\Id]
    #[ORM\Column(type: 'string', length: 36)]
    private string $id;

    #[ORM\Column(type: 'string', length: 255, unique: true)]
    private string $email;

    #[ORM\Column(type: 'string', length: 255)]
    private string $name;

    #[ORM\Column(type: 'datetime_immutable')]
    private DateTimeImmutable $createdAt;

    public function __construct(
        string $id,
        string $email,
        string $name,
        DateTimeImmutable $createdAt
    ) {
        $this->id = $id;
        $this->email = $email;
        $this->name = $name;
        $this->createdAt = $createdAt;
    }

    // Getters only, no setters for immutability
    public function getId(): string
    {
        return $this->id;
    }

    public function getEmail(): string
    {
        return $this->email;
    }
}
```

### Repositories

```php
// ✅ Good - repository implementation
namespace App\Infrastructure\Persistence\Repository;

use App\Domain\Entity\User;
use App\Domain\Repository\UserRepositoryInterface;
use App\Domain\ValueObject\UserId;
use App\Infrastructure\Persistence\Entity\UserEntity;
use Doctrine\Bundle\DoctrineBundle\Repository\ServiceEntityRepository;
use Doctrine\Persistence\ManagerRegistry;

final class DoctrineUserRepository extends ServiceEntityRepository implements UserRepositoryInterface
{
    public function __construct(ManagerRegistry $registry)
    {
        parent::__construct($registry, UserEntity::class);
    }

    public function save(User $user): void
    {
        $entity = new UserEntity(
            $user->getId()->toString(),
            $user->getEmail(),
            $user->getName(),
            $user->getCreatedAt()
        );

        $this->getEntityManager()->persist($entity);
        $this->getEntityManager()->flush();
    }

    public function findById(UserId $id): ?User
    {
        $entity = $this->find($id->toString());

        if (!$entity) {
            return null;
        }

        return $this->toDomain($entity);
    }

    private function toDomain(UserEntity $entity): User
    {
        return new User(
            new UserId($entity->getId()),
            $entity->getEmail(),
            $entity->getName(),
            $entity->getCreatedAt()
        );
    }
}
```

### Exception Handling

```php
// ✅ Good - custom exceptions
namespace App\Domain\Exception;

use RuntimeException;

final class UserNotFoundException extends RuntimeException
{
    public static function withId(UserId $id): self
    {
        return new self(sprintf('User with ID "%s" not found', $id->toString()));
    }
}

// ✅ Good - exception listener
namespace App\Infrastructure\Http\EventListener;

use App\Domain\Exception\UserNotFoundException;
use Symfony\Component\HttpFoundation\JsonResponse;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\HttpKernel\Event\ExceptionEvent;
use Symfony\Component\HttpKernel\Exception\HttpExceptionInterface;

final class ExceptionListener
{
    public function onKernelException(ExceptionEvent $event): void
    {
        $exception = $event->getThrowable();

        $response = match (true) {
            $exception instanceof UserNotFoundException => new JsonResponse(
                ['error' => $exception->getMessage()],
                Response::HTTP_NOT_FOUND
            ),
            $exception instanceof HttpExceptionInterface => new JsonResponse(
                ['error' => $exception->getMessage()],
                $exception->getStatusCode()
            ),
            default => new JsonResponse(
                ['error' => 'Internal server error'],
                Response::HTTP_INTERNAL_SERVER_ERROR
            ),
        };

        $event->setResponse($response);
    }
}
```

## Error Handling

### Use Exceptions for Exceptional Cases

```php
// ✅ Good
public function getUser(UserId $id): User
{
    $user = $this->repository->findById($id);

    if (!$user) {
        throw UserNotFoundException::withId($id);
    }

    return $user;
}

// ✅ Good - validation exceptions
public function createUser(CreateUserRequest $request): User
{
    if (!filter_var($request->email, FILTER_VALIDATE_EMAIL)) {
        throw new InvalidEmailException($request->email);
    }

    // implementation
}
```

### Try-Catch Blocks

```php
// ✅ Good - catch specific exceptions
try {
    $user = $this->userService->createUser($request);
} catch (DuplicateEmailException $e) {
    $this->logger->warning('Duplicate email attempt', ['email' => $request->email]);
    throw new ConflictException('Email already exists');
} catch (ValidationException $e) {
    $this->logger->info('Validation failed', ['errors' => $e->getErrors()]);
    throw new BadRequestException($e->getMessage());
}

// ❌ Bad - catching generic Exception
try {
    $user = $this->userService->createUser($request);
} catch (Exception $e) {
    // Too broad
}
```

## Testing

### PHPUnit Test Structure

```php
// ✅ Good - descriptive test methods
namespace App\Tests\Domain\Entity;

use App\Domain\Entity\Task;
use App\Domain\ValueObject\TaskId;
use App\Domain\ValueObject\TaskStatus;
use DateTimeImmutable;
use PHPUnit\Framework\TestCase;

final class TaskTest extends TestCase
{
    public function testCanCreateTask(): void
    {
        // Arrange
        $id = TaskId::generate();
        $title = 'Test Task';
        $status = TaskStatus::PENDING;
        $createdAt = new DateTimeImmutable();

        // Act
        $task = new Task($id, $title, $status, $createdAt);

        // Assert
        self::assertEquals($id, $task->getId());
        self::assertEquals($title, $task->getTitle());
        self::assertEquals($status, $task->getStatus());
    }

    public function testCanUpdateTaskTitle(): void
    {
        // Arrange
        $task = $this->createTask();
        $newTitle = 'Updated Title';

        // Act
        $task->updateTitle($newTitle);

        // Assert
        self::assertEquals($newTitle, $task->getTitle());
    }

    public function testThrowsExceptionWhenTitleIsEmpty(): void
    {
        // Arrange & Assert
        $this->expectException(InvalidArgumentException::class);
        $this->expectExceptionMessage('Title cannot be empty');

        // Act
        $task = $this->createTask();
        $task->updateTitle('');
    }

    private function createTask(): Task
    {
        return new Task(
            TaskId::generate(),
            'Test Task',
            TaskStatus::PENDING,
            new DateTimeImmutable()
        );
    }
}
```

### Data Providers

```php
// ✅ Good - use data providers for multiple test cases
/**
 * @dataProvider invalidEmailProvider
 */
public function testThrowsExceptionForInvalidEmail(string $email): void
{
    $this->expectException(InvalidEmailException::class);

    $this->validator->validateEmail($email);
}

public static function invalidEmailProvider(): array
{
    return [
        ['invalid'],
        ['@example.com'],
        ['user@'],
        ['user @example.com'],
        [''],
    ];
}
```

### Mocking with PHPUnit

```php
// ✅ Good - mock dependencies
public function testCreatesUserSuccessfully(): void
{
    // Arrange
    $repository = $this->createMock(UserRepositoryInterface::class);
    $emailService = $this->createMock(EmailServiceInterface::class);

    $repository->expects($this->once())
        ->method('save')
        ->with($this->isInstanceOf(User::class));

    $emailService->expects($this->once())
        ->method('sendWelcomeEmail');

    $service = new UserService($repository, $emailService);

    $request = new CreateUserRequest('user@example.com', 'John Doe');

    // Act
    $user = $service->createUser($request);

    // Assert
    self::assertInstanceOf(User::class, $user);
    self::assertEquals('user@example.com', $user->getEmail());
}
```

## Documentation

### PHPDoc Comments

```php
/**
 * Represents a user in the system.
 */
final class User
{
    /**
     * Creates a new user instance.
     *
     * @param UserId $id The unique identifier
     * @param string $email The user's email address
     * @param string $name The user's full name
     * @param DateTimeImmutable $createdAt The creation timestamp
     */
    public function __construct(
        private readonly UserId $id,
        private readonly string $email,
        private readonly string $name,
        private readonly DateTimeImmutable $createdAt,
    ) {
    }

    /**
     * Retrieves the user's email address.
     *
     * @return string The email address
     */
    public function getEmail(): string
    {
        return $this->email;
    }
}

/**
 * Creates a new user in the system.
 *
 * @param CreateUserRequest $request The user creation request
 *
 * @return User The created user
 *
 * @throws InvalidEmailException If the email format is invalid
 * @throws DuplicateEmailException If the email already exists
 */
public function createUser(CreateUserRequest $request): User
{
    // implementation
}
```

## Tooling

### PHP CS Fixer

Configure PHP CS Fixer for PSR-12 compliance:

```php
// .php-cs-fixer.php
<?php

$finder = PhpCsFixer\Finder::create()
    ->in(__DIR__ . '/src')
    ->in(__DIR__ . '/tests');

return (new PhpCsFixer\Config())
    ->setRules([
        '@PSR12' => true,
        '@Symfony' => true,
        'array_syntax' => ['syntax' => 'short'],
        'ordered_imports' => ['sort_algorithm' => 'alpha'],
        'no_unused_imports' => true,
        'not_operator_with_successor_space' => false,
        'trailing_comma_in_multiline' => ['elements' => ['arrays']],
        'phpdoc_scalar' => true,
        'unary_operator_spaces' => true,
        'binary_operator_spaces' => true,
        'blank_line_before_statement' => [
            'statements' => ['break', 'continue', 'declare', 'return', 'throw', 'try'],
        ],
        'phpdoc_single_line_var_spacing' => true,
        'phpdoc_var_without_name' => true,
        'method_argument_space' => [
            'on_multiline' => 'ensure_fully_multiline',
            'keep_multiple_spaces_after_comma' => true,
        ],
    ])
    ->setFinder($finder);
```

### PHPStan

Configure PHPStan for static analysis:

```neon
# phpstan.neon
parameters:
    level: 8
    paths:
        - src
        - tests
    excludePaths:
        - src/Kernel.php
    checkMissingIterableValueType: false
    checkGenericClassInNonGenericObjectType: false
```

### Composer Scripts

```json
{
    "scripts": {
        "cs-fix": "php-cs-fixer fix",
        "cs-check": "php-cs-fixer fix --dry-run --diff",
        "phpstan": "phpstan analyse",
        "test": "phpunit",
        "test-coverage": "phpunit --coverage-html coverage"
    }
}
```

## Common Pitfalls

### Avoid Type Juggling

```php
// ❌ Bad - loose comparison
if ($value == '0') {
    // This matches 0, '0', false, null, []
}

// ✅ Good - strict comparison
if ($value === '0') {
    // This only matches '0'
}
```

### Don't Use Global State

```php
// ❌ Bad
global $database;
$users = $database->query('SELECT * FROM users');

// ✅ Good - dependency injection
public function __construct(
    private readonly Connection $database
) {
}

public function getUsers(): array
{
    return $this->database->fetchAllAssociative('SELECT * FROM users');
}
```

### Avoid Magic Methods Overuse

```php
// ❌ Bad - unclear behavior
class User
{
    private array $data = [];

    public function __get(string $name): mixed
    {
        return $this->data[$name] ?? null;
    }

    public function __set(string $name, mixed $value): void
    {
        $this->data[$name] = $value;
    }
}

// ✅ Good - explicit methods
class User
{
    public function __construct(
        private readonly string $email,
        private readonly string $name,
    ) {
    }

    public function getEmail(): string
    {
        return $this->email;
    }

    public function getName(): string
    {
        return $this->name;
    }
}
```

## Summary

- Follow PSR-1, PSR-12, and PSR-4 standards
- Use strict types and type declarations
- Leverage modern PHP features (8.0+)
- Follow Symfony best practices for DI and architecture
- Write comprehensive tests with PHPUnit
- Use PHP CS Fixer and PHPStan for code quality
- Document public APIs with PHPDoc
- Prefer immutability and explicit code over magic

