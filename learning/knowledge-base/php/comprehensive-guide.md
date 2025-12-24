# PHP Comprehensive Guide

**Purpose**: Unified reference for all PHP development in the workspace.

**Last Updated**: November 24, 2025

---

## Quick Navigation

- [Language Conventions](#language-conventions)
- [Type Declarations](#type-declarations)
- [Error Handling](#error-handling)
- [Dependency Injection](#dependency-injection)
- [Testing](#testing)
- [Frameworks](#frameworks)
- [Code Quality](#code-quality)
- [Resources](#resources)

---

## Language Conventions

### Naming Conventions (PSR-12)

**Variables**: `$camelCase`
```php
$userName = "John";
$isActive = true;
```

**Functions**: `snake_case`
```php
function create_user($email, $name) { }
function get_user_by_id($id) { }
```

**Classes**: `PascalCase`
```php
class User { }
class UserService { }
interface UserRepository { }
```

**Constants**: `SCREAMING_SNAKE_CASE`
```php
const MAX_RETRIES = 3;
const DEFAULT_TIMEOUT_MS = 5000;
```

**Methods**: `camelCase`
```php
public function getUserById($id) { }
public function createUser($email, $name) { }
```

**Files**: `PascalCase` (matching class name)
```
src/
├── User.php
├── UserService.php
└── index.php
```

**Namespace**: `PascalCase`
```php
namespace App\Domain;
namespace App\Application;
namespace App\Infrastructure;
```

---

## Type Declarations

### Type Hints (PHP 7.0+)

```php
// ❌ Weak: No type hints
function createUser($email, $name) {
    return new User($email, $name);
}

// ✅ Strong: Full type hints
function createUser(string $email, string $name): User {
    return new User($email, $name);
}
```

### Strict Types

```php
<?php
declare(strict_types=1);

namespace App\Domain;

// Enforce strict type checking
function createUser(string $email, string $name): User {
    return new User($email, $name);
}
```

### Nullable Types (PHP 7.1+)

```php
// Optional parameter
function getUser(string $id): ?User {
    return $this->repository->findById($id);
}

// Union types (PHP 8.0+)
function process(int|string $value): void {
    // Handle both int and string
}
```

---

## Error Handling

### Custom Exception Classes

```php
<?php
declare(strict_types=1);

namespace App\Domain\Exception;

class UserException extends \Exception {
    private string $code;
    private int $statusCode;

    public function __construct(
        string $code,
        string $message,
        int $statusCode = 400
    ) {
        parent::__construct($message);
        $this->code = $code;
        $this->statusCode = $statusCode;
    }

    public function getCode(): string {
        return $this->code;
    }

    public function getStatusCode(): int {
        return $this->statusCode;
    }
}

class UserNotFoundException extends UserException {
    public function __construct(string $userId) {
        parent::__construct(
            'USER_NOT_FOUND',
            "User {$userId} not found",
            404
        );
    }
}
```

### Error Handling Pattern

```php
// ❌ Weak: Silently ignoring errors
try {
    $user = $this->getUser($id);
} catch (Exception $e) {
    // Silently ignore
}

// ✅ Strong: Explicit error handling
try {
    $user = $this->getUser($id);
} catch (UserNotFoundException $e) {
    $this->logger->error("User not found: {$e->getCode()}");
    throw $e;
} catch (Exception $e) {
    $this->logger->error("Unexpected error", ['exception' => $e]);
    throw new RuntimeException("Failed to get user", 0, $e);
}
```

---

## Dependency Injection

### Constructor Injection

```php
<?php
declare(strict_types=1);

namespace App\Application;

use App\Domain\Repository\UserRepository;
use App\Infrastructure\Service\EmailService;

class UserService {
    public function __construct(
        private UserRepository $userRepository,
        private EmailService $emailService
    ) {}

    public function createUser(string $email, string $name): User {
        $user = new User($email, $name);
        $this->userRepository->save($user);
        $this->emailService->sendWelcome($user);
        return $user;
    }
}
```

### Service Container (Laravel)

```php
// Register services
$container->bind(UserRepository::class, UserRepositoryImpl::class);
$container->bind(EmailService::class, EmailServiceImpl::class);

// Resolve services
$userService = $container->make(UserService::class);
```

---

## Testing

### Unit Tests with PHPUnit

```php
<?php

namespace Tests\Unit;

use PHPUnit\Framework\TestCase;
use App\Application\UserService;
use App\Domain\Repository\UserRepository;

class UserServiceTest extends TestCase {
    private UserService $userService;
    private UserRepository $userRepository;

    protected function setUp(): void {
        $this->userRepository = $this->createMock(UserRepository::class);
        $this->userService = new UserService($this->userRepository);
    }

    public function testCreateUser(): void {
        $this->userRepository
            ->expects($this->once())
            ->method('save');

        $user = $this->userService->createUser('user@example.com', 'John');

        $this->assertEquals('user@example.com', $user->getEmail());
        $this->assertEquals('John', $user->getName());
    }
}
```

### Integration Tests

```php
<?php

namespace Tests\Integration;

use PHPUnit\Framework\TestCase;
use Illuminate\Foundation\Testing\RefreshDatabase;

class UserControllerTest extends TestCase {
    use RefreshDatabase;

    public function testCreateUser(): void {
        $response = $this->postJson('/api/users', [
            'email' => 'user@example.com',
            'name' => 'John'
        ]);

        $response->assertStatus(201);
        $response->assertJsonStructure(['id', 'email', 'name']);
    }
}
```

---

## Frameworks

### Backend Frameworks

**Laravel** (Recommended for full-featured applications):
```php
<?php

namespace App\Http\Controllers;

use App\Models\User;
use App\Http\Requests\CreateUserRequest;

class UserController extends Controller {
    public function show(string $id) {
        $user = User::findOrFail($id);
        return response()->json($user);
    }

    public function store(CreateUserRequest $request) {
        $user = User::create($request->validated());
        return response()->json($user, 201);
    }
}
```

**Symfony** (Enterprise framework):
```php
<?php

namespace App\Controller;

use Symfony\Bundle\FrameworkBundle\Controller\AbstractController;
use Symfony\Component\HttpFoundation\JsonResponse;
use Symfony\Component\Routing\Annotation\Route;

class UserController extends AbstractController {
    #[Route('/users/{id}', methods: ['GET'])]
    public function show(string $id): JsonResponse {
        $user = $this->userService->getUser($id);
        return $this->json($user);
    }

    #[Route('/users', methods: ['POST'])]
    public function create(Request $request): JsonResponse {
        $user = $this->userService->createUser($request->getPayload());
        return $this->json($user, 201);
    }
}
```

---

## Code Quality

### PHP-CS-Fixer Configuration

```php
<?php

$finder = PhpCsFixer\Finder::create()
    ->in(__DIR__ . '/src')
    ->in(__DIR__ . '/tests');

return (new PhpCsFixer\Config())
    ->setRules([
        '@PSR12' => true,
        'strict_param' => true,
        'declare_strict_types' => true,
    ])
    ->setFinder($finder);
```

### PHPStan Configuration

```neon
parameters:
    level: 9
    paths:
        - src
    excludePaths:
        - tests
```

---

## Resources

### Steering Guidance
- [Language Steering Guide](../../.ai/control-sack/language-steering.md) - PHP conventions

### Style Guide
- [PHP Style Guide](../../style-guides/php.md)

### Boilerplates
- [Symfony Boilerplate](../../boilerplates/php-symfony/)

---

## Anti-Patterns to Avoid

### ❌ Global Variables
```php
// Bad
global $user;
$user = new User();

// Good
$user = new User();
return $user;
```

### ❌ Silent Failures
```php
// Bad
$user = @$this->getUser($id);

// Good
try {
    $user = $this->getUser($id);
} catch (UserNotFoundException $e) {
    $this->logger->error("User not found", ['id' => $id]);
    throw $e;
}
```

### ❌ Type Juggling Issues
```php
// Bad
if ($value == "0") {
    // This is true for many values!
}

// Good
if ($value === "0") {
    // Strict comparison
}
```

---

## Quick Reference

| Topic | Pattern | Example |
|-------|---------|---------|
| Variables | $camelCase | `$userName` |
| Functions | snake_case | `create_user()` |
| Classes | PascalCase | `User`, `UserService` |
| Methods | camelCase | `getUserById()` |
| Constants | SCREAMING_SNAKE_CASE | `MAX_RETRIES` |
| Namespace | PascalCase | `App\Domain` |
| Type Hints | Explicit | `: User` |
| Testing | PHPUnit | `public function test()` |

---

## Getting Help

- **Community**: [PHP Docs](https://www.php.net/docs.php)
- **Laravel**: [Laravel Docs](https://laravel.com/docs)
- **Symfony**: [Symfony Docs](https://symfony.com/doc)
