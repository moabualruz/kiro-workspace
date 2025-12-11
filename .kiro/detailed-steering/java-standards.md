# Java Standards

**Purpose**: Java-specific development standards, tooling, and best practices for workspace projects.

---

## Core Principles

1. **Modern Java Features**: Use Java 17+ features (records, sealed classes, pattern matching, text blocks)
2. **Immutability First**: Prefer immutable objects and final fields where possible
3. **Dependency Injection**: Use framework DI capabilities (Spring, Micronaut, Quarkus)
4. **Explicit Error Handling**: Use specific exception types, avoid generic exceptions
5. **Clean Code**: Write self-documenting code with clear naming and structure

---

## Development Commands

### Maven Projects
```bash
# Build and test
mvn clean compile            # Clean and compile
mvn test                    # Run tests
mvn package                 # Create JAR/WAR
mvn spring-boot:run         # Run Spring Boot application

# Code quality
mvn checkstyle:check        # Check code style
mvn spotbugs:check          # Static analysis
mvn jacoco:report           # Generate coverage report
```

### Gradle Projects
```bash
# Build and test
./gradlew clean build       # Clean and build
./gradlew test             # Run tests
./gradlew bootRun          # Run Spring Boot application

# Code quality
./gradlew checkstyleMain   # Check code style
./gradlew spotbugsMain     # Static analysis
./gradlew jacocoTestReport # Generate coverage report
```

## Code Quality Standards

### Naming Conventions
- **Classes/Interfaces**: `PascalCase`
- **Methods/Variables**: `camelCase`
- **Constants**: `SCREAMING_SNAKE_CASE`
- **Packages**: `lowercase.with.dots`

### Modern Java Features
```java
// Use records for data classes
public record User(String id, String name, String email, LocalDateTime createdAt) {
    // Compact constructor for validation
    public User {
        Objects.requireNonNull(id, "ID cannot be null");
        Objects.requireNonNull(name, "Name cannot be null");
        if (email == null || !email.contains("@")) {
            throw new IllegalArgumentException("Invalid email");
        }
    }
}

// Use sealed classes for controlled inheritance
public sealed class Result<T> permits Success, Failure {
    public static final class Success<T> extends Result<T> {
        private final T value;
        public Success(T value) { this.value = value; }
        public T getValue() { return value; }
    }
    
    public static final class Failure<T> extends Result<T> {
        private final String error;
        public Failure(String error) { this.error = error; }
        public String getError() { return error; }
    }
}

// Use pattern matching (Java 17+)
public String processResult(Result<String> result) {
    return switch (result) {
        case Success<String> success -> "Success: " + success.getValue();
        case Failure<String> failure -> "Error: " + failure.getError();
    };
}
```

### Error Handling
```java
// Use specific exception types
public class UserNotFoundException extends RuntimeException {
    public UserNotFoundException(String userId) {
        super("User not found: " + userId);
    }
}

// Use Optional for nullable values
public Optional<User> findUserById(String id) {
    return userRepository.findById(id);
}

// Handle exceptions appropriately
public User createUser(CreateUserRequest request) {
    try {
        validateRequest(request);
        return userRepository.save(new User(request));
    } catch (ValidationException e) {
        throw new BadRequestException("Invalid user data", e);
    } catch (DataAccessException e) {
        throw new ServiceException("Failed to create user", e);
    }
}
```

## Testing Standards

### Testing Framework
- **JUnit 5**: Primary testing framework
- **Mockito**: For mocking dependencies
- **TestContainers**: For integration testing with real databases
- **AssertJ**: For fluent assertions

### Test Structure
```java
@ExtendWith(MockitoExtension.class)
class UserServiceTest {
    
    @Mock
    private UserRepository userRepository;
    
    @InjectMocks
    private UserService userService;
    
    @Test
    @DisplayName("Should create user with valid data")
    void shouldCreateUserWithValidData() {
        // Given
        var request = new CreateUserRequest("John", "john@example.com");
        var expectedUser = new User("1", "John", "john@example.com", LocalDateTime.now());
        when(userRepository.save(any(User.class))).thenReturn(expectedUser);
        
        // When
        var result = userService.createUser(request);
        
        // Then
        assertThat(result)
            .isNotNull()
            .extracting(User::name, User::email)
            .containsExactly("John", "john@example.com");
        
        verify(userRepository).save(any(User.class));
    }
}
```

## Framework-Specific Standards

### Spring Boot
```java
// Use constructor injection
@Service
public class UserService {
    private final UserRepository userRepository;
    private final EmailService emailService;
    
    public UserService(UserRepository userRepository, EmailService emailService) {
        this.userRepository = userRepository;
        this.emailService = emailService;
    }
}

// Use proper REST controller structure
@RestController
@RequestMapping("/api/users")
@Validated
public class UserController {
    
    private final UserService userService;
    
    public UserController(UserService userService) {
        this.userService = userService;
    }
    
    @PostMapping
    public ResponseEntity<UserResponse> createUser(@Valid @RequestBody CreateUserRequest request) {
        var user = userService.createUser(request);
        var response = UserResponse.from(user);
        return ResponseEntity.status(HttpStatus.CREATED).body(response);
    }
}

// Use configuration properties
@ConfigurationProperties(prefix = "app")
public record AppProperties(
    String name,
    String version,
    Database database
) {
    public record Database(String url, int maxConnections) {}
}
```

## See Also

- **[Java Style Guide](../style-guides/java.md)** - Comprehensive Java coding standards
- **[Java Knowledge Base](../knowledge-base/java/)** - Java technical documentation
- **[Java Boilerplates](../boilerplates/java-*)** - Java project templates
- **[Language Steering](./language-steering.md)** - General language guidance
- **[Quality Standards](./quality-standards.md)** - General quality standards
- **[Security and Compliance](./security-compliance.md)** - Security practices

---

*For general technology standards, see [Technology Standards](../steering/tech.md)*