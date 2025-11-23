# Naming Conventions

## Overview

This steering document establishes workspace-wide naming conventions that ensure consistency, readability, and maintainability across all projects. These standards respect language-specific conventions while providing clear guidance for workspace-level decisions.

## Core Principle

**Follow language-specific conventions first. Workspace preferences apply only where language conventions don't specify a standard.**

## Language-Specific Conventions

### TypeScript / JavaScript

**Reference**: [style-guides/typescript.md](../../style-guides/typescript.md)

**Standards**:

- **Variables**: `camelCase` (e.g., `userName`, `isActive`, `maxRetries`)
- **Functions**: `camelCase` (e.g., `getUserById`, `calculateTotal`, `validateEmail`)
- **Classes**: `PascalCase` (e.g., `UserService`, `ApiClient`, `ValidationError`)
- **Constants**: `SCREAMING_SNAKE_CASE` (e.g., `MAX_RETRIES`, `API_TIMEOUT`, `DEFAULT_PORT`)
- **Interfaces**: `PascalCase` with `I` prefix optional (e.g., `User`, `IUserRepository`)
- **Enums**: `PascalCase` (e.g., `UserRole`, `RequestStatus`)
- **Private members**: `_camelCase` or `#camelCase` (e.g., `_internalState`, `#privateField`)
- **File names**: `kebab-case` for components/modules (e.g., `user-service.ts`, `api-client.ts`)
- **Directory names**: `kebab-case` (e.g., `user-management/`, `api-clients/`)

**Workspace Preference**: Aligns with TypeScript conventions - `camelCase` for variables, `PascalCase` for classes/types, `kebab-case` for files.

### Python

**Reference**: [style-guides/python.md](../../style-guides/python.md)

**Standards** (PEP 8):

- **Variables**: `snake_case` (e.g., `user_name`, `is_active`, `max_retries`)
- **Functions**: `snake_case` (e.g., `get_user_by_id`, `calculate_total`, `validate_email`)
- **Classes**: `PascalCase` (e.g., `UserService`, `ApiClient`, `ValidationError`)
- **Constants**: `SCREAMING_SNAKE_CASE` (e.g., `MAX_RETRIES`, `API_TIMEOUT`, `DEFAULT_PORT`)
- **Private members**: `_snake_case` (e.g., `_internal_state`, `_private_field`)
- **File names**: `snake_case` (e.g., `user_service.py`, `api_client.py`)
- **Directory names**: `snake_case` (e.g., `user_management/`, `api_clients/`)

**Workspace Preference**: Does not apply - Python conventions are mandatory.

### Rust

**Reference**: [style-guides/rust.md](../../style-guides/rust.md) and [.kiro/steering/rust-code-quality.md](./rust-code-quality.md)

**Standards**:

- **Variables**: `snake_case` (e.g., `user_name`, `is_active`, `max_retries`)
- **Functions**: `snake_case` (e.g., `get_user_by_id`, `calculate_total`, `validate_email`)
- **Types/Structs**: `PascalCase` (e.g., `User`, `UserService`, `ApiClient`)
- **Enums**: `PascalCase` (e.g., `UserRole`, `RequestStatus`)
- **Constants**: `SCREAMING_SNAKE_CASE` (e.g., `MAX_RETRIES`, `API_TIMEOUT`, `DEFAULT_PORT`)
- **Modules**: `snake_case` (e.g., `user_service`, `api_client`)
- **File names**: `snake_case` (e.g., `user_service.rs`, `api_client.rs`)
- **Directory names**: `snake_case` (e.g., `user_management/`, `api_clients/`)

**Workspace Preference**: Does not apply - Rust conventions are mandatory.

### Go

**Reference**: [style-guides/go.md](../../style-guides/go.md)

**Standards**:

- **Variables**: `camelCase` (e.g., `userName`, `isActive`, `maxRetries`)
- **Functions**: `PascalCase` for exported, `camelCase` for unexported (e.g., `GetUserByID`, `getUserByID`)
- **Types**: `PascalCase` (e.g., `User`, `UserService`, `ApiClient`)
- **Constants**: `PascalCase` (e.g., `MaxRetries`, `ApiTimeout`, `DefaultPort`)
- **Interfaces**: `PascalCase` with `er` suffix (e.g., `Reader`, `Writer`, `UserRepository`)
- **File names**: `snake_case` (e.g., `user_service.go`, `api_client.go`)
- **Package names**: `lowercase` (e.g., `usermanagement`, `apiclient`)

**Workspace Preference**: Does not apply - Go conventions are mandatory.

### Kotlin

**Reference**: [style-guides/kotlin.md](../../style-guides/kotlin.md)

**Standards**:

- **Variables**: `camelCase` (e.g., `userName`, `isActive`, `maxRetries`)
- **Functions**: `camelCase` (e.g., `getUserById`, `calculateTotal`, `validateEmail`)
- **Classes**: `PascalCase` (e.g., `User`, `UserService`, `ApiClient`)
- **Constants**: `SCREAMING_SNAKE_CASE` (e.g., `MAX_RETRIES`, `API_TIMEOUT`, `DEFAULT_PORT`)
- **Interfaces**: `PascalCase` (e.g., `UserRepository`, `ApiClient`)
- **File names**: `PascalCase` matching class name (e.g., `User.kt`, `UserService.kt`)
- **Package names**: `lowercase` (e.g., `com.example.usermanagement`)

**Workspace Preference**: Aligns with Kotlin conventions - `camelCase` for variables, `PascalCase` for classes/files.

### Java

**Reference**: [style-guides/java.md](../../style-guides/java.md)

**Standards**:

- **Variables**: `camelCase` (e.g., `userName`, `isActive`, `maxRetries`)
- **Functions/Methods**: `camelCase` (e.g., `getUserById`, `calculateTotal`, `validateEmail`)
- **Classes**: `PascalCase` (e.g., `User`, `UserService`, `ApiClient`)
- **Constants**: `SCREAMING_SNAKE_CASE` (e.g., `MAX_RETRIES`, `API_TIMEOUT`, `DEFAULT_PORT`)
- **Interfaces**: `PascalCase` (e.g., `UserRepository`, `ApiClient`)
- **File names**: `PascalCase` matching class name (e.g., `User.java`, `UserService.java`)
- **Package names**: `lowercase` (e.g., `com.example.usermanagement`)

**Workspace Preference**: Aligns with Java conventions - `camelCase` for variables, `PascalCase` for classes/files.

### PHP

**Reference**: [style-guides/php.md](../../style-guides/php.md)

**Standards** (PSR-12):

- **Variables**: `$camelCase` (e.g., `$userName`, `$isActive`, `$maxRetries`)
- **Functions**: `snake_case` (e.g., `get_user_by_id`, `calculate_total`, `validate_email`)
- **Classes**: `PascalCase` (e.g., `User`, `UserService`, `ApiClient`)
- **Constants**: `SCREAMING_SNAKE_CASE` (e.g., `MAX_RETRIES`, `API_TIMEOUT`, `DEFAULT_PORT`)
- **Methods**: `camelCase` (e.g., `getUserById`, `calculateTotal`, `validateEmail`)
- **File names**: `PascalCase` matching class name (e.g., `User.php`, `UserService.php`)
- **Namespace**: `PascalCase` (e.g., `App\UserManagement`)

**Workspace Preference**: Does not apply - PHP conventions are mandatory.

### Dart / Flutter

**Reference**: [style-guides/dart.md](../../style-guides/dart.md)

**Standards**:

- **Variables**: `camelCase` (e.g., `userName`, `isActive`, `maxRetries`)
- **Functions**: `camelCase` (e.g., `getUserById`, `calculateTotal`, `validateEmail`)
- **Classes**: `PascalCase` (e.g., `User`, `UserService`, `ApiClient`)
- **Constants**: `camelCase` (e.g., `maxRetries`, `apiTimeout`, `defaultPort`)
- **File names**: `snake_case` (e.g., `user_service.dart`, `api_client.dart`)
- **Directory names**: `snake_case` (e.g., `user_management/`, `api_clients/`)

**Workspace Preference**: Aligns with Dart conventions - `camelCase` for variables, `PascalCase` for classes, `snake_case` for files.

### SvelteKit

**Reference**: [style-guides/sveltekit.md](../../style-guides/sveltekit.md)

**Standards**:

- **Variables**: `camelCase` (e.g., `userName`, `isActive`, `maxRetries`)
- **Functions**: `camelCase` (e.g., `getUserById`, `calculateTotal`, `validateEmail`)
- **Components**: `PascalCase` (e.g., `UserCard`, `ApiClient`, `ValidationError`)
- **Constants**: `SCREAMING_SNAKE_CASE` (e.g., `MAX_RETRIES`, `API_TIMEOUT`, `DEFAULT_PORT`)
- **File names**: `kebab-case` for routes/components (e.g., `user-card.svelte`, `+page.svelte`)
- **Directory names**: `kebab-case` (e.g., `user-management/`, `api-clients/`)

**Workspace Preference**: Aligns with SvelteKit conventions - `camelCase` for variables, `PascalCase` for components, `kebab-case` for files.

## Workspace-Level Conventions (Fully Compatible)

These preferences are applied universally across all languages without breaking any language conventions.

### Database Column Names

**Standard**: `snake_case` (e.g., `user_name`, `is_active`, `created_at`, `updated_at`)

**Rationale**:

- SQL convention
- Database-agnostic
- Consistent across all projects
- Readable in queries
- Compatible with all languages ✅

**Examples**:

```sql
CREATE TABLE users (
  id UUID PRIMARY KEY,
  user_name VARCHAR(100) NOT NULL,
  email_address VARCHAR(255) NOT NULL,
  is_active BOOLEAN DEFAULT true,
  created_at TIMESTAMP NOT NULL,
  updated_at TIMESTAMP NOT NULL,
  last_login_at TIMESTAMP
);
```

**Workspace Standard**: Mandatory for all database schemas (all languages).

### Resource File Names

**Standard**: `kebab-case` or `one-word` (e.g., `user-profile.json`, `config.yaml`, `settings.toml`)

**Rationale**:

- URL-friendly
- Consistent with web standards
- Readable in file systems
- Works across all operating systems
- Compatible with all languages ✅

**Examples**:

- Configuration: `app-config.yaml`, `database-config.toml`
- Data: `user-profile.json`, `team-settings.json`
- Documentation: `getting-started.md`, `api-reference.md`
- Assets: `logo.svg`, `hero-image.png`

**Workspace Standard**: Mandatory for all resource files (all languages).

### Constant Names

**Standard**: `SCREAMING_SNAKE_CASE` (all languages)

**Rationale**:

- Universal convention across all languages
- Clearly distinguishes constants from variables
- Readable and consistent
- Compatible with all languages ✅

**Examples**:

- `MAX_RETRIES`, `API_TIMEOUT`, `DEFAULT_PORT`
- `DATABASE_URL`, `JWT_SECRET`, `CACHE_TTL`
- `MIN_PASSWORD_LENGTH`, `MAX_FILE_SIZE`

**Workspace Standard**: Mandatory for all constants (all languages).

### Boolean Variable Patterns

**Standard**: Prefix with `is`, `has`, `can`, `should`, `will` (language-specific casing)

**Rationale**:

- Clearly indicates boolean type
- Improves code readability
- Compatible with all languages ✅
- Works with both camelCase and snake_case

**Examples**:

- TypeScript/Kotlin/Java: `isActive`, `hasPermission`, `canDelete`, `shouldRetry`, `willExpire`
- Python/Rust: `is_active`, `has_permission`, `can_delete`, `should_retry`, `will_expire`

**Workspace Standard**: Mandatory for all boolean variables (all languages).

### Collection Variable Patterns

**Standard**: Use plural names (language-specific casing)

**Rationale**:

- Clearly indicates multiple items
- Improves code readability
- Compatible with all languages ✅
- Works with both camelCase and snake_case

**Examples**:

- TypeScript/Kotlin/Java: `users`, `userList`, `items`, `results`
- Python/Rust: `users`, `user_list`, `items`, `results`

**Workspace Standard**: Mandatory for all collection variables (all languages).

### Code File Names

**Standard**: Follow language conventions (see Language-Specific Conventions above)

**Workspace Preference**: `PascalCase` for code files when language convention allows (Kotlin, Java, PHP)

**Examples by Language**:

- **TypeScript**: `user-service.ts`, `api-client.ts` (kebab-case)
- **Python**: `user_service.py`, `api_client.py` (snake_case)
- **Rust**: `user_service.rs`, `api_client.rs` (snake_case)
- **Go**: `user_service.go`, `api_client.go` (snake_case)
- **Kotlin**: `UserService.kt`, `ApiClient.kt` (PascalCase)
- **Java**: `UserService.java`, `ApiClient.java` (PascalCase)
- **PHP**: `UserService.php`, `ApiClient.php` (PascalCase)
- **Dart**: `user_service.dart`, `api_client.dart` (snake_case)

### Directory Names

**Standard**: Follow language conventions (see Language-Specific Conventions above)

**Workspace Preference**: `kebab-case` or `snake_case` depending on language

**Examples by Language**:

- **TypeScript**: `user-management/`, `api-clients/` (kebab-case)
- **Python**: `user_management/`, `api_clients/` (snake_case)
- **Rust**: `user_management/`, `api_clients/` (snake_case)
- **Go**: `usermanagement/`, `apiclient/` (lowercase)
- **Kotlin**: `usermanagement/`, `apiclient/` (lowercase)
- **Java**: `com/example/usermanagement/` (lowercase)
- **PHP**: `UserManagement/`, `ApiClients/` (PascalCase)
- **Dart**: `user_management/`, `api_clients/` (snake_case)

## Naming Patterns (Fully Compatible Preferences Applied)

### Boolean Variables ✅ (Fully Compatible)

**Pattern**: Prefix with `is`, `has`, `can`, `should`, `will` (with language-specific casing)

**Rationale**: Clearly indicates boolean type, improves readability, works across all languages

**Examples**:

- TypeScript/Kotlin/Java/Go/Dart/SvelteKit: `isActive`, `hasPermission`, `canDelete`, `shouldRetry`, `willExpire`
- Python/Rust/PHP: `is_active`, `has_permission`, `can_delete`, `should_retry`, `will_expire`

**Workspace Standard**: Mandatory for all boolean variables (all languages).

### Collection Variables ✅ (Fully Compatible)

**Pattern**: Use plural names (with language-specific casing)

**Rationale**: Clearly indicates multiple items, improves readability, works across all languages

**Examples**:

- TypeScript/Kotlin/Java/Go/Dart/SvelteKit: `users`, `userList`, `items`, `results`
- Python/Rust/PHP: `users`, `user_list`, `items`, `results`

**Workspace Standard**: Mandatory for all collection variables (all languages).

**Exception**: Use singular for single-item collections or when language convention differs.

### Constant Names ✅ (Fully Compatible)

**Pattern**: `SCREAMING_SNAKE_CASE` (all languages)

**Rationale**: Universal convention, clearly distinguishes constants, works across all languages

**Examples**:

- `MAX_RETRIES`, `API_TIMEOUT`, `DEFAULT_PORT`
- `DATABASE_URL`, `JWT_SECRET`, `CACHE_TTL`
- `MIN_PASSWORD_LENGTH`, `MAX_FILE_SIZE`

**Workspace Standard**: Mandatory for all constants (all languages).

### Private/Internal Names

**Pattern**: Prefix with underscore or use language-specific convention

**Examples**:

- TypeScript: `_internalState`, `#privateField`
- Python: `_internal_state`, `__private_field`
- Rust: No prefix, use `pub(crate)` or module privacy
- Go: Unexported names start with lowercase
- Kotlin: `private val _internalState`

### Acronyms ✅ (Fully Compatible)

**Pattern**: Treat as words, not all-caps (with language-specific casing)

**Rationale**: Improves readability, works across all languages

**Examples**:

- TypeScript/Kotlin/Java/Go/Dart/SvelteKit: `userId`, `apiClient`, `httpRequest`, `xmlParser` (not `userID`, `APIClient`, `HTTPRequest`, `XMLParser`)
- Python/Rust/PHP: `user_id`, `api_client`, `http_request`, `xml_parser` (not `userID`, `APIClient`, `HTTPRequest`, `XMLParser`)

**Workspace Standard**: Mandatory for all acronyms (all languages).

**Exception**: Single-letter acronyms in constants: `API_KEY`, `HTTP_STATUS`

### Abbreviations ✅ (Fully Compatible)

**Pattern**: Avoid abbreviations; use full words (with language-specific casing)

**Rationale**: Improves code clarity and maintainability, works across all languages

**Examples**:

- TypeScript/Kotlin/Java/Go/Dart/SvelteKit: `userName` (not `usrNm`), `maximumRetries` (not `maxRetries`), `configuration` (not `config`)
- Python/Rust/PHP: `user_name` (not `usr_nm`), `maximum_retries` (not `max_retries`), `configuration` (not `config`)

**Workspace Standard**: Mandatory for all variable names (all languages).

**Exception**: Common abbreviations are acceptable: `id`, `url`, `http`, `api`, `db`, `ui`

## Naming by Context (Fully Compatible Preferences Applied)

### API Endpoints ✅ (Fully Compatible)

**Pattern**: `kebab-case` in URLs, language-specific casing in request/response bodies

**Rationale**: URLs are standardized to kebab-case; request/response bodies follow language conventions

**Examples**:

```
GET /api/v1/users/{user-id}
GET /api/v1/user-profiles
POST /api/v1/users/{user-id}/verify-email

TypeScript/Kotlin/Java/Go/Dart/SvelteKit request body:
{
  "userName": "john_doe",
  "emailAddress": "john@example.com",
  "isActive": true
}

Python/Rust/PHP request body:
{
  "user_name": "john_doe",
  "email_address": "john@example.com",
  "is_active": true
}
```

**Workspace Standard**: Mandatory for all API endpoints (all languages).

### Database Tables ✅ (Fully Compatible)

**Pattern**: `snake_case`, plural names

**Rationale**: SQL convention, database-agnostic, works across all languages

**Examples**:

- `users`, `user_profiles`, `user_roles`
- `orders`, `order_items`, `order_statuses`
- `audit_logs`, `system_settings`

**Workspace Standard**: Mandatory for all database tables (all languages).

### Database Columns ✅ (Fully Compatible)

**Pattern**: `snake_case` (see Database Column Names section)

**Rationale**: SQL convention, database-agnostic, works across all languages

**Examples**:

- `user_id`, `user_name`, `email_address`
- `created_at`, `updated_at`, `deleted_at`
- `is_active`, `is_verified`, `is_deleted`

**Workspace Standard**: Mandatory for all database columns (all languages).

### Environment Variables ✅ (Fully Compatible)

**Pattern**: `SCREAMING_SNAKE_CASE`

**Rationale**: Universal convention, works across all languages

**Examples**:

- `DATABASE_URL`, `API_KEY`, `JWT_SECRET`
- `NODE_ENV`, `LOG_LEVEL`, `CACHE_TTL`
- `SMTP_HOST`, `SMTP_PORT`, `SMTP_USERNAME`

**Workspace Standard**: Mandatory for all environment variables (all languages).

### Git Branches ✅ (Fully Compatible)

**Pattern**: `kebab-case` with prefix

**Rationale**: URL-friendly, consistent, works across all languages

**Examples**:

- `feature/user-authentication`
- `bugfix/login-redirect`
- `hotfix/payment-processing`
- `refactor/database-schema`

**Workspace Standard**: Mandatory for all git branches (all languages).

### Git Commits ✅ (Fully Compatible)

**Pattern**: Imperative mood, lowercase, no period

**Rationale**: Consistent commit history, works across all languages

**Examples**:

- `add user authentication`
- `fix login redirect issue`
- `refactor database schema`
- `update api documentation`

**Workspace Standard**: Mandatory for all git commits (all languages).

### Test Files

**Pattern**: Follow language convention with `.test` or `.spec` suffix

**Examples**:

- TypeScript: `user-service.test.ts`, `api-client.spec.ts`
- Python: `test_user_service.py`, `test_api_client.py`
- Rust: `user_service.rs` (tests in same file)
- Go: `user_service_test.go`, `api_client_test.go`

### Configuration Files ✅ (Fully Compatible)

**Pattern**: `kebab-case` or `one-word`

**Rationale**: URL-friendly, consistent, works across all languages

**Examples**:

- `app-config.yaml`, `database-config.toml`
- `jest.config.js`, `tsconfig.json`
- `cargo.toml`, `pyproject.toml`
- `.env.local`, `.env.production`

**Workspace Standard**: Mandatory for all configuration files (all languages).

## Workspace-Specific Conventions (Fully Compatible Preferences Applied)

### Project Names ✅ (Fully Compatible)

**Pattern**: `kebab-case`

**Rationale**: URL-friendly, consistent, works across all languages

**Examples**:

- `user-management-service`
- `api-gateway`
- `mobile-app`
- `web-dashboard`

**Workspace Standard**: Mandatory for all project names (all languages).

### Module/Package Names

**Pattern**: Follow language convention (see Language-Specific Conventions)

**Examples**:

- TypeScript: `user-management`, `api-clients`
- Python: `user_management`, `api_clients`
- Rust: `user_management`, `api_clients`
- Go: `usermanagement`, `apiclient`
- Kotlin: `com.example.usermanagement`
- Java: `com.example.usermanagement`

### Feature Flags ✅ (Fully Compatible)

**Pattern**: `SCREAMING_SNAKE_CASE` with feature prefix

**Rationale**: Clearly distinguishes feature flags, works across all languages

**Examples**:

- `FEATURE_NEW_DASHBOARD`
- `FEATURE_BETA_API`
- `FEATURE_EXPERIMENTAL_SEARCH`

**Workspace Standard**: Mandatory for all feature flags (all languages).

### Metrics and Monitoring ✅ (Fully Compatible)

**Pattern**: `snake_case` with underscore separators

**Rationale**: Standard for monitoring systems, works across all languages

**Examples**:

- `http_requests_total`
- `database_query_duration_seconds`
- `cache_hit_ratio`
- `user_registration_count`

**Workspace Standard**: Mandatory for all metrics (all languages).

### Log Fields ✅ (Fully Compatible)

**Pattern**: `snake_case`

**Rationale**: Standard for logging systems, works across all languages

**Examples**:

```json
{
  "timestamp": "2024-11-21T10:30:00Z",
  "log_level": "info",
  "user_id": "user-123",
  "request_id": "req-456",
  "response_time_ms": 145,
  "error_message": "User not found"
}
```

**Workspace Standard**: Mandatory for all log fields (all languages).

## Naming Conventions by Layer

### Domain Layer

**Entities**: `PascalCase` (e.g., `User`, `Order`, `Product`)

**Value Objects**: `PascalCase` (e.g., `Email`, `Money`, `Address`)

**Aggregates**: `PascalCase` (e.g., `UserAggregate`, `OrderAggregate`)

**Domain Events**: `PascalCase` with `Event` suffix (e.g., `UserCreatedEvent`, `OrderPlacedEvent`)

**Domain Services**: `PascalCase` with `Service` suffix (e.g., `UserService`, `OrderService`)

**Repositories**: `PascalCase` with `Repository` suffix (e.g., `UserRepository`, `OrderRepository`)

### Application Layer

**Use Cases**: `PascalCase` with `UseCase` suffix (e.g., `CreateUserUseCase`, `PlaceOrderUseCase`)

**DTOs**: `PascalCase` with `Dto` suffix (e.g., `CreateUserDto`, `UserResponseDto`)

**Commands**: `PascalCase` with `Command` suffix (e.g., `CreateUserCommand`, `UpdateOrderCommand`)

**Queries**: `PascalCase` with `Query` suffix (e.g., `GetUserQuery`, `ListOrdersQuery`)

### Infrastructure Layer

**Repositories (Implementation)**: `PascalCase` with `Repository` suffix (e.g., `UserRepository`, `OrderRepository`)

**API Clients**: `PascalCase` with `Client` suffix (e.g., `PaymentClient`, `EmailClient`)

**Adapters**: `PascalCase` with `Adapter` suffix (e.g., `DatabaseAdapter`, `CacheAdapter`)

**Gateways**: `PascalCase` with `Gateway` suffix (e.g., `PaymentGateway`, `NotificationGateway`)

### Interface Layer

**Controllers**: `PascalCase` with `Controller` suffix (e.g., `UserController`, `OrderController`)

**Resolvers (GraphQL)**: `PascalCase` with `Resolver` suffix (e.g., `UserResolver`, `OrderResolver`)

**Handlers**: `PascalCase` with `Handler` suffix (e.g., `CreateUserHandler`, `UpdateOrderHandler`)

## Consistency Checklist (Fully Compatible Preferences Applied)

### Fully Compatible Standards (Apply to All Languages) ✅

- [ ] All constants use `SCREAMING_SNAKE_CASE`
- [ ] All database columns use `snake_case`
- [ ] All database tables use `snake_case` with plural names
- [ ] All resource files use `kebab-case` or `one-word`
- [ ] All configuration files use `kebab-case` or `one-word`
- [ ] All API endpoints use `kebab-case` in URLs
- [ ] All boolean variables use `is`, `has`, `can`, `should`, `will` prefix
- [ ] All collection variables use plural names
- [ ] All acronyms treated as words (not all-caps)
- [ ] All abbreviations avoided (except common ones: `id`, `url`, `http`, `api`, `db`, `ui`)
- [ ] All environment variables use `SCREAMING_SNAKE_CASE`
- [ ] All git branches use `kebab-case` with prefix
- [ ] All git commits use imperative mood, lowercase, no period
- [ ] All project names use `kebab-case`
- [ ] All feature flags use `SCREAMING_SNAKE_CASE` with feature prefix
- [ ] All metrics use `snake_case` with underscore separators
- [ ] All log fields use `snake_case`

### Language-Specific Standards (Follow Language Conventions)

- [ ] All variables follow language conventions (camelCase or snake_case)
- [ ] All functions/methods follow language conventions (camelCase or snake_case)
- [ ] All classes/types follow language conventions (PascalCase)
- [ ] All code files follow language conventions (kebab-case, snake_case, or PascalCase)
- [ ] All directories follow language conventions (kebab-case, snake_case, or lowercase)
- [ ] All test files follow language conventions with `.test` or `.spec` suffix

## Related Documentation

- **TypeScript Style Guide**: [style-guides/typescript.md](../../style-guides/typescript.md)
- **Python Style Guide**: [style-guides/python.md](../../style-guides/python.md)
- **Rust Style Guide**: [style-guides/rust.md](../../style-guides/rust.md)
- **Go Style Guide**: [style-guides/go.md](../../style-guides/go.md)
- **Kotlin Style Guide**: [style-guides/kotlin.md](../../style-guides/kotlin.md)
- **Java Style Guide**: [style-guides/java.md](../../style-guides/java.md)
- **PHP Style Guide**: [style-guides/php.md](../../style-guides/php.md)
- **Dart Style Guide**: [style-guides/dart.md](../../style-guides/dart.md)
- **SvelteKit Style Guide**: [style-guides/sveltekit.md](../../style-guides/sveltekit.md)
- **General Coding Standards**: [style-guides/CODING-STANDARDS.md](../../style-guides/CODING-STANDARDS.md)
- **File Naming**: [style-guides/file-naming.md](../../style-guides/file-naming.md)
- **Code Quality Standards**: [.kiro/steering/code-quality-standards.md](./code-quality-standards.md)
- **Rust Code Quality**: [.kiro/steering/rust-code-quality.md](./rust-code-quality.md)
- **Rust Module Organization**: [.kiro/steering/rust-module-organization.md](./rust-module-organization.md)

## Quick Reference

| Context | Convention | Example |
|---------|-----------|---------|
| TypeScript Variables | camelCase | `userName`, `isActive` |
| TypeScript Classes | PascalCase | `UserService`, `ApiClient` |
| TypeScript Files | kebab-case | `user-service.ts` |
| Python Variables | snake_case | `user_name`, `is_active` |
| Python Functions | snake_case | `get_user_by_id` |
| Python Files | snake_case | `user_service.py` |
| Rust Variables | snake_case | `user_name`, `is_active` |
| Rust Types | PascalCase | `User`, `UserService` |
| Rust Files | snake_case | `user_service.rs` |
| Kotlin Variables | camelCase | `userName`, `isActive` |
| Kotlin Classes | PascalCase | `User`, `UserService` |
| Kotlin Files | PascalCase | `User.kt`, `UserService.kt` |
| Java Variables | camelCase | `userName`, `isActive` |
| Java Classes | PascalCase | `User`, `UserService` |
| Java Files | PascalCase | `User.java`, `UserService.java` |
| Database Columns | snake_case | `user_name`, `is_active` |
| Resource Files | kebab-case | `app-config.yaml` |
| Environment Variables | SCREAMING_SNAKE_CASE | `DATABASE_URL`, `API_KEY` |
| Git Branches | kebab-case | `feature/user-auth` |
| API Endpoints | kebab-case | `/api/v1/user-profiles` |
| Constants | SCREAMING_SNAKE_CASE | `MAX_RETRIES`, `API_TIMEOUT` |

## Summary

**Language conventions are mandatory and take precedence over workspace preferences.**

Workspace preferences apply only where language conventions don't specify a standard:

- **Database columns**: Always `snake_case`
- **Resource files**: Always `kebab-case` or `one-word`
- **Code files**: Follow language convention (with `PascalCase` preference for Kotlin/Java/PHP when applicable)
- **Variables**: Follow language convention (with `camelCase` preference for TypeScript/Kotlin/Java/Go/Dart)

This ensures consistency within each language ecosystem while maintaining workspace-wide standards where appropriate.
