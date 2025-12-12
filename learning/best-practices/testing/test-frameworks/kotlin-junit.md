# Kotlin (JUnit/Gradle) Test Framework Guide

**⚠️ AI Agent Use Only**: This guide is designed for AI agents implementing test quarantine and filtering mechanisms.

## Overview

This guide documents how to implement test skipping, filtering, and quarantine mechanisms for Kotlin projects using JUnit 4/5 with Gradle build tool.

## Test Skipping Mechanisms

### 1. Built-in Skip Annotations

JUnit provides native skip functionality in Kotlin:

```kotlin
// JUnit 4
@Ignore("Not implemented yet")
@Test
fun testFeature() {
    assertTrue(true)
}

// JUnit 5
@Disabled("Not implemented yet")
@Test
fun testFeature() {
    assertTrue(true)
}

// Conditional skip
@Test
@DisabledIf("isCI")
fun testFeature() {
    assertTrue(true)
}

companion object {
    @JvmStatic
    fun isCI(): Boolean = System.getenv("CI") != null
}
```

**Pros**:
- Built into JUnit
- Clear intent in code
- Easy to understand

**Cons**:
- Requires modifying test file
- Not suitable for quarantine (we want to avoid file modifications)
- Permanent unless manually removed

**Use Case**: Not recommended for quarantine system

### 2. Environment Variable Filtering (Recommended for Quarantine)

Skip tests based on environment variables without modifying test files:

```kotlin
// QuarantineExtension.kt (JUnit 5)
import org.junit.jupiter.api.extension.ExtensionContext
import org.junit.jupiter.api.extension.ExecutionCondition
import org.junit.jupiter.api.extension.ConditionEvaluationResult
import java.nio.file.Files
import java.nio.file.Paths

class QuarantineExtension : ExecutionCondition {
    
    private fun loadQuarantineRegistry(): List<String> {
        return try {
            val content = String(Files.readAllBytes(Paths.get(".kiro/test-quarantine-registry.yaml")))
            content.split("\n")
                .filter { it.contains("test_location:") }
                .mapNotNull { line ->
                    line.split("\"").getOrNull(1)
                }
        } catch (e: Exception) {
            emptyList()
        }
    }
    
    override fun evaluateExecutionCondition(context: ExtensionContext): ConditionEvaluationResult {
        val testName = context.displayName
        val quarantined = loadQuarantineRegistry()
        
        return if (quarantined.any { testName.contains(it) }) {
            ConditionEvaluationResult.disabled("Test is quarantined")
        } else {
            ConditionEvaluationResult.enabled("Test is not quarantined")
        }
    }
}

// Usage in test class
@ExtendWith(QuarantineExtension::class)
class UserServiceTest {
    @Test
    fun testUserCreation() {
        // Automatically skipped if quarantined
        assertNotNull(createUser("john@example.com"))
    }
}
```

**Pros**:
- No test file modifications
- Reads from quarantine registry directly
- Centralized control
- Automatic via extension

**Cons**:
- Requires extension setup
- YAML parsing needed
- Extension overhead

**Use Case**: Recommended for quarantine system

### 3. Test Name Patterns

Filter tests by name pattern without modifying test files:

```bash
# Run tests matching pattern
gradle test --tests UserServiceTest

# Run specific test method
gradle test --tests UserServiceTest.testUserCreation

# Run with pattern
gradle test --tests *ServiceTest
```

**Pros**:
- No code modifications
- CLI-based filtering
- Works with any test

**Cons**:
- Requires CLI invocation
- Not persistent
- Doesn't track quarantine metadata

**Use Case**: Ad-hoc test filtering

### 4. Custom Annotations

Define custom annotations for test organization:

```kotlin
@Target(AnnotationTarget.FUNCTION)
@Retention(AnnotationRetention.RUNTIME)
annotation class Quarantined(
    val reason: String = "",
    val failureType: String = "unknown"
)

// Usage
@Test
@Quarantined(reason = "External API timeout", failureType = "external_service")
fun testWithExternalAPI() {
    assertNotNull(fetchFromAPI())
}
```

**Pros**:
- Flexible tagging system
- Can store metadata
- Searchable

**Cons**:
- Requires custom implementation
- Requires modifying test files (for quarantine)
- Not ideal for dynamic quarantine

**Use Case**: Test organization and categorization

## Differentiating Assertion Failures vs Structural Errors

### Assertion Failure

Test reaches assertions but condition fails:

```
java.lang.AssertionError: expected:<John> but was:<Jane>
    at org.junit.Assert.assertEquals(Assert.java:115)
    at com.example.UserServiceTest.testUserCreation(UserServiceTest.kt:15)
```

**Indicators**:
- Test output shows `AssertionError`
- Assertion comparison shown
- Stack trace points to assertion line
- Test executed and reached assertions

**Action**: Fix the code or test logic

### Structural Error

Test fails before reaching assertions:

```
java.lang.ClassNotFoundException: com.example.UserService
    at java.lang.ClassLoader.loadClass(ClassLoader.java:357)
    at com.example.UserServiceTest.<clinit>(UserServiceTest.kt:5)
```

**Indicators**:
- Import/class loading error
- Setup/teardown failure
- Fixture error
- Timeout before assertions
- Dependency injection error

**Common Structural Errors**:

1. **Import Error**:
   ```
   ClassNotFoundException: com.example.UserService
   ```

2. **Fixture Error**:
   ```
   Exception in @Before: NullPointerException
   ```

3. **Timeout**:
   ```
   org.junit.runners.model.TestTimedOutException: test timed out after 30000 ms
   ```

4. **Setup Failure**:
   ```
   Exception in @BeforeClass: ConnectionException: Cannot connect to database
   ```

## Test Filtering in Gradle

### Run Specific Tests

```bash
# Run specific test class
gradle test --tests UserServiceTest

# Run specific test method
gradle test --tests UserServiceTest.testUserCreation

# Run tests matching pattern
gradle test --tests *ServiceTest
```

### Run with Coverage

```bash
# Gradle with JaCoCo
gradle test jacocoTestReport
```

### Filter by Custom Environment

```bash
# Skip tests based on environment variable
QUARANTINE_SKIP_TESTS="testUserCreation,testOrderProcessing" gradle test

# Run full test suite including quarantined
INCLUDE_QUARANTINED=1 gradle test
```

## Gradle Configuration

### build.gradle.kts

```kotlin
plugins {
    kotlin("jvm") version "1.9.0"
    id("jacoco")
}

repositories {
    mavenCentral()
}

dependencies {
    // JUnit 5
    testImplementation("org.junit.jupiter:junit-jupiter:5.9.2")
    
    // Mockito
    testImplementation("org.mockito.kotlin:mockito-kotlin:5.1.0")
    testImplementation("org.mockito:mockito-core:5.2.0")
    
    // Kotlin test
    testImplementation(kotlin("test"))
}

tasks.test {
    useJUnitPlatform()
    
    testLogging {
        events("passed", "skipped", "failed")
        exceptionFormat = org.gradle.api.tasks.testing.logging.TestExceptionFormat.FULL
    }
}

jacoco {
    toolVersion = "0.8.8"
}

tasks.jacocoTestReport {
    dependsOn(tasks.test)
    reports {
        xml.required.set(true)
        html.required.set(true)
    }
}
```

### build.gradle (Groovy)

```gradle
plugins {
    id 'org.jetbrains.kotlin.jvm' version '1.9.0'
    id 'jacoco'
}

repositories {
    mavenCentral()
}

dependencies {
    // JUnit 5
    testImplementation 'org.junit.jupiter:junit-jupiter:5.9.2'
    
    // Mockito
    testImplementation 'org.mockito.kotlin:mockito-kotlin:5.1.0'
    testImplementation 'org.mockito:mockito-core:5.2.0'
    
    // Kotlin test
    testImplementation kotlin('test')
}

test {
    useJUnitPlatform()
    
    testLogging {
        events "passed", "skipped", "failed"
        exceptionFormat "full"
    }
}

jacoco {
    toolVersion = "0.8.8"
}

jacocoTestReport {
    dependsOn test
    reports {
        xml.enabled = true
        html.enabled = true
    }
}
```

## CI/CD Integration

### GitHub Actions Example

```yaml
name: Tests

on: [push, pull_request]

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      
      - uses: actions/setup-java@v3
        with:
          java-version: '17'
          distribution: 'temurin'
      
      # Default test run (skip quarantined tests)
      - name: Run tests (skip quarantined)
        run: gradle test
      
      # Full test run (include quarantined tests)
      - name: Run full test suite (include quarantined)
        if: github.ref == 'refs/heads/main'
        run: INCLUDE_QUARANTINED=1 gradle test
      
      # Upload coverage
      - name: Upload coverage
        uses: codecov/codecov-action@v3
        with:
          files: ./build/reports/jacoco/test/jacocoTestReport.xml
```

### Local Test Execution

```bash
# Default run (skip quarantined)
gradle test

# Full run (include quarantined)
INCLUDE_QUARANTINED=1 gradle test

# Run with coverage
gradle test jacocoTestReport

# Run specific test
gradle test --tests UserServiceTest.testUserCreation

# Run with verbose output
gradle test --info

# Run with Kotlin DSL
gradle test
```

## Test Organization Best Practices

### File Structure

```
src/
├── main/
│   └── kotlin/
│       └── com/example/
│           ├── user/
│           │   ├── User.kt
│           │   └── UserService.kt
│           └── order/
│               └── OrderService.kt
└── test/
    └── kotlin/
        └── com/example/
            ├── user/
            │   ├── UserServiceTest.kt
            │   └── UserFixtures.kt
            └── order/
                └── OrderServiceTest.kt
```

### Test Fixtures

```kotlin
object UserFixtures {
    fun validUser() = User("John Doe", "john@example.com", 30)
    fun invalidUser() = User("", "invalid-email", -5)
}

class UserServiceTest {
    @Test
    fun testCreateUserWithValidData() {
        val user = UserService.create(UserFixtures.validUser())
        assertEquals("John Doe", user.name)
    }
}
```

### Mocking

```kotlin
import org.mockito.kotlin.*

class UserServiceTest {
    private val userRepository: UserRepository = mock()
    private val userService = UserService(userRepository)
    
    @Test
    fun testCreateUser() {
        val user = User("John", "john@example.com")
        whenever(userRepository.save(user)).thenReturn(user)
        
        val result = userService.create(user)
        
        assertEquals("John", result.name)
        verify(userRepository).save(user)
    }
}
```

## Handling Async Tests

### Coroutines

```kotlin
@Test
fun testAsyncOperation() = runTest {
    val result = asyncFunction()
    assertEquals("expected", result)
}
```

### Timeout Handling

```kotlin
@Test(timeout = 5000)
fun testWithTimeout() {
    assertTrue(operation() != null)
}
```

## Debugging Test Failures

### Verbose Output

```bash
# Show detailed output
gradle test --info

# Show test names as they run
gradle test --debug
```

### Debug Mode

```bash
# Run with debugger
gradle test --debug-jvm

# Or use IDE debugger
# Set breakpoint and run test in debug mode
```

### Logging

```kotlin
import org.slf4j.LoggerFactory

class UserServiceTest {
    companion object {
        private val logger = LoggerFactory.getLogger(UserServiceTest::class.java)
    }
    
    @Test
    fun testUserCreation() {
        logger.info("Test starting")
        val user = UserService.create("john@example.com")
        logger.debug("User created: {}", user)
        assertNotNull(user)
    }
}
```

## Common Issues and Solutions

### Issue: Test Hangs

**Cause**: Deadlock or infinite loop

**Solution**:
```bash
# Run with timeout
gradle test --max-workers=1

# Or use timeout annotation
@Test(timeout = 5000)
fun testWithTimeout() { }
```

### Issue: Flaky Tests

**Cause**: Race condition or timing dependency

**Solution**:
```kotlin
@Test
fun testFlaky() {
    operation()
    Thread.sleep(100) // Add delay
    assertEquals(expected, getState())
}
```

### Issue: Test Pollution

**Cause**: Tests affecting each other

**Solution**:
```kotlin
@Before
fun setUp() {
    // Reset state before each test
    resetDatabase()
}

@After
fun tearDown() {
    // Cleanup after each test
    cleanupResources()
}
```

## Quick Reference

| Task | Command |
|------|---------|
| Run all tests | `gradle test` |
| Run specific test | `gradle test --tests UserServiceTest.testUserCreation` |
| Run with coverage | `gradle test jacocoTestReport` |
| Debug mode | `gradle test --debug-jvm` |
| Verbose output | `gradle test --info` |
| Single-threaded | `gradle test --max-workers=1` |
| Watch mode | `gradle test --continuous` |
