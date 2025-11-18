# Kotlin/Spring Boot Project Structure

## Overview

Standard folder structure for Kotlin projects using the Spring Boot framework.

## Directory Layout

```
project-root/
├── src/
│   ├── main/
│   │   ├── kotlin/
│   │   │   └── com/
│   │   │       └── example/
│   │   │           └── app/
│   │   │               ├── Application.kt        # Application entry point
│   │   │               ├── config/
│   │   │               │   ├── AppConfig.kt      # Application configuration
│   │   │               │   ├── DatabaseConfig.kt # Database configuration
│   │   │               │   └── SecurityConfig.kt # Security configuration
│   │   │               ├── controller/
│   │   │               │   ├── HealthController.kt
│   │   │               │   ├── UserController.kt
│   │   │               │   └── OrderController.kt
│   │   │               ├── service/
│   │   │               │   ├── UserService.kt
│   │   │               │   └── OrderService.kt
│   │   │               ├── repository/
│   │   │               │   ├── UserRepository.kt
│   │   │               │   └── OrderRepository.kt
│   │   │               ├── entity/
│   │   │               │   ├── User.kt
│   │   │               │   └── Order.kt
│   │   │               ├── dto/
│   │   │               │   ├── UserDto.kt
│   │   │               │   ├── CreateUserRequest.kt
│   │   │               │   ├── UpdateUserRequest.kt
│   │   │               │   ├── OrderDto.kt
│   │   │               │   ├── CreateOrderRequest.kt
│   │   │               │   └── UpdateOrderRequest.kt
│   │   │               ├── exception/
│   │   │               │   ├── AppException.kt
│   │   │               │   ├── NotFoundException.kt
│   │   │               │   └── ValidationException.kt
│   │   │               ├── util/
│   │   │               │   ├── Validators.kt
│   │   │               │   ├── Formatters.kt
│   │   │               │   └── Helpers.kt
│   │   │               ├── security/
│   │   │               │   ├── JwtTokenProvider.kt
│   │   │               │   ├── JwtAuthenticationFilter.kt
│   │   │               │   └── SecurityUtils.kt
│   │   │               └── constant/
│   │   │                   ├── AppConstants.kt
│   │   │                   └── ErrorConstants.kt
│   │   └── resources/
│   │       ├── application.yml          # Application configuration
│   │       ├── application-dev.yml      # Development configuration
│   │       ├── application-prod.yml     # Production configuration
│   │       ├── db/
│   │       │   └── migration/
│   │       │       ├── V1__create_users_table.sql
│   │       │       └── V2__create_orders_table.sql
│   │       └── logback-spring.xml       # Logging configuration
│   └── test/
│       ├── kotlin/
│       │   └── com/
│       │       └── example/
│       │           └── app/
│       │               ├── controller/
│       │               │   ├── UserControllerTest.kt
│       │               │   └── OrderControllerTest.kt
│       │               ├── service/
│       │               │   ├── UserServiceTest.kt
│       │               │   └── OrderServiceTest.kt
│       │               ├── repository/
│       │               │   ├── UserRepositoryTest.kt
│       │               │   └── OrderRepositoryTest.kt
│       │               └── fixture/
│       │                   ├── UserFixture.kt
│       │                   └── OrderFixture.kt
│       └── resources/
│           ├── application-test.yml
│           └── test-data.sql
├── gradle/
│   └── wrapper/
│       ├── gradle-wrapper.jar
│       └── gradle-wrapper.properties
├── .gradle/                    # Gradle cache (gitignored)
├── build/                      # Build output (gitignored)
├── .env.example                # Environment variables template
├── .env                        # Environment variables (gitignored)
├── .gitignore                  # Git ignore rules
├── build.gradle.kts            # Gradle build configuration
├── settings.gradle.kts         # Gradle settings
├── gradle.properties           # Gradle properties
├── README.md                   # Project documentation
├── CHANGELOG.md                # Change log
└── docker/
    ├── Dockerfile              # Docker image definition
    └── docker-compose.yml      # Docker compose configuration
```

## Module Organization

### `Application.kt`

- Application entry point
- Spring Boot application class
- Main method

### `config/`

- Spring configuration classes
- Bean definitions
- Application settings

### `controller/`

- REST controllers
- HTTP request handling
- Request/response mapping

### `service/`

- Business logic layer
- Service classes for domain operations
- Transaction management

### `repository/`

- Data access layer
- Spring Data JPA repositories
- Custom query methods

### `entity/`

- JPA entity classes
- Database table mappings
- Entity relationships

### `dto/`

- Data transfer objects
- Request/response models
- Separate DTOs for Create, Update, Read operations

### `exception/`

- Custom exception classes
- Exception handling

### `util/`

- Utility functions
- Validators and formatters
- Helper functions

### `security/`

- Security-related classes
- JWT token handling
- Authentication filters

### `constant/`

- Application constants
- Error codes and messages

### `resources/`

- Application configuration files
- Database migrations
- Logging configuration

### `test/`

- Unit tests
- Integration tests
- Test fixtures

## Naming Conventions

- **Files**: `PascalCase` matching class name (e.g., `UserService.kt`)
- **Classes**: `PascalCase` (e.g., `UserService`, `CreateUserRequest`)
- **Functions**: `camelCase` (e.g., `createUser()`)
- **Constants**: `SCREAMING_SNAKE_CASE` (e.g., `MAX_USERS`)
- **Packages**: `lowercase` with dots (e.g., `com.example.app.service`)
- **Variables**: `camelCase` (e.g., `userName`)

## Key Principles

1. **Layered Architecture**: Clear separation between controller, service, and repository layers
2. **Spring Boot Conventions**: Follow Spring Boot best practices
3. **Dependency Injection**: Spring's DI container for loose coupling
4. **Testability**: Easy to test each layer independently
5. **Scalability**: Structure supports growing applications
6. **Type Safety**: Leverage Kotlin's type system

## Dependencies

Typical build.gradle.kts dependencies:

- `spring-boot-starter-web`: Web framework
- `spring-boot-starter-data-jpa`: JPA support
- `spring-boot-starter-security`: Security
- `spring-boot-starter-validation`: Validation
- `org.postgresql:postgresql`: PostgreSQL driver
- `org.flywaydb:flyway-core`: Database migrations
- `io.jsonwebtoken:jjwt`: JWT handling
- `org.springframework.security:spring-security-jwt`: JWT support
- `junit-jupiter`: Testing framework
- `mockk`: Mocking library

## Testing

- Unit tests in `src/test/kotlin/`
- Integration tests in `src/test/kotlin/`
- Use JUnit 5 as test framework
- Use MockK for mocking
- Use Spring Boot Test for integration tests
