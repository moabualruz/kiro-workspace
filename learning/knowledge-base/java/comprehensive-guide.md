# Java Comprehensive Guide

**Purpose**: Unified reference for all Java development in the workspace.

**Last Updated**: November 24, 2025

---

## Quick Navigation

- [Language Conventions](#language-conventions)
- [Type Safety](#type-safety)
- [Error Handling](#error-handling)
- [Streams and Functional Programming](#streams-and-functional-programming)
- [Testing](#testing)
- [Frameworks](#frameworks)
- [Code Quality](#code-quality)
- [Resources](#resources)

---

## Language Conventions

### Naming Conventions

**Variables and Methods**: `camelCase`
```java
String userName = "John";
public User createUser(String email) { }
```

**Classes and Interfaces**: `PascalCase`
```java
public class User { }
public interface UserRepository { }
public record UserDto(String email, String name) { }
```

**Constants**: `SCREAMING_SNAKE_CASE`
```java
public static final int MAX_RETRIES = 3;
public static final long DEFAULT_TIMEOUT_MS = 5000L;
```

**Files**: `PascalCase` (matching class name)
```
src/
├── User.java
├── UserService.java
└── Main.java
```

**Packages**: `lowercase` (reverse domain notation)
```
src/
├── com/example/domain/
├── com/example/application/
└── com/example/infrastructure/
```

---

## Type Safety

### Generics

```java
// ❌ Weak: Raw types
List users = new ArrayList();

// ✅ Strong: Generic types
List<User> users = new ArrayList<>();

// ✅ Strong: Bounded generics
public <T extends User> void process(T user) { }
```

### Records (Java 16+)

```java
// Immutable data class with auto-generated equals, hashCode, toString
public record User(
    String id,
    String email,
    String name,
    boolean isActive
) { }

// Usage
User user = new User("1", "user@example.com", "John", true);
```

---

## Error Handling

### Custom Exception Classes

```java
public class UserException extends Exception {
    private final String code;
    private final int statusCode;

    public UserException(String code, String message, int statusCode) {
        super(message);
        this.code = code;
        this.statusCode = statusCode;
    }

    public String getCode() {
        return code;
    }

    public int getStatusCode() {
        return statusCode;
    }
}

public class UserNotFoundException extends UserException {
    public UserNotFoundException(String userId) {
        super("USER_NOT_FOUND", "User " + userId + " not found", 404);
    }
}
```

### Error Handling Pattern

```java
// ❌ Weak: Swallowing exceptions
try {
    User user = getUser(id);
} catch (Exception e) {
    // Silently ignore
}

// ✅ Strong: Explicit error handling
try {
    User user = getUser(id);
} catch (UserNotFoundException e) {
    logger.error("User not found: {}", e.getCode());
    throw e;
} catch (Exception e) {
    logger.error("Unexpected error", e);
    throw new RuntimeException("Failed to get user", e);
}
```

---

## Streams and Functional Programming

### Stream API

```java
// Filter and map
List<String> emails = users.stream()
    .filter(user -> user.isActive())
    .map(User::getEmail)
    .collect(Collectors.toList());

// Reduce
int totalAge = users.stream()
    .mapToInt(User::getAge)
    .sum();

// Group by
Map<String, List<User>> usersByRole = users.stream()
    .collect(Collectors.groupingBy(User::getRole));
```

### Functional Interfaces

```java
@FunctionalInterface
public interface UserFilter {
    boolean test(User user);
}

public List<User> filterUsers(List<User> users, UserFilter filter) {
    return users.stream()
        .filter(filter::test)
        .collect(Collectors.toList());
}

// Usage
List<User> activeUsers = filterUsers(users, user -> user.isActive());
```

---

## Testing

### Unit Tests with JUnit 5

```java
@DisplayName("UserService Tests")
class UserServiceTest {
    private UserService userService;
    private UserRepository userRepository;

    @BeforeEach
    void setup() {
        userRepository = mock(UserRepository.class);
        userService = new UserService(userRepository);
    }

    @Test
    @DisplayName("should create user successfully")
    void testCreateUser() throws UserException {
        User user = new User("1", "user@example.com", "John", true);
        when(userRepository.save(any())).thenReturn(user);

        User result = userService.createUser("user@example.com", "John");

        assertNotNull(result);
        assertEquals("user@example.com", result.getEmail());
        verify(userRepository).save(any());
    }
}
```

### Integration Tests

```java
@SpringBootTest
@AutoConfigureMockMvc
class UserControllerIntegrationTest {
    @Autowired
    private MockMvc mockMvc;

    @Test
    void testCreateUser() throws Exception {
        mockMvc.perform(post("/users")
                .contentType(MediaType.APPLICATION_JSON)
                .content("{\"email\":\"user@example.com\",\"name\":\"John\"}"))
            .andExpect(status().isCreated())
            .andExpect(jsonPath("$.email").value("user@example.com"));
    }
}
```

---

## Frameworks

### Backend Frameworks

**Spring Boot** (Recommended for enterprise):
```java
@SpringBootApplication
public class Application {
    public static void main(String[] args) {
        SpringApplication.run(Application.class, args);
    }
}

@RestController
@RequestMapping("/api/v1/users")
public class UserController {
    @GetMapping("/{id}")
    public ResponseEntity<User> getUser(@PathVariable String id) {
        return ResponseEntity.ok(userService.getUser(id));
    }
}
```

**Quarkus** (Cloud-native):
```java
@Path("/users")
public class UserResource {
    @GET
    @Path("/{id}")
    public User getUser(@PathParam String id) {
        return userService.getUser(id);
    }
}
```

---

## Code Quality

### Checkstyle Configuration

```xml
<?xml version="1.0"?>
<!DOCTYPE module PUBLIC "-//Puppy Crawl//DTD Check Configuration 1.3//EN"
    "https://checkstyle.org/dtds/configuration_1_3.dtd">
<module name="Checker">
    <module name="LineLength">
        <property name="max" value="100"/>
    </module>
    <module name="TreeWalker">
        <module name="NamingConventions"/>
        <module name="UnusedImports"/>
    </module>
</module>
```

---

## Resources

### Steering Guidance
- [Language Steering Guide](../../.ai/control-sack/language-steering.md) - Java conventions

### Style Guide
- [Java Style Guide](../../style-guides/java.md)

### Boilerplates
- [Spring Boot Boilerplate](../../boilerplates/java-spring-boot/)

---

## Anti-Patterns to Avoid

### ❌ Null Pointer Exceptions
```java
// Bad
String email = user.getEmail().toLowerCase();

// Good
String email = Optional.ofNullable(user)
    .map(User::getEmail)
    .map(String::toLowerCase)
    .orElse("");
```

### ❌ Mutable Global State
```java
// Bad
public static User currentUser;

public static void setCurrentUser(User user) {
    currentUser = user;
}

// Good
public User getCurrentUser() {
    return user;
}
```

### ❌ Catching Generic Exception
```java
// Bad
try {
    user = getUser(id);
} catch (Exception e) {
    // Handle all exceptions the same way
}

// Good
try {
    user = getUser(id);
} catch (UserNotFoundException e) {
    logger.error("User not found", e);
} catch (DatabaseException e) {
    logger.error("Database error", e);
}
```

---

## Quick Reference

| Topic | Pattern | Example |
|-------|---------|---------|
| Variables | camelCase | `userName` |
| Methods | camelCase | `createUser()` |
| Classes | PascalCase | `User`, `UserService` |
| Constants | SCREAMING_SNAKE_CASE | `MAX_RETRIES` |
| Packages | lowercase | `com.example.domain` |
| Error Handling | throw Exception | `throw new UserException()` |
| Testing | @Test | `@Test void test()` |

---

## Getting Help

- **Community**: [Java Docs](https://docs.oracle.com/javase/)
- **Spring Boot**: [Spring Boot Docs](https://spring.io/projects/spring-boot)
- **Quarkus**: [Quarkus Docs](https://quarkus.io/)
