# Kotlin Style Guide

## Overview

This style guide provides comprehensive coding standards for Kotlin development, covering both backend (Spring Boot, Ktor) and general Kotlin best practices. It follows the official Kotlin coding conventions while incorporating framework-specific patterns and modern best practices for 2024-2025.

## Philosophy

- **Conciseness**: Leverage Kotlin's expressive syntax without sacrificing readability
- **Null Safety**: Embrace Kotlin's type system to eliminate null pointer exceptions
- **Immutability**: Prefer `val` over `var` and immutable data structures
- **Functional Programming**: Use higher-order functions, lambdas, and functional patterns where appropriate
- **Idiomatic Kotlin**: Write code that feels natural in Kotlin, not translated from Java

## Naming Conventions

### General Rules

- Use **camelCase** for variables, functions, and parameters
- Use **PascalCase** for classes, interfaces, and objects
- Use **SCREAMING_SNAKE_CASE** for constants
- Use **lowercase** for package names (no underscores)

### Classes and Interfaces

```kotlin
// ✅ Good
class UserRepository
interface TaskService
object DatabaseConfig
sealed class Result<out T>
data class User(val id: UserId, val name: String)

// ❌ Bad
class user_repository
interface taskService
object database_config
```

### Functions and Variables

```kotlin
// ✅ Good
fun calculateTotalPrice(items: List<Item>): Money
val userName: String
var isProcessing: Boolean
private const val MAX_RETRY_ATTEMPTS = 3

// ❌ Bad
fun CalculateTotalPrice(items: List<Item>): Money
val UserName: String
var is_processing: Boolean
private const val maxRetryAttempts = 3
```

### Backing Properties

Use underscore prefix for backing properties:

```kotlin
// ✅ Good
private val _items = MutableStateFlow<List<Item>>(emptyList())
val items: StateFlow<List<Item>> = _items.asStateFlow()

// ❌ Bad
private val itemsInternal = MutableStateFlow<List<Item>>(emptyList())
val items: StateFlow<List<Item>> = itemsInternal.asStateFlow()
```

### Test Functions

Use backticks for descriptive test names:

```kotlin
// ✅ Good
@Test
fun `should create user when valid data provided`() {
    // test implementation
}

@Test
fun `should throw exception when email is invalid`() {
    // test implementation
}
```

## Code Organization

### File Structure

```kotlin
// 1. Package declaration
package com.example.domain.entities

// 2. Imports (grouped and sorted)
import java.time.Instant
import java.util.UUID

import com.example.domain.valueobjects.TaskId
import com.example.domain.valueobjects.TaskStatus

// 3. Top-level declarations
private const val MAX_TITLE_LENGTH = 200

// 4. Class declaration
class Task(
    val id: TaskId,
    val title: String,
    val status: TaskStatus,
    val createdAt: Instant
) {
    // Class body
}
```

### Import Organization

Group imports in this order:

1. Standard library imports
2. Third-party library imports
3. Project imports

```kotlin
// ✅ Good
import java.time.Instant
import kotlin.random.Random

import org.springframework.stereotype.Service
import org.springframework.transaction.annotation.Transactional

import com.example.domain.entities.Task
import com.example.domain.repositories.TaskRepository

// ❌ Bad - mixed order
import com.example.domain.entities.Task
import java.time.Instant
import org.springframework.stereotype.Service
```

### Class Member Order

1. Companion object
2. Properties (abstract, override, public, internal, protected, private)
3. Initializer blocks
4. Secondary constructors
5. Abstract methods
6. Override methods
7. Public methods
8. Internal methods
9. Protected methods
10. Private methods
11. Nested classes

```kotlin
class UserService(
    private val userRepository: UserRepository,
    private val emailService: EmailService
) {
    companion object {
        private const val MAX_LOGIN_ATTEMPTS = 3
    }

    private val logger = LoggerFactory.getLogger(javaClass)

    init {
        logger.info("UserService initialized")
    }

    // Public methods
    fun createUser(request: CreateUserRequest): User {
        // implementation
    }

    // Private methods
    private fun validateEmail(email: String): Boolean {
        // implementation
    }

    // Nested classes
    data class CreateUserRequest(
        val email: String,
        val name: String
    )
}
```

## Formatting

### Indentation

- Use **4 spaces** for indentation (not tabs)
- Continuation indent: **4 spaces**

### Line Length

- Maximum line length: **120 characters**
- Break long lines at logical points

### Braces

Use K&R style (opening brace on same line):

```kotlin
// ✅ Good
class User {
    fun save() {
        if (isValid()) {
            repository.save(this)
        }
    }
}

// ❌ Bad
class User
{
    fun save()
    {
        if (isValid())
        {
            repository.save(this)
        }
    }
}
```

### Whitespace

```kotlin
// ✅ Good - spaces around operators
val sum = a + b
val result = if (condition) value1 else value2

// ✅ Good - no space before colon in type declaration
val name: String
fun process(item: Item): Result

// ✅ Good - space after colon in type declaration
val map: Map<String, Int>

// ✅ Good - no space inside parentheses
fun calculate(a: Int, b: Int): Int

// ❌ Bad
val sum=a+b
val name : String
fun calculate( a: Int, b: Int ): Int
```

### Function Declarations

```kotlin
// ✅ Good - single line when short
fun square(x: Int): Int = x * x

// ✅ Good - multiple parameters on separate lines
fun createUser(
    email: String,
    name: String,
    age: Int,
    address: Address
): User {
    // implementation
}

// ✅ Good - expression body for simple functions
fun isValid(): Boolean = email.isNotEmpty() && age >= 18
```

### When Expressions

```kotlin
// ✅ Good
when (status) {
    TaskStatus.PENDING -> processPending()
    TaskStatus.IN_PROGRESS -> processInProgress()
    TaskStatus.COMPLETED -> processCompleted()
}

// ✅ Good - with braces for multi-line branches
when (result) {
    is Success -> {
        logger.info("Operation succeeded")
        result.value
    }
    is Failure -> {
        logger.error("Operation failed: ${result.error}")
        throw result.error
    }
}
```

## Idioms and Best Practices

### Prefer val over var

```kotlin
// ✅ Good
val user = userRepository.findById(id)
val items = listOf(1, 2, 3)

// ❌ Bad - unnecessary mutability
var user = userRepository.findById(id)
var items = listOf(1, 2, 3)
```

### Use Data Classes

```kotlin
// ✅ Good
data class User(
    val id: UserId,
    val email: String,
    val name: String
)

// ❌ Bad - manual implementation
class User(
    val id: UserId,
    val email: String,
    val name: String
) {
    override fun equals(other: Any?): Boolean { /* ... */ }
    override fun hashCode(): Int { /* ... */ }
    override fun toString(): String { /* ... */ }
}
```

### Use Extension Functions

```kotlin
// ✅ Good
fun String.isValidEmail(): Boolean {
    return this.matches(Regex("^[A-Za-z0-9+_.-]+@[A-Za-z0-9.-]+$"))
}

// Usage
val email = "user@example.com"
if (email.isValidEmail()) {
    // process email
}
```

### Use Scope Functions Appropriately

```kotlin
// ✅ Good - let for null checks and transformations
val length = user?.email?.let { email ->
    processEmail(email)
    email.length
}

// ✅ Good - apply for object configuration
val user = User().apply {
    email = "user@example.com"
    name = "John Doe"
}

// ✅ Good - also for side effects
val user = createUser().also { user ->
    logger.info("Created user: ${user.id}")
    auditLog.record(user)
}

// ✅ Good - with for non-null receivers
with(configuration) {
    host = "localhost"
    port = 8080
    timeout = 30
}

// ✅ Good - run for complex initialization
val result = run {
    val data = fetchData()
    val processed = processData(data)
    validate(processed)
}
```

### Use Sealed Classes for Type Hierarchies

```kotlin
// ✅ Good
sealed class Result<out T> {
    data class Success<T>(val value: T) : Result<T>()
    data class Failure(val error: Throwable) : Result<Nothing>()
    object Loading : Result<Nothing>()
}

// Usage with exhaustive when
fun <T> handleResult(result: Result<T>) {
    when (result) {
        is Result.Success -> println(result.value)
        is Result.Failure -> println(result.error)
        Result.Loading -> println("Loading...")
    }
}
```

### Use Destructuring

```kotlin
// ✅ Good
val (id, name, email) = user
val (first, second) = pair

// ✅ Good - in loops
for ((key, value) in map) {
    println("$key -> $value")
}
```

## Null Safety

### Avoid !! Operator

```kotlin
// ✅ Good - use safe call and elvis operator
val length = user?.email?.length ?: 0

// ✅ Good - use let for null checks
user?.email?.let { email ->
    sendEmail(email)
}

// ✅ Good - use requireNotNull with message
val email = requireNotNull(user.email) { "User email must not be null" }

// ❌ Bad - force unwrap
val length = user!!.email!!.length
```

### Use Nullable Types Explicitly

```kotlin
// ✅ Good
fun findUser(id: UserId): User? {
    return userRepository.findById(id)
}

// ✅ Good - handle null explicitly
val user = findUser(id)
if (user != null) {
    processUser(user)
}
```

## Error Handling

### Use Result Type

```kotlin
// ✅ Good
fun parseUser(json: String): Result<User> {
    return runCatching {
        Json.decodeFromString<User>(json)
    }
}

// Usage
parseUser(json)
    .onSuccess { user -> processUser(user) }
    .onFailure { error -> logger.error("Failed to parse user", error) }
```

### Use Sealed Classes for Domain Errors

```kotlin
// ✅ Good
sealed class UserError {
    data class NotFound(val id: UserId) : UserError()
    data class InvalidEmail(val email: String) : UserError()
    data class DuplicateEmail(val email: String) : UserError()
}

fun createUser(request: CreateUserRequest): Either<UserError, User> {
    if (!request.email.isValidEmail()) {
        return Either.Left(UserError.InvalidEmail(request.email))
    }
    // implementation
}
```

### Use Exceptions for Exceptional Cases

```kotlin
// ✅ Good - custom exceptions
class UserNotFoundException(id: UserId) : 
    RuntimeException("User not found: $id")

class InvalidEmailException(email: String) : 
    IllegalArgumentException("Invalid email: $email")

// ✅ Good - throw with context
fun getUser(id: UserId): User {
    return userRepository.findById(id)
        ?: throw UserNotFoundException(id)
}
```

## Coroutines Best Practices

### Use Structured Concurrency

```kotlin
// ✅ Good - use coroutineScope for structured concurrency
suspend fun fetchUserData(userId: UserId): UserData = coroutineScope {
    val profile = async { fetchProfile(userId) }
    val settings = async { fetchSettings(userId) }
    val preferences = async { fetchPreferences(userId) }
    
    UserData(
        profile = profile.await(),
        settings = settings.await(),
        preferences = preferences.await()
    )
}
```

### Use Appropriate Dispatchers

```kotlin
// ✅ Good - IO for network/database operations
suspend fun fetchUser(id: UserId): User = withContext(Dispatchers.IO) {
    userRepository.findById(id)
}

// ✅ Good - Default for CPU-intensive work
suspend fun processData(data: ByteArray): ProcessedData = 
    withContext(Dispatchers.Default) {
        // CPU-intensive processing
        complexCalculation(data)
    }

// ✅ Good - Main for UI updates (Android)
suspend fun updateUI(data: Data) = withContext(Dispatchers.Main) {
    textView.text = data.toString()
}
```

### Handle Cancellation Properly

```kotlin
// ✅ Good - check for cancellation
suspend fun longRunningTask() {
    repeat(1000) { i ->
        ensureActive() // Throws CancellationException if cancelled
        processItem(i)
    }
}

// ✅ Good - use NonCancellable for cleanup
suspend fun cleanup() {
    withContext(NonCancellable) {
        // Cleanup that must complete even if cancelled
        closeResources()
    }
}
```

### Use Flow for Streams

```kotlin
// ✅ Good - cold flow
fun observeTasks(): Flow<List<Task>> = flow {
    while (true) {
        val tasks = taskRepository.findAll()
        emit(tasks)
        delay(5000)
    }
}

// ✅ Good - StateFlow for state
class TaskViewModel {
    private val _tasks = MutableStateFlow<List<Task>>(emptyList())
    val tasks: StateFlow<List<Task>> = _tasks.asStateFlow()
    
    fun loadTasks() {
        viewModelScope.launch {
            taskRepository.observeTasks()
                .collect { tasks ->
                    _tasks.value = tasks
                }
        }
    }
}
```

### Avoid GlobalScope

```kotlin
// ❌ Bad - GlobalScope has no lifecycle
GlobalScope.launch {
    fetchData()
}

// ✅ Good - use appropriate scope
class UserService(
    private val scope: CoroutineScope
) {
    fun loadUser(id: UserId) {
        scope.launch {
            val user = fetchUser(id)
            processUser(user)
        }
    }
}
```

## Spring Boot Specific Patterns

### Dependency Injection

```kotlin
// ✅ Good - constructor injection
@Service
class UserService(
    private val userRepository: UserRepository,
    private val emailService: EmailService
) {
    fun createUser(request: CreateUserRequest): User {
        // implementation
    }
}

// ❌ Bad - field injection
@Service
class UserService {
    @Autowired
    private lateinit var userRepository: UserRepository
}
```

### Configuration Properties

```kotlin
// ✅ Good - use @ConfigurationProperties
@ConfigurationProperties(prefix = "app")
data class AppProperties(
    val name: String,
    val version: String,
    val database: DatabaseProperties
) {
    data class DatabaseProperties(
        val host: String,
        val port: Int,
        val name: String
    )
}
```

### REST Controllers

```kotlin
// ✅ Good
@RestController
@RequestMapping("/api/users")
class UserController(
    private val userService: UserService
) {
    @GetMapping("/{id}")
    fun getUser(@PathVariable id: String): ResponseEntity<UserResponse> {
        val user = userService.findById(UserId(id))
            ?: return ResponseEntity.notFound().build()
        
        return ResponseEntity.ok(UserResponse.from(user))
    }
    
    @PostMapping
    fun createUser(@Valid @RequestBody request: CreateUserRequest): 
        ResponseEntity<UserResponse> {
        val user = userService.createUser(request)
        return ResponseEntity
            .created(URI.create("/api/users/${user.id}"))
            .body(UserResponse.from(user))
    }
}
```

### Exception Handling

```kotlin
// ✅ Good - global exception handler
@RestControllerAdvice
class GlobalExceptionHandler {
    
    @ExceptionHandler(UserNotFoundException::class)
    fun handleUserNotFound(ex: UserNotFoundException): ResponseEntity<ErrorResponse> {
        return ResponseEntity
            .status(HttpStatus.NOT_FOUND)
            .body(ErrorResponse(
                message = ex.message ?: "User not found",
                code = "USER_NOT_FOUND"
            ))
    }
    
    @ExceptionHandler(ValidationException::class)
    fun handleValidation(ex: ValidationException): ResponseEntity<ErrorResponse> {
        return ResponseEntity
            .badRequest()
            .body(ErrorResponse(
                message = ex.message ?: "Validation failed",
                code = "VALIDATION_ERROR"
            ))
    }
}
```

## Ktor Specific Patterns

### Routing

```kotlin
// ✅ Good - organized routing
fun Application.configureRouting() {
    routing {
        route("/api") {
            userRoutes()
            taskRoutes()
        }
    }
}

fun Route.userRoutes() {
    route("/users") {
        get {
            val users = userService.findAll()
            call.respond(users)
        }
        
        get("/{id}") {
            val id = call.parameters["id"] ?: return@get call.respond(
                HttpStatusCode.BadRequest,
                "Missing id"
            )
            
            val user = userService.findById(UserId(id))
                ?: return@get call.respond(HttpStatusCode.NotFound)
            
            call.respond(user)
        }
        
        post {
            val request = call.receive<CreateUserRequest>()
            val user = userService.createUser(request)
            call.respond(HttpStatusCode.Created, user)
        }
    }
}
```

### Dependency Injection with Koin

```kotlin
// ✅ Good - Koin module definition
val appModule = module {
    single<UserRepository> { UserRepositoryImpl(get()) }
    single<UserService> { UserService(get()) }
    single<Database> { DatabaseFactory.create() }
}

// Application setup
fun Application.module() {
    install(Koin) {
        modules(appModule)
    }
}

// Usage in routes
fun Route.userRoutes() {
    val userService by inject<UserService>()
    
    get("/users") {
        val users = userService.findAll()
        call.respond(users)
    }
}
```

## Testing

### Test Structure

```kotlin
// ✅ Good - descriptive test names with backticks
class UserServiceTest {
    
    private lateinit var userRepository: UserRepository
    private lateinit var userService: UserService
    
    @BeforeEach
    fun setup() {
        userRepository = mockk()
        userService = UserService(userRepository)
    }
    
    @Test
    fun `should create user when valid data provided`() {
        // Given
        val request = CreateUserRequest(
            email = "user@example.com",
            name = "John Doe"
        )
        every { userRepository.save(any()) } returns mockUser
        
        // When
        val result = userService.createUser(request)
        
        // Then
        assertThat(result.email).isEqualTo(request.email)
        verify { userRepository.save(any()) }
    }
    
    @Test
    fun `should throw exception when email is invalid`() {
        // Given
        val request = CreateUserRequest(
            email = "invalid-email",
            name = "John Doe"
        )
        
        // When/Then
        assertThrows<InvalidEmailException> {
            userService.createUser(request)
        }
    }
}
```

### Coroutine Testing

```kotlin
// ✅ Good - use runTest for coroutine tests
@Test
fun `should fetch user data concurrently`() = runTest {
    // Given
    val userId = UserId("123")
    coEvery { profileService.fetch(userId) } returns mockProfile
    coEvery { settingsService.fetch(userId) } returns mockSettings
    
    // When
    val result = userService.fetchUserData(userId)
    
    // Then
    assertThat(result.profile).isEqualTo(mockProfile)
    assertThat(result.settings).isEqualTo(mockSettings)
}
```

### MockK Usage

```kotlin
// ✅ Good - use MockK for mocking
@Test
fun `should call repository when saving user`() {
    // Given
    val user = User(UserId("123"), "user@example.com", "John")
    every { userRepository.save(user) } returns user
    
    // When
    userService.save(user)
    
    // Then
    verify(exactly = 1) { userRepository.save(user) }
}

// ✅ Good - use coEvery for suspend functions
@Test
fun `should fetch user asynchronously`() = runTest {
    // Given
    val userId = UserId("123")
    coEvery { userRepository.findById(userId) } returns mockUser
    
    // When
    val result = userService.fetchUser(userId)
    
    // Then
    assertThat(result).isEqualTo(mockUser)
    coVerify { userRepository.findById(userId) }
}
```

## Documentation

### KDoc Comments

```kotlin
/**
 * Represents a user in the system.
 *
 * @property id The unique identifier for the user
 * @property email The user's email address
 * @property name The user's full name
 * @property createdAt The timestamp when the user was created
 */
data class User(
    val id: UserId,
    val email: String,
    val name: String,
    val createdAt: Instant
)

/**
 * Creates a new user in the system.
 *
 * @param request The user creation request containing email and name
 * @return The created user
 * @throws InvalidEmailException if the email format is invalid
 * @throws DuplicateEmailException if the email already exists
 */
fun createUser(request: CreateUserRequest): User {
    // implementation
}
```

### Code Comments

```kotlin
// ✅ Good - explain why, not what
// Use exponential backoff to avoid overwhelming the API
val delay = baseDelay * (2.0.pow(attempt)).toLong()

// ❌ Bad - stating the obvious
// Increment counter by 1
counter++
```

## Tooling

### ktlint

Configure ktlint for consistent formatting:

```kotlin
// build.gradle.kts
plugins {
    id("org.jlleitschuh.gradle.ktlint") version "11.6.1"
}

ktlint {
    version.set("1.0.1")
    android.set(false)
    outputToConsole.set(true)
    ignoreFailures.set(false)
}
```

### detekt

Configure detekt for static analysis:

```kotlin
// build.gradle.kts
plugins {
    id("io.gitlab.arturbosch.detekt") version "1.23.4"
}

detekt {
    buildUponDefaultConfig = true
    config.setFrom("$projectDir/config/detekt.yml")
}
```

### IntelliJ IDEA Settings

Enable Kotlin coding conventions:

- Settings → Editor → Code Style → Kotlin
- Set from... → Kotlin style guide

## Common Pitfalls

### Avoid Unnecessary Null Checks

```kotlin
// ❌ Bad
fun process(value: String?) {
    if (value != null) {
        println(value.length)
    }
}

// ✅ Good
fun process(value: String?) {
    value?.let { println(it.length) }
}
```

### Don't Overuse Extension Functions

```kotlin
// ❌ Bad - too generic
fun Any.toJson(): String = Json.encodeToString(this)

// ✅ Good - specific and meaningful
fun User.toJson(): String = Json.encodeToString(this)
```

### Avoid Mutable Collections in Public APIs

```kotlin
// ❌ Bad
class UserService {
    val users: MutableList<User> = mutableListOf()
}

// ✅ Good
class UserService {
    private val _users: MutableList<User> = mutableListOf()
    val users: List<User> get() = _users.toList()
}
```

## Summary

- Follow official Kotlin coding conventions
- Embrace null safety and immutability
- Use coroutines with structured concurrency
- Leverage Kotlin's expressive syntax idiomatically
- Write tests with descriptive names
- Use appropriate tools (ktlint, detekt) for code quality
- Document public APIs with KDoc
- Follow framework-specific patterns (Spring Boot, Ktor)
