# TypeScript/NestJS Project Structure

## Overview

Standard folder structure for TypeScript projects using the NestJS framework.

## Directory Layout

```
project-root/
├── src/
│   ├── main.ts                 # Application entry point
│   ├── app.module.ts           # Root application module
│   ├── app.controller.ts       # Root controller
│   ├── app.service.ts          # Root service
│   ├── config/
│   │   ├── app.config.ts       # Application configuration
│   │   ├── database.config.ts  # Database configuration
│   │   └── env.validation.ts   # Environment validation
│   ├── common/
│   │   ├── decorators/         # Custom decorators
│   │   │   ├── index.ts
│   │   │   ├── is-public.decorator.ts
│   │   │   └── roles.decorator.ts
│   │   ├── filters/            # Exception filters
│   │   │   ├── index.ts
│   │   │   └── http-exception.filter.ts
│   │   ├── guards/             # Route guards
│   │   │   ├── index.ts
│   │   │   ├── jwt.guard.ts
│   │   │   └── roles.guard.ts
│   │   ├── interceptors/       # Interceptors
│   │   │   ├── index.ts
│   │   │   ├── logging.interceptor.ts
│   │   │   └── transform.interceptor.ts
│   │   ├── middleware/         # Middleware
│   │   │   ├── index.ts
│   │   │   └── logger.middleware.ts
│   │   ├── pipes/              # Validation pipes
│   │   │   ├── index.ts
│   │   │   └── validation.pipe.ts
│   │   └── utils/              # Utility functions
│   │       ├── index.ts
│   │       ├── validators.ts
│   │       └── helpers.ts
│   ├── modules/
│   │   ├── users/
│   │   │   ├── users.module.ts
│   │   │   ├── users.controller.ts
│   │   │   ├── users.service.ts
│   │   │   ├── dto/
│   │   │   │   ├── create-user.dto.ts
│   │   │   │   ├── update-user.dto.ts
│   │   │   │   └── user.dto.ts
│   │   │   ├── entities/
│   │   │   │   └── user.entity.ts
│   │   │   ├── repositories/
│   │   │   │   └── user.repository.ts
│   │   │   └── __tests__/
│   │   │       ├── users.controller.spec.ts
│   │   │       ├── users.service.spec.ts
│   │   │       └── user.repository.spec.ts
│   │   ├── orders/
│   │   │   ├── orders.module.ts
│   │   │   ├── orders.controller.ts
│   │   │   ├── orders.service.ts
│   │   │   ├── dto/
│   │   │   │   ├── create-order.dto.ts
│   │   │   │   ├── update-order.dto.ts
│   │   │   │   └── order.dto.ts
│   │   │   ├── entities/
│   │   │   │   └── order.entity.ts
│   │   │   ├── repositories/
│   │   │   │   └── order.repository.ts
│   │   │   └── __tests__/
│   │   │       ├── orders.controller.spec.ts
│   │   │       ├── orders.service.spec.ts
│   │   │       └── order.repository.spec.ts
│   │   ├── auth/
│   │   │   ├── auth.module.ts
│   │   │   ├── auth.controller.ts
│   │   │   ├── auth.service.ts
│   │   │   ├── strategies/
│   │   │   │   ├── jwt.strategy.ts
│   │   │   │   └── local.strategy.ts
│   │   │   └── __tests__/
│   │   │       └── auth.service.spec.ts
│   │   └── database/
│   │       ├── database.module.ts
│   │       └── database.service.ts
│   ├── types/
│   │   ├── index.ts
│   │   ├── user.types.ts
│   │   └── order.types.ts
│   └── constants/
│       ├── index.ts
│       ├── app.constants.ts
│       └── error.constants.ts
├── test/
│   ├── app.e2e-spec.ts         # End-to-end tests
│   ├── jest-e2e.json           # E2E test configuration
│   └── fixtures/               # Test fixtures
│       ├── users.fixture.ts
│       └── orders.fixture.ts
├── dist/                       # Compiled output (gitignored)
├── node_modules/               # Dependencies (gitignored)
├── .env.example                # Environment variables template
├── .env                        # Environment variables (gitignored)
├── .gitignore                  # Git ignore rules
├── .eslintrc.js                # ESLint configuration
├── .prettierrc                 # Prettier configuration
├── tsconfig.json               # TypeScript configuration
├── tsconfig.build.json         # TypeScript build configuration
├── nest-cli.json               # NestJS CLI configuration
├── package.json                # Project manifest
├── package-lock.json           # Dependency lock file
├── README.md                   # Project documentation
├── CHANGELOG.md                # Change log
└── docker/
    ├── Dockerfile              # Docker image definition
    └── docker-compose.yml      # Docker compose configuration
```

## Module Organization

### `src/main.ts`

- Application bootstrap
- Initializes NestJS application
- Configures global middleware and pipes
- Starts the server

### `src/config/`

- Configuration management
- Environment variable loading and validation
- Configuration factories

### `src/common/`

- **decorators/**: Custom decorators for routes and parameters
- **filters/**: Exception filters for error handling
- **guards/**: Route guards for authentication/authorization
- **interceptors/**: Request/response interceptors
- **middleware/**: Express middleware
- **pipes/**: Validation and transformation pipes
- **utils/**: Shared utility functions

### `src/modules/`

- Feature modules organized by domain
- Each module contains:
  - Controller: HTTP request handling
  - Service: Business logic
  - DTO: Data transfer objects
  - Entity: Database entity
  - Repository: Data access layer
  - Tests: Unit and integration tests

### `src/types/`

- TypeScript type definitions
- Shared interfaces and types

### `src/constants/`

- Application constants
- Error codes and messages

### `test/`

- End-to-end tests
- Test fixtures and factories

## Naming Conventions

- **Files**: `kebab-case` with descriptive suffix (e.g., `user.service.ts`, `create-user.dto.ts`)
- **Classes**: `PascalCase` (e.g., `UserService`, `CreateUserDto`)
- **Functions**: `camelCase` (e.g., `createUser()`)
- **Constants**: `SCREAMING_SNAKE_CASE` (e.g., `MAX_USERS`)
- **Interfaces**: `PascalCase` with `I` prefix optional (e.g., `IUserRepository` or `UserRepository`)
- **Enums**: `PascalCase` (e.g., `UserRole`)

## Key Principles

1. **Modularity**: Feature-based module organization
2. **Separation of Concerns**: Clear layer separation (controller, service, repository)
3. **Dependency Injection**: NestJS DI container for loose coupling
4. **Testability**: Easy to mock and test each layer
5. **Scalability**: Structure supports growing applications
6. **Convention over Configuration**: Follow NestJS conventions

## Dependencies

Typical package.json dependencies:

- `@nestjs/core`: Core framework
- `@nestjs/common`: Common utilities
- `@nestjs/typeorm`: ORM integration
- `@nestjs/jwt`: JWT authentication
- `@nestjs/passport`: Passport integration
- `typeorm`: ORM
- `class-validator`: DTO validation
- `class-transformer`: DTO transformation
- `dotenv`: Environment variables
- `uuid`: ID generation

## Testing

- Unit tests co-located with source files (`.spec.ts`)
- E2E tests in `test/` directory
- Use Jest as test runner
- Mock services and repositories in tests
