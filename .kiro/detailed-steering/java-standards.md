# Java Standards

**Purpose**: Java-specific development standards, tooling, and best practices for workspace projects.

## Core Principles

Use Java 17+ features (records, sealed classes, pattern matching). Prefer immutable objects and final fields. Use framework DI capabilities. Use specific exception types. Write self-documenting code.

## Commands

| Task | Maven | Gradle |
|------|-------|--------|
| **Build** | `mvn clean compile` | `./gradlew clean build` |
| **Test** | `mvn test` | `./gradlew test` |
| **Run** | `mvn spring-boot:run` | `./gradlew bootRun` |
| **Quality** | `mvn checkstyle:check spotbugs:check jacoco:report` | `./gradlew checkstyleMain spotbugsMain jacocoTestReport` |

## Standards

| Category | Convention | Example |
|----------|-----------|---------|
| **Classes/Interfaces** | `PascalCase` | `UserService`, `Configurable` |
| **Methods/Variables** | `camelCase` | `loadConfig()`, `configPath` |
| **Constants** | `SCREAMING_SNAKE_CASE` | `MAX_RETRIES` |
| **Packages** | `lowercase.with.dots` | `com.example.service` |

## Patterns

**Records for Data Classes**:

```java
public record User(String id, String name, String email, LocalDateTime createdAt) {
    public User {
        Objects.requireNonNull(id, "ID cannot be null");
        if (email == null || !email.contains("@")) {
            throw new IllegalArgumentException("Invalid email");
        }
    }
}
```

**Sealed Classes for Controlled Inheritance**:

```java
public sealed class Result<T> permits Success, Failure {
    public static final class Success<T> extends Result<T> {
        private final T value;
        public Success(T value) { this.value = value; }
        public T getValue() { return value; }
    }
}
```

**Specific Exception Types**:

```java
public class UserNotFoundException extends RuntimeException {
    public UserNotFoundException(String userId) {
        super("User not found: " + userId);
    }
}
```

**Spring Boot Constructor Injection**:

```java
@Service
public class UserService {
    private final UserRepository userRepository;
    
    public UserService(UserRepository userRepository) {
        this.userRepository = userRepository;
    }
}
```

## Testing

**Framework**: JUnit 5 + Mockito + TestContainers + AssertJ

**Structure**:

```java
@ExtendWith(MockitoExtension.class)
class UserServiceTest {
    @Mock private UserRepository userRepository;
    @InjectMocks private UserService userService;
    
    @Test
    @DisplayName("Should create user with valid data")
    void shouldCreateUserWithValidData() {
        // Given, When, Then pattern
    }
}
```

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "java", "spring", "spring boot", "maven", "gradle", "junit", "enterprise", "microservice", "JVM"

**Java Enforcement**:

- Enforce Java 17+ features and patterns
- Recommend immutable objects and final fields
- Use `getDiagnostics` for Java compiler errors
- Validate dependency injection patterns

## Conditional Loading

**Always Load When**: Working with Java projects, Spring Boot applications, enterprise Java systems, microservices

**Load When Needed** (trigger keywords in parentheses):

- **Project Setup** (new project, spring boot, maven, gradle): ../../learning/boilerplates/java-*+ ../../learning/best-practices/project-structures/java-*
- **Quality Assurance** (testing, coverage, quality): [quality-standards.md](./quality-standards.md) + ../../learning/checklists/java-*
- **Security Implementation** (security, auth, validation): [security-compliance.md](./security-compliance.md) + ../../learning/best-practices/security/
- **Architecture Design** (architecture, microservices, enterprise): [architecture-standards.md](./architecture-standards.md) + ../../learning/best-practices/java/

## See Also

**Language Resources**: [Java Style Guide](../../learning/style-guides/java.md) | [Java Knowledge Base](../../learning/knowledge-base/java/) | [Java Boilerplates](../../learning/boilerplates/java-*)

**Best Practices**: [Java Patterns](../../learning/best-practices/java/) | [Spring Boot Patterns](../../learning/best-practices/java/spring-boot-patterns.md) | [Enterprise Patterns](../../learning/best-practices/java/enterprise-patterns.md)

**Checklists**: [Java Code Review](../../learning/checklists/java-code-review.md) | [Spring Boot Deployment](../../learning/checklists/java-deployment.md)

**Related Standards**: [Language Steering](./language-steering.md) | [Quality Standards](./quality-standards.md) | [Security Compliance](./security-compliance.md) | [Architecture Standards](./architecture-standards.md)
