# Java (JUnit/Maven/Gradle) Test Framework Guide

**⚠️ AI Agent Use Only**: This guide is designed for AI agents implementing test quarantine and filtering mechanisms.

## Overview

This guide documents how to implement test skipping, filtering, and quarantine mechanisms for Java projects using JUnit 4/5 with Maven or Gradle build tools.

## Test Skipping Mechanisms

### 1. Built-in Skip Annotations

JUnit provides native skip functionality:

```java
// JUnit 4
@Ignore("Not implemented yet")
@Test
public void testFeature() {
    assertTrue(true);
}

// JUnit 5
@Disabled("Not implemented yet")
@Test
public void testFeature() {
    assertTrue(true);
}

// Conditional skip
@Test
@DisabledIf("isCI")
public void testFeature() {
    assertTrue(true);
}

static boolean isCI() {
    return System.getenv("CI") != null;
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

```java
// QuarantineExtension.java (JUnit 5)
import org.junit.jupiter.api.extension.ExtensionContext;
import org.junit.jupiter.api.extension.ExecutionCondition;
import org.junit.jupiter.api.extension.ConditionEvaluationResult;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.List;

public class QuarantineExtension implements ExecutionCondition {
    
    private List<String> loadQuarantineRegistry() {
        try {
            String content = new String(Files.readAllBytes(
                Paths.get(".kiro/test-quarantine-registry.yaml")));
            List<String> quarantined = new java.util.ArrayList<>();
            for (String line : content.split("\n")) {
                if (line.contains("test_location:")) {
                    String location = line.split("\"")[1];
                    quarantined.add(location);
                }
            }
            return quarantined;
        } catch (IOException e) {
            return new java.util.ArrayList<>();
        }
    }
    
    @Override
    public ConditionEvaluationResult evaluateExecutionCondition(ExtensionContext context) {
        String testName = context.getDisplayName();
        List<String> quarantined = loadQuarantineRegistry();
        
        if (quarantined.stream().anyMatch(q -> q.contains(testName))) {
            return ConditionEvaluationResult.disabled("Test is quarantined");
        }
        
        return ConditionEvaluationResult.enabled("Test is not quarantined");
    }
}

// Usage in test class
@ExtendWith(QuarantineExtension.class)
public class UserServiceTest {
    @Test
    public void testUserCreation() {
        // Automatically skipped if quarantined
        assertTrue(createUser("john@example.com") != null);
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
mvn test -Dtest=UserServiceTest

# Run specific test method
mvn test -Dtest=UserServiceTest#testUserCreation

# Run with Gradle
gradle test --tests UserServiceTest
gradle test --tests UserServiceTest.testUserCreation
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

```java
@Target(ElementType.METHOD)
@Retention(RetentionPolicy.RUNTIME)
public @interface Quarantined {
    String reason() default "";
    String failureType() default "unknown";
}

// Usage
@Test
@Quarantined(reason = "External API timeout", failureType = "external_service")
public void testWithExternalAPI() {
    assertTrue(fetchFromAPI() != null);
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
    at com.example.UserServiceTest.testUserCreation(UserServiceTest.java:15)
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
    at com.example.UserServiceTest.<clinit>(UserServiceTest.java:5)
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

## Test Filtering in Maven/Gradle

### Run Specific Tests

```bash
# Maven: Run specific test class
mvn test -Dtest=UserServiceTest

# Maven: Run specific test method
mvn test -Dtest=UserServiceTest#testUserCreation

# Maven: Run tests matching pattern
mvn test -Dtest=*ServiceTest

# Gradle: Run specific test class
gradle test --tests UserServiceTest

# Gradle: Run specific test method
gradle test --tests UserServiceTest.testUserCreation

# Gradle: Run tests matching pattern
gradle test --tests *ServiceTest
```

### Run with Coverage

```bash
# Maven with JaCoCo
mvn test jacoco:report

# Gradle with JaCoCo
gradle test jacocoTestReport
```

### Filter by Custom Environment

```bash
# Skip tests based on environment variable
QUARANTINE_SKIP_TESTS="testUserCreation,testOrderProcessing" mvn test

# Run full test suite including quarantined
INCLUDE_QUARANTINED=1 mvn test
```

## Maven Configuration

### pom.xml

```xml
<project>
    <modelVersion>4.0.0</modelVersion>
    <groupId>com.example</groupId>
    <artifactId>my-app</artifactId>
    <version>1.0.0</version>
    
    <dependencies>
        <!-- JUnit 5 -->
        <dependency>
            <groupId>org.junit.jupiter</groupId>
            <artifactId>junit-jupiter</artifactId>
            <version>5.9.2</version>
            <scope>test</scope>
        </dependency>
        
        <!-- Mockito -->
        <dependency>
            <groupId>org.mockito</groupId>
            <artifactId>mockito-core</artifactId>
            <version>5.2.0</version>
            <scope>test</scope>
        </dependency>
    </dependencies>
    
    <build>
        <plugins>
            <!-- Surefire for running tests -->
            <plugin>
                <groupId>org.apache.maven.plugins</groupId>
                <artifactId>maven-surefire-plugin</artifactId>
                <version>2.22.2</version>
                <configuration>
                    <includes>
                        <include>**/*Test.java</include>
                        <include>**/*Tests.java</include>
                    </includes>
                </configuration>
            </plugin>
            
            <!-- JaCoCo for coverage -->
            <plugin>
                <groupId>org.jacoco</groupId>
                <artifactId>jacoco-maven-plugin</artifactId>
                <version>0.8.8</version>
                <executions>
                    <execution>
                        <goals>
                            <goal>prepare-agent</goal>
                        </goals>
                    </execution>
                    <execution>
                        <id>report</id>
                        <phase>test</phase>
                        <goals>
                            <goal>report</goal>
                        </goals>
                    </execution>
                </executions>
            </plugin>
        </plugins>
    </build>
</project>
```

## Gradle Configuration

### build.gradle

```gradle
plugins {
    id 'java'
    id 'jacoco'
}

repositories {
    mavenCentral()
}

dependencies {
    // JUnit 5
    testImplementation 'org.junit.jupiter:junit-jupiter:5.9.2'
    
    // Mockito
    testImplementation 'org.mockito:mockito-core:5.2.0'
}

test {
    useJUnitPlatform()
    
    // Configure test execution
    testLogging {
        events "passed", "skipped", "failed"
        exceptionFormat "full"
    }
}

// JaCoCo configuration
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
        run: mvn test
      
      # Full test run (include quarantined tests)
      - name: Run full test suite (include quarantined)
        if: github.ref == 'refs/heads/main'
        run: INCLUDE_QUARANTINED=1 mvn test
      
      # Upload coverage
      - name: Upload coverage
        uses: codecov/codecov-action@v3
        with:
          files: ./target/site/jacoco/jacoco.xml
```

### Local Test Execution

```bash
# Default run (skip quarantined)
mvn test

# Full run (include quarantined)
INCLUDE_QUARANTINED=1 mvn test

# Run with coverage
mvn test jacoco:report

# Run specific test
mvn test -Dtest=UserServiceTest#testUserCreation

# Run with verbose output
mvn test -X

# Run with Gradle
gradle test
gradle test --tests UserServiceTest
gradle test jacocoTestReport
```

## Test Organization Best Practices

### File Structure

```
src/
├── main/
│   └── java/
│       └── com/example/
│           ├── user/
│           │   ├── User.java
│           │   └── UserService.java
│           └── order/
│               └── OrderService.java
└── test/
    └── java/
        └── com/example/
            ├── user/
            │   ├── UserServiceTest.java
            │   └── UserFixtures.java
            └── order/
                └── OrderServiceTest.java
```

### Test Fixtures

```java
public class UserFixtures {
    public static User validUser() {
        return new User("John Doe", "john@example.com", 30);
    }
    
    public static User invalidUser() {
        return new User("", "invalid-email", -5);
    }
}

public class UserServiceTest {
    @Test
    public void testCreateUserWithValidData() {
        User user = UserService.create(UserFixtures.validUser());
        assertEquals("John Doe", user.getName());
    }
}
```

### Mocking

```java
import static org.mockito.Mockito.*;

public class UserServiceTest {
    @Mock
    private UserRepository userRepository;
    
    @InjectMocks
    private UserService userService;
    
    @Before
    public void setUp() {
        MockitoAnnotations.openMocks(this);
    }
    
    @Test
    public void testCreateUser() {
        User user = new User("John", "john@example.com");
        when(userRepository.save(user)).thenReturn(user);
        
        User result = userService.create(user);
        
        assertEquals("John", result.getName());
        verify(userRepository).save(user);
    }
}
```

## Handling Async Tests

### CompletableFuture

```java
@Test
public void testAsyncOperation() throws Exception {
    CompletableFuture<String> future = asyncFunction();
    String result = future.get(5, TimeUnit.SECONDS);
    assertEquals("expected", result);
}
```

### Timeout Handling

```java
@Test(timeout = 5000)
public void testWithTimeout() {
    // Test must complete within 5 seconds
    assertTrue(operation() != null);
}
```

## Debugging Test Failures

### Verbose Output

```bash
# Show detailed output
mvn test -X

# Show test names as they run
mvn test -e
```

### Debug Mode

```bash
# Run with debugger
mvn -Dmaven.surefire.debug test

# Or use IDE debugger
# Set breakpoint and run test in debug mode
```

### Logging

```java
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

public class UserServiceTest {
    private static final Logger logger = LoggerFactory.getLogger(UserServiceTest.class);
    
    @Test
    public void testUserCreation() {
        logger.info("Test starting");
        User user = UserService.create("john@example.com");
        logger.debug("User created: {}", user);
        assertNotNull(user);
    }
}
```

## Common Issues and Solutions

### Issue: Test Hangs

**Cause**: Deadlock or infinite loop

**Solution**:
```bash
# Run with timeout
mvn test -Dtest=TestClass -DtestTimeout=30000

# Run single-threaded
mvn test -DthreadCount=1
```

### Issue: Flaky Tests

**Cause**: Race condition or timing dependency

**Solution**:
```java
@Test
public void testFlaky() throws InterruptedException {
    operation();
    Thread.sleep(100); // Add delay
    assertEquals(expected, getState());
}
```

### Issue: Test Pollution

**Cause**: Tests affecting each other

**Solution**:
```java
@Before
public void setUp() {
    // Reset state before each test
    resetDatabase();
}

@After
public void tearDown() {
    // Cleanup after each test
    cleanupResources();
}
```

## Quick Reference

| Task | Command |
|------|---------|
| Run all tests | `mvn test` |
| Run specific test | `mvn test -Dtest=UserServiceTest#testUserCreation` |
| Run with coverage | `mvn test jacoco:report` |
| Run with Gradle | `gradle test` |
| Debug mode | `mvn -Dmaven.surefire.debug test` |
| Verbose output | `mvn test -X` |
| Single-threaded | `mvn test -DthreadCount=1` |
