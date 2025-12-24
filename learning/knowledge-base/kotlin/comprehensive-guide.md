# Kotlin Comprehensive Guide

**Purpose**: Unified reference for all Kotlin development in the workspace.

**Last Updated**: November 24, 2025

---

## Quick Navigation

- [Language Conventions](#language-conventions)
- [Null Safety](#null-safety)
- [Extension Functions](#extension-functions)
- [Coroutines](#coroutines)
- [Testing](#testing)
- [Frameworks](#frameworks)
- [Code Quality](#code-quality)
- [Resources](#resources)

---

## Language Conventions

### Naming Conventions

**Variables and Functions**: `camelCase`
```kotlin
val userName = "John"
fun createUser(email: String): User { }
```

**Classes and Interfaces**: `PascalCase`
```kotlin
class User { }
interface UserRepository { }
data class UserDto(val email: String, val name: String)
```

**Constants**: `SCREAMING_SNAKE_CASE`
```kotlin
const val MAX_RETRIES = 3
const val DEFAULT_TIMEOUT_MS = 5000L
```

**Files**: `PascalCase` (matching class name)
```
src/
├── User.kt
├── UserService.kt
└── Main.kt
```

---

## Null Safety

### Nullable vs Non-Nullable Types

```kotlin
// ❌ Weak: Nullable by default
fun getUser(id: String): User? {
    return null
}

// ✅ Strong: Non-nullable by default
fun getUser(id: String): User {
    return User(id)
}

// ✅ Strong: Explicit nullable when needed
fun findUser(id: String): User? {
    return userRepository.findById(id)
}
```

### Safe Calls and Elvis Operator

```kotlin
// Safe call operator
val length = user?.name?.length

// Elvis operator
val name = user?.name ?: "Unknown"

// Not-null assertion (use sparingly)
val name = user!!.name
```

---

## Extension Functions

### Extending Existing Types

```kotlin
// Add function to String
fun String.isValidEmail(): Boolean {
    return this.contains("@")
}

// Usage
if (email.isValidEmail()) {
    // Process email
}

// Add function to List
fun <T> List<T>.second(): T? {
    return if (this.size >= 2) this[1] else null
}
```

---

## Coroutines

### Async/Await with Coroutines

```kotlin
import kotlinx.coroutines.*

suspend fun fetchUser(id: String): User {
    return withContext(Dispatchers.IO) {
        db.query("SELECT * FROM users WHERE id = ?", id)
    }
}

fun main() = runBlocking {
    val user = fetchUser("123")
    println(user)
}
```

### Concurrent Operations

```kotlin
// Run multiple operations concurrently
suspend fun getUserAndOrders(userId: String): Pair<User, List<Order>> {
    return coroutineScope {
        val userDeferred = async { fetchUser(userId) }
        val ordersDeferred = async { fetchOrders(userId) }
        
        userDeferred.await() to ordersDeferred.await()
    }
}
```

---

## Testing

### Unit Tests with JUnit 5

```kotlin
class UserServiceTest {
    private lateinit var userService: UserService
    private val userRepository: UserRepository = mockk()

    @BeforeEach
    fun setup() {
        userService = UserService(userRepository)
    }

    @Test
    fun `should create user`() {
        val user = User("1", "user@example.com", "John")
        every { userRepository.save(any()) } returns Unit

        userService.createUser(user)

        verify { userRepository.save(user) }
    }
}
```

### Coroutine Testing

```kotlin
class UserServiceCoroutineTest {
    @Test
    fun `should fetch user asynchronously`() = runTest {
        val user = userService.fetchUser("123")
        assertEquals("123", user.id)
    }
}
```

---

## Frameworks

### Backend Frameworks

**Spring Boot** (Recommended for enterprise):
```kotlin
@RestController
@RequestMapping("/users")
class UserController(private val userService: UserService) {
    @GetMapping("/{id}")
    suspend fun getUser(@PathVariable id: String): User {
        return userService.getUser(id)
    }

    @PostMapping
    suspend fun createUser(@RequestBody createUserDto: CreateUserDto): User {
        return userService.createUser(createUserDto)
    }
}
```

**Ktor** (Lightweight and async):
```kotlin
fun Application.configureRouting() {
    routing {
        get("/users/{id}") {
            val id = call.parameters["id"] ?: return@get call.respondText("Missing id")
            val user = userService.getUser(id)
            call.respond(user)
        }

        post("/users") {
            val createUserDto = call.receive<CreateUserDto>()
            val user = userService.createUser(createUserDto)
            call.respond(HttpStatusCode.Created, user)
        }
    }
}
```

---

## Code Quality

### Ktlint Configuration

```toml
[tool.ktlint]
max_line_length = 100
indent_size = 4
```

### Detekt Configuration

```yaml
detekt:
  config: detekt.yml
  baseline: detekt-baseline.xml
  
rules:
  style:
    MaxLineLength:
      maxLineLength: 100
```

---

## Resources

### Steering Guidance
- [Language Steering Guide](../../.ai/control-sack/language-steering.md) - Kotlin conventions

### Style Guide
- [Kotlin Style Guide](../../style-guides/kotlin.md)

### Boilerplates
- [Spring Boot Boilerplate](../../boilerplates/kotlin-spring-boot/)

---

## Anti-Patterns to Avoid

### ❌ Using `!!` Operator
```kotlin
// Bad: Can throw NPE
val name = user!!.name

// Good: Safe navigation
val name = user?.name

// Good: Elvis operator
val name = user?.name ?: "Unknown"
```

### ❌ Mutable Global State
```kotlin
// Bad
var globalUser: User? = null

fun setUser(user: User) {
    globalUser = user
}

// Good
fun setUser(user: User): User {
    return user
}
```

---

## Quick Reference

| Topic | Pattern | Example |
|-------|---------|---------|
| Variables | camelCase | `userName` |
| Functions | camelCase | `createUser()` |
| Classes | PascalCase | `User`, `UserService` |
| Constants | SCREAMING_SNAKE_CASE | `MAX_RETRIES` |
| Null Safety | ? and ?: | `user?.name ?: "Unknown"` |
| Coroutines | suspend | `suspend fun fetch()` |
| Testing | @Test | `@Test fun test()` |

---

## Getting Help

- **Community**: [Kotlin Docs](https://kotlinlang.org/docs/)
- **Spring Boot**: [Spring Boot Docs](https://spring.io/projects/spring-boot)
- **Ktor**: [Ktor Docs](https://ktor.io/)
