# Java Style Guide

## Overview

This style guide provides comprehensive coding standards for Java development, covering Spring Boot, Quarkus, and Micronaut frameworks. It follows Java conventions and modern best practices for Java 17+ (2024-2025).

## Philosophy

- **Clarity**: Write clear, self-documenting code
- **Consistency**: Follow established Java conventions
- **Modern Java**: Use Java 17+ features (records, sealed classes, pattern matching)
- **Immutability**: Prefer immutable objects where possible
- **Dependency Injection**: Use framework DI capabilities

## Naming Conventions

### General Rules

- Use **camelCase** for variables, methods, and parameters
- Use **PascalCase** for classes, interfaces, and enums
- Use **SCREAMING_SNAKE_CASE** for constants
- Use **lowercase** for package names
- Avoid abbreviations unless widely understood

### Examples

```java
// ✅ Good
public class UserRepository {
    private static final int MAX_RETRY_ATTEMPTS = 3;
    private final Database database;

    public User findById(UserId id) {
        // implementation
    }
}

// ❌ Bad
public class user_repository {
    private static final int maxRetryAttempts = 3;

    public User FindById(UserId id) {
        // implementation
    }
}
```

## Modern Java Features

### Records (Java 14+)

```java
// ✅ Good - use records for DTOs
public record CreateUserRequest(
    String email,
    String name,
    int age
) {
    // Compact constructor for validation
    public CreateUserRequest {
        if (email == null || email.isBlank()) {
            throw new IllegalArgumentException("Email cannot be blank");
        }
    }
}

public record UserResponse(
    String id,
    String email,
    String name
) {
    public static UserResponse from(User user) {
        return new UserResponse(
            user.getId().toString(),
            user.getEmail(),
            user.getName()
        );
    }
}
```

### Sealed Classes (Java 17+)

```java
// ✅ Good - sealed classes for type hierarchies
public sealed interface Result<T> permits Success, Failure {
    record Success<T>(T value) implements Result<T> {}
    record Failure(Exception error) implements Result<Nothing> {}
}

// Usage
public Result<User> findUser(UserId id) {
    try {
        User user = repository.findById(id);
        return new Result.Success<>(user);
    } catch (Exception e) {
        return new Result.Failure(e);
    }
}
```

### Pattern Matching (Java 17+)

```java
// ✅ Good - pattern matching for instanceof
public String processShape(Shape shape) {
    if (shape instanceof Circle c) {
        return "Circle with radius: " + c.radius();
    } else if (shape instanceof Rectangle r) {
        return "Rectangle: " + r.width() + "x" + r.height();
    }
    return "Unknown shape";
}

// ✅ Good - switch expressions
public double calculateArea(Shape shape) {
    return switch (shape) {
        case Circle c -> Math.PI * c.radius() * c.radius();
        case Rectangle r -> r.width() * r.height();
        case Triangle t -> 0.5 * t.base() * t.height();
    };
}
```

### Text Blocks (Java 15+)

```java
// ✅ Good - text blocks for multi-line strings
String json = """
    {
        "email": "%s",
        "name": "%s"
    }
    """.formatted(email, name);

String sql = """
    SELECT u.id, u.email, u.name
    FROM users u
    WHERE u.id = ?
    """;
```

## Spring Boot Specific Patterns

### Dependency Injection

```java
// ✅ Good - constructor injection
@Service
public class UserService {
    private final UserRepository userRepository;
    private final EmailService emailService;

    public UserService(
        UserRepository userRepository,
        EmailService emailService
    ) {
        this.userRepository = userRepository;
        this.emailService = emailService;
    }

    public User createUser(CreateUserRequest request) {
        User user = new User(request.email(), request.name());
        userRepository.save(user);
        emailService.sendWelcomeEmail(user);
        return user;
    }
}

// ❌ Bad - field injection
@Service
public class UserService {
    @Autowired
    private UserRepository userRepository;
}
```

### REST Controllers

```java
// ✅ Good - REST controller
@RestController
@RequestMapping("/api/users")
public class UserController {
    private final UserService userService;

    public UserController(UserService userService) {
        this.userService = userService;
    }

    @GetMapping("/{id}")
    public ResponseEntity<UserResponse> getUser(@PathVariable String id) {
        return userService.findById(new UserId(id))
            .map(user -> ResponseEntity.ok(UserResponse.from(user)))
            .orElse(ResponseEntity.notFound().build());
    }

    @PostMapping
    public ResponseEntity<UserResponse> createUser(
        @Valid @RequestBody CreateUserRequest request
    ) {
        User user = userService.createUser(request);
        return ResponseEntity
            .created(URI.create("/api/users/" + user.getId()))
            .body(UserResponse.from(user));
    }
}
```

### Exception Handling

```java
// ✅ Good - global exception handler
@RestControllerAdvice
public class GlobalExceptionHandler {

    @ExceptionHandler(UserNotFoundException.class)
    public ResponseEntity<ErrorResponse> handleUserNotFound(
        UserNotFoundException ex
    ) {
        return ResponseEntity
            .status(HttpStatus.NOT_FOUND)
            .body(new ErrorResponse(
                "USER_NOT_FOUND",
                ex.getMessage()
            ));
    }

    @ExceptionHandler(ValidationException.class)
    public ResponseEntity<ErrorResponse> handleValidation(
        ValidationException ex
    ) {
        return ResponseEntity
            .badRequest()
            .body(new ErrorResponse(
                "VALIDATION_ERROR",
                ex.getMessage()
            ));
    }
}
```

### Configuration Properties

```java
// ✅ Good - configuration properties
@ConfigurationProperties(prefix = "app")
public record AppProperties(
    String name,
    String version,
    DatabaseProperties database
) {
    public record DatabaseProperties(
        String host,
        int port,
        String name
    ) {}
}
```

## Quarkus Specific Patterns

### REST Resources

```java
// ✅ Good - Quarkus REST resource
@Path("/api/users")
@Produces(MediaType.APPLICATION_JSON)
@Consumes(MediaType.APPLICATION_JSON)
public class UserResource {
    private final UserService userService;

    public UserResource(UserService userService) {
        this.userService = userService;
    }

    @GET
    @Path("/{id}")
    public Response getUser(@PathParam("id") String id) {
        return userService.findById(new UserId(id))
            .map(user -> Response.ok(UserResponse.from(user)).build())
            .orElse(Response.status(Response.Status.NOT_FOUND).build());
    }

    @POST
    public Response createUser(@Valid CreateUserRequest request) {
        User user = userService.createUser(request);
        return Response
            .created(URI.create("/api/users/" + user.getId()))
            .entity(UserResponse.from(user))
            .build();
    }
}
```

## Micronaut Specific Patterns

### Controllers

```java
// ✅ Good - Micronaut controller
@Controller("/api/users")
public class UserController {
    private final UserService userService;

    public UserController(UserService userService) {
        this.userService = userService;
    }

    @Get("/{id}")
    public HttpResponse<UserResponse> getUser(@PathVariable String id) {
        return userService.findById(new UserId(id))
            .map(user -> HttpResponse.ok(UserResponse.from(user)))
            .orElse(HttpResponse.notFound());
    }

    @Post
    public HttpResponse<UserResponse> createUser(
        @Valid @Body CreateUserRequest request
    ) {
        User user = userService.createUser(request);
        return HttpResponse
            .created(UserResponse.from(user))
            .header("Location", "/api/users/" + user.getId());
    }
}
```

## Error Handling

### Optional

```java
// ✅ Good - use Optional for nullable returns
public Optional<User> findById(UserId id) {
    return repository.findById(id);
}

// Usage
User user = findById(id)
    .orElseThrow(() -> new UserNotFoundException(id));

// ✅ Good - Optional chaining
String email = findById(id)
    .map(User::getEmail)
    .orElse("unknown@example.com");
```

### Try-with-resources

```java
// ✅ Good - try-with-resources
public List<User> loadUsersFromFile(Path path) throws IOException {
    try (BufferedReader reader = Files.newBufferedReader(path)) {
        return reader.lines()
            .map(this::parseUser)
            .collect(Collectors.toList());
    }
}
```

## Streams and Functional Programming

### Stream Operations

```java
// ✅ Good - use streams for collections
List<String> activeUserEmails = users.stream()
    .filter(User::isActive)
    .map(User::getEmail)
    .collect(Collectors.toList());

// ✅ Good - parallel streams for large collections
long count = largeList.parallelStream()
    .filter(this::isValid)
    .count();

// ✅ Good - collectors
Map<String, User> usersByEmail = users.stream()
    .collect(Collectors.toMap(User::getEmail, Function.identity()));
```

## Testing with JUnit 5

### Test Structure

```java
// ✅ Good - JUnit 5 tests
@ExtendWith(MockitoExtension.class)
class UserServiceTest {
    @Mock
    private UserRepository userRepository;

    @Mock
    private EmailService emailService;

    @InjectMocks
    private UserService userService;

    @Test
    @DisplayName("Should create user when valid data provided")
    void shouldCreateUserWhenValidDataProvided() {
        // Arrange
        CreateUserRequest request = new CreateUserRequest(
            "user@example.com",
            "John Doe",
            30
        );
        when(userRepository.save(any(User.class)))
            .thenAnswer(invocation -> invocation.getArgument(0));

        // Act
        User user = userService.createUser(request);

        // Assert
        assertThat(user.getEmail()).isEqualTo(request.email());
        verify(userRepository).save(any(User.class));
        verify(emailService).sendWelcomeEmail(user);
    }

    @Test
    @DisplayName("Should throw exception when email is invalid")
    void shouldThrowExceptionWhenEmailIsInvalid() {
        // Arrange
        CreateUserRequest request = new CreateUserRequest(
            "invalid-email",
            "John Doe",
            30
        );

        // Act & Assert
        assertThrows(ValidationException.class, () -> {
            userService.createUser(request);
        });
    }
}
```

### Parameterized Tests

```java
// ✅ Good - parameterized tests
@ParameterizedTest
@ValueSource(strings = {"", "invalid", "@example.com", "user@"})
@DisplayName("Should reject invalid emails")
void shouldRejectInvalidEmails(String email) {
    assertThrows(ValidationException.class, () -> {
        validator.validateEmail(email);
    });
}

@ParameterizedTest
@CsvSource({
    "user@example.com, true",
    "invalid-email, false",
    "@example.com, false"
})
void shouldValidateEmail(String email, boolean expected) {
    boolean result = validator.isValidEmail(email);
    assertEquals(expected, result);
}
```

## Documentation

### Javadoc

```java
/**
 * Represents a user in the system.
 *
 * @author John Doe
 * @since 1.0
 */
public class User {
    /**
     * Creates a new user with the given email and name.
     *
     * @param email the user's email address
     * @param name the user's full name
     * @return the created user
     * @throws ValidationException if the email format is invalid
     * @throws DuplicateEmailException if the email already exists
     */
    public static User create(String email, String name) {
        // implementation
    }
}
```

## Formatting

### Checkstyle Configuration

```xml
<!-- checkstyle.xml -->
<module name="Checker">
    <module name="LineLength">
        <property name="max" value="120"/>
    </module>
    <module name="TreeWalker">
        <module name="Indentation">
            <property name="basicOffset" value="4"/>
        </module>
        <module name="NeedBraces"/>
        <module name="LeftCurly"/>
        <module name="RightCurly"/>
    </module>
</module>
```

## Summary

- Use modern Java 17+ features (records, sealed classes, pattern matching)
- Follow constructor injection for dependencies
- Use Optional for nullable returns
- Leverage streams for collection operations
- Write comprehensive tests with JUnit 5
- Document public APIs with Javadoc
- Follow framework-specific patterns (Spring Boot, Quarkus, Micronaut)

