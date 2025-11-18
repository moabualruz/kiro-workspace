# Comprehensive File Naming Standards

This document defines standardized file naming conventions across all supported programming languages and frameworks. Consistent naming improves code readability, discoverability, and maintainability.

## Core Principles

1. **Clarity**: Names should clearly indicate file purpose
2. **Consistency**: Use the same patterns across all projects
3. **Discoverability**: Names should be searchable and predictable
4. **Language Conventions**: Follow language-specific idioms
5. **Uniqueness**: Avoid ambiguous or duplicate names

## General Rules

- Use **lowercase** for most file names (except language-specific conventions)
- Use **hyphens** (`-`) to separate words in file names
- Use **underscores** (`_`) for special cases (test files, private modules)
- Use **PascalCase** only when required by language conventions
- Avoid spaces, special characters, and ambiguous abbreviations
- Keep names concise but descriptive

## Language-Specific Conventions

### TypeScript/JavaScript

#### File Naming Patterns

| File Type | Pattern | Example |
|-----------|---------|---------|
| Component | `{name}.component.ts` | `user-profile.component.ts` |
| Service | `{name}.service.ts` | `user.service.ts` |
| Module | `{name}.module.ts` | `user.module.ts` |
| Guard | `{name}.guard.ts` | `auth.guard.ts` |
| Interceptor | `{name}.interceptor.ts` | `logging.interceptor.ts` |
| Pipe | `{name}.pipe.ts` | `date-format.pipe.ts` |
| Directive | `{name}.directive.ts` | `highlight.directive.ts` |
| DTO | `{action}-{resource}.dto.ts` | `create-user.dto.ts` |
| Entity | `{name}.entity.ts` | `user.entity.ts` |
| Repository | `{name}.repository.ts` | `user.repository.ts` |
| Controller | `{name}.controller.ts` | `user.controller.ts` |
| Test | `{name}.spec.ts` | `user.service.spec.ts` |
| Configuration | `{name}.config.ts` | `database.config.ts` |
| Constant | `{name}.constant.ts` | `app.constant.ts` |
| Type/Interface | `{name}.types.ts` | `user.types.ts` |
| Utility | `{name}.util.ts` | `validators.util.ts` |
| Middleware | `{name}.middleware.ts` | `auth.middleware.ts` |
| Filter | `{name}.filter.ts` | `http-exception.filter.ts` |

#### Entity File Naming

```
entities/
├── user.entity.ts              # User entity
├── order.entity.ts             # Order entity
├── product.entity.ts           # Product entity
└── index.ts                    # Barrel export
```

#### Service File Naming

```
services/
├── user.service.ts             # User service
├── order.service.ts            # Order service
├── payment.service.ts          # Payment service
└── index.ts                    # Barrel export
```

#### Controller File Naming

```
controllers/
├── user.controller.ts          # User controller
├── order.controller.ts         # Order controller
├── health.controller.ts        # Health check controller
└── index.ts                    # Barrel export
```

#### Repository File Naming

```
repositories/
├── user.repository.ts          # User repository
├── order.repository.ts         # Order repository
├── base.repository.ts          # Base repository
└── index.ts                    # Barrel export
```

#### Test File Naming

```
__tests__/
├── user.service.spec.ts        # Service tests
├── user.controller.spec.ts     # Controller tests
├── user.repository.spec.ts     # Repository tests
└── fixtures/
    ├── user.fixture.ts         # User test data
    └── order.fixture.ts        # Order test data
```

### Python

#### File Naming Patterns

| File Type | Pattern | Example |
|-----------|---------|---------|
| Module | `{name}.py` | `user_service.py` |
| Class | `{name}.py` | `user.py` |
| Test | `test_{name}.py` | `test_user_service.py` |
| Configuration | `{name}_config.py` | `database_config.py` |
| Constant | `{name}_constant.py` | `app_constant.py` |
| Utility | `{name}_util.py` | `validators_util.py` |
| Factory | `{name}_factory.py` | `user_factory.py` |
| Fixture | `{name}_fixture.py` | `user_fixture.py` |

#### Entity File Naming

```
models/
├── user.py                     # User model
├── order.py                    # Order model
├── product.py                  # Product model
└── __init__.py                 # Package init
```

#### Service File Naming

```
services/
├── user_service.py             # User service
├── order_service.py            # Order service
├── payment_service.py          # Payment service
└── __init__.py                 # Package init
```

#### Controller/Endpoint File Naming

```
api/
├── v1/
│   ├── endpoints/
│   │   ├── users.py            # User endpoints
│   │   ├── orders.py           # Order endpoints
│   │   └── __init__.py
│   └── __init__.py
└── __init__.py
```

#### Repository File Naming

```
crud/
├── user.py                     # User CRUD
├── order.py                    # Order CRUD
├── base.py                     # Base CRUD
└── __init__.py                 # Package init
```

#### Test File Naming

```
tests/
├── unit/
│   ├── test_user_service.py
│   ├── test_order_service.py
│   └── __init__.py
├── integration/
│   ├── test_users_api.py
│   ├── test_orders_api.py
│   └── __init__.py
├── fixtures/
│   ├── user_fixture.py
│   ├── order_fixture.py
│   └── __init__.py
└── __init__.py
```

### Rust

#### File Naming Patterns

| File Type | Pattern | Example |
|-----------|---------|---------|
| Module | `{name}.rs` | `user_service.rs` |
| Test | `{name}_test.rs` or `{name}.rs` with `#[cfg(test)]` | `user_service_test.rs` |
| Configuration | `{name}_config.rs` | `database_config.rs` |
| Constant | `{name}_constant.rs` | `app_constant.rs` |
| Utility | `{name}_util.rs` | `validators_util.rs` |
| Handler | `{name}_handler.rs` | `user_handler.rs` |
| Middleware | `{name}_middleware.rs` | `auth_middleware.rs` |

#### Entity File Naming

```
models/
├── mod.rs                      # Module definition
├── user.rs                     # User model
├── order.rs                    # Order model
└── product.rs                  # Product model
```

#### Service File Naming

```
services/
├── mod.rs                      # Module definition
├── user_service.rs             # User service
├── order_service.rs            # Order service
└── payment_service.rs          # Payment service
```

#### Handler File Naming

```
handlers/
├── mod.rs                      # Module definition
├── user_handler.rs             # User handlers
├── order_handler.rs            # Order handlers
└── health_handler.rs           # Health check handler
```

#### Repository File Naming

```
repositories/
├── mod.rs                      # Module definition
├── user_repository.rs          # User repository
├── order_repository.rs         # Order repository
└── base_repository.rs          # Base repository
```

#### Test File Naming

```
tests/
├── integration/
│   ├── user_tests.rs
│   ├── order_tests.rs
│   └── mod.rs
└── fixtures/
    ├── user_fixture.rs
    └── order_fixture.rs
```

### Kotlin

#### File Naming Patterns

| File Type | Pattern | Example |
|-----------|---------|---------|
| Class | `{ClassName}.kt` | `UserService.kt` |
| Test | `{ClassName}Test.kt` | `UserServiceTest.kt` |
| Configuration | `{Name}Config.kt` | `DatabaseConfig.kt` |
| Constant | `{Name}Constants.kt` | `AppConstants.kt` |
| Utility | `{Name}Utils.kt` | `ValidatorUtils.kt` |
| Extension | `{Name}Extensions.kt` | `StringExtensions.kt` |
| Sealed Class | `{Name}.kt` | `Result.kt` |

#### Entity File Naming

```
entity/
├── User.kt                     # User entity
├── Order.kt                    # Order entity
└── Product.kt                  # Product entity
```

#### Service File Naming

```
service/
├── UserService.kt              # User service
├── OrderService.kt             # Order service
└── PaymentService.kt           # Payment service
```

#### Controller File Naming

```
controller/
├── UserController.kt           # User controller
├── OrderController.kt          # Order controller
└── HealthController.kt         # Health check controller
```

#### Repository File Naming

```
repository/
├── UserRepository.kt           # User repository
├── OrderRepository.kt          # Order repository
└── BaseRepository.kt           # Base repository
```

#### Test File Naming

```
test/
├── unit/
│   ├── UserServiceTest.kt
│   ├── OrderServiceTest.kt
│   └── UserRepositoryTest.kt
├── integration/
│   ├── UserControllerTest.kt
│   └── OrderControllerTest.kt
└── fixture/
    ├── UserFixture.kt
    └── OrderFixture.kt
```

### Go

#### File Naming Patterns

| File Type | Pattern | Example |
|-----------|---------|---------|
| Package | `{name}.go` | `user.go` |
| Test | `{name}_test.go` | `user_test.go` |
| Configuration | `{name}.go` | `config.go` |
| Constant | `{name}.go` | `constant.go` |
| Utility | `{name}.go` | `validator.go` |
| Handler | `{name}.go` | `user_handler.go` |
| Middleware | `{name}.go` | `auth_middleware.go` |

#### Entity File Naming

```
model/
├── user.go                     # User model
├── order.go                    # Order model
└── product.go                  # Product model
```

#### Service File Naming

```
service/
├── user.go                     # User service
├── order.go                    # Order service
└── payment.go                  # Payment service
```

#### Handler File Naming

```
handler/
├── user.go                     # User handlers
├── order.go                    # Order handlers
└── health.go                   # Health check handler
```

#### Repository File Naming

```
repository/
├── user.go                     # User repository
├── order.go                    # Order repository
└── base.go                     # Base repository
```

#### Test File Naming

```
test/
├── unit/
│   ├── user_test.go
│   ├── order_test.go
│   └── service_test.go
├── integration/
│   ├── handler_test.go
│   └── db_test.go
└── fixture/
    ├── user.go
    └── order.go
```

## Special File Naming

### Configuration Files

| File Type | Pattern | Example |
|-----------|---------|---------|
| Environment | `.env.{environment}` | `.env.development`, `.env.production` |
| Example | `.env.example` | `.env.example` |
| Docker | `docker-compose.{env}.yml` | `docker-compose.dev.yml` |
| Build | `build.{lang}.{ext}` | `build.gradle.kts`, `Cargo.toml` |

### Database Files

| File Type | Pattern | Example |
|-----------|---------|---------|
| Migration | `{version}_{description}.sql` | `001_create_users_table.sql` |
| Seed | `seed_{name}.sql` | `seed_users.sql` |
| Schema | `schema.sql` | `schema.sql` |

### Documentation Files

| File Type | Pattern | Example |
|-----------|---------|---------|
| README | `README.md` | `README.md` |
| Changelog | `CHANGELOG.md` | `CHANGELOG.md` |
| Contributing | `CONTRIBUTING.md` | `CONTRIBUTING.md` |
| License | `LICENSE` | `LICENSE` |
| Architecture | `ARCHITECTURE.md` | `ARCHITECTURE.md` |

### Index/Barrel Files

| Language | Pattern | Example |
|----------|---------|---------|
| TypeScript | `index.ts` | `index.ts` |
| Python | `__init__.py` | `__init__.py` |
| Rust | `mod.rs` | `mod.rs` |
| Go | `doc.go` | `doc.go` |

## Migration File Naming

### SQL Migrations

```
migrations/
├── 001_create_users_table.sql
├── 002_create_orders_table.sql
├── 003_add_status_to_orders.sql
└── 004_create_products_table.sql
```

### Versioned Migrations (Flyway/Liquibase)

```
migrations/
├── V1__create_users_table.sql
├── V2__create_orders_table.sql
├── V3__add_status_to_orders.sql
└── V4__create_products_table.sql
```

### Timestamped Migrations (Rails/Alembic)

```
migrations/
├── 20240101120000_create_users_table.sql
├── 20240101120100_create_orders_table.sql
├── 20240101120200_add_status_to_orders.sql
└── 20240101120300_create_products_table.sql
```

## Test File Naming

### Unit Tests

```
tests/unit/
├── user_service_test.ts        # Service tests
├── user_repository_test.ts     # Repository tests
└── validators_test.ts          # Utility tests
```

### Integration Tests

```
tests/integration/
├── user_api_test.ts            # API endpoint tests
├── order_api_test.ts           # API endpoint tests
└── db_test.ts                  # Database tests
```

### E2E Tests

```
tests/e2e/
├── user_workflow_test.ts       # Complete workflows
├── order_workflow_test.ts      # Complete workflows
└── auth_flow_test.ts           # Authentication flows
```

## Naming Anti-Patterns

❌ **Avoid:**

- `UserServiceImpl.ts` - Use `user.service.ts` instead
- `IUserRepository.ts` - Use `user.repository.ts` instead
- `user_service_v2.ts` - Use version control instead
- `temp.ts`, `test.ts`, `tmp.ts` - Use descriptive names
- `UserServiceForOrderProcessing.ts` - Too long, split into modules
- `u_s.ts` - Avoid abbreviations
- `USER_SERVICE.ts` - Use lowercase for most files
- `user service.ts` - Avoid spaces

✅ **Prefer:**

- `user.service.ts` - Clear, concise, follows convention
- `user.repository.ts` - Descriptive, follows pattern
- `user.service.ts` - Version control handles versions
- `user-validation.util.ts` - Descriptive name
- `user.service.ts` + `order.service.ts` - Separate concerns
- `user-service.ts` - Full words, searchable
- `user.service.ts` - Lowercase convention
- `user.service.ts` - No spaces

## Consistency Checklist

When creating new files, verify:

- [ ] Name follows language-specific convention
- [ ] Name clearly indicates file purpose
- [ ] Name is searchable and predictable
- [ ] Name uses appropriate case (lowercase, PascalCase, etc.)
- [ ] Name uses hyphens or underscores appropriately
- [ ] Name is not too long (< 50 characters)
- [ ] Name matches similar files in the project
- [ ] File is in the correct directory
- [ ] File has appropriate suffix (`.service.ts`, `_test.py`, etc.)

## References

- [Google TypeScript Style Guide](https://google.github.io/styleguide/tsguide.html)
- [PEP 8 - Python Style Guide](https://www.python.org/dev/peps/pep-0008/)
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- [Kotlin Coding Conventions](https://kotlinlang.org/docs/coding-conventions.html)
- [Go Code Review Comments](https://github.com/golang/go/wiki/CodeReviewComments)
