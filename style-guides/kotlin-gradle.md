# Kotlin Gradle Build File Style Guide

## Version Management

### Externalize Versions

✅ **DO**: Store all dependency versions in `gradle.properties`

```kotlin
// gradle.properties
ktor_version=3.0.1
kotlin_version=2.0.21
exposed_version=0.56.0

// build.gradle.kts
val ktor_version: String by project
implementation("io.ktor:ktor-server-core-jvm:$ktor_version")
```

❌ **DON'T**: Hardcode versions in build.gradle.kts

```kotlin
implementation("io.ktor:ktor-server-core-jvm:3.0.1")
```

### Version Variable Naming

- Use snake_case for version variables: `ktor_version`, `kotlin_version`
- Match the library name: `exposed_version` for Exposed ORM

## Dependency Organization

### Group Dependencies with Comments

```kotlin
dependencies {
    // Ktor Server
    implementation("io.ktor:ktor-server-core-jvm")
    implementation("io.ktor:ktor-server-netty-jvm")
    
    // Database
    implementation("org.jetbrains.exposed:exposed-core:$exposed_version")
    implementation("org.postgresql:postgresql:$postgres_version")
    
    // Testing
    testImplementation("io.ktor:ktor-server-test-host-jvm")
}
```

### Dependency Order

1. Framework/Server dependencies
2. ORM/Database dependencies
3. Dependency Injection
4. Logging
5. Utilities
6. Testing dependencies (use `testImplementation`)

## Plugin Configuration

### Plugin Declaration

```kotlin
plugins {
    kotlin("jvm") version "2.0.21"
    id("io.ktor.plugin") version "3.0.1"
    id("org.jetbrains.kotlin.plugin.serialization") version "2.0.21"
}
```

### Recommended Plugins for Code Quality

```kotlin
plugins {
    // ... existing plugins
    id("io.gitlab.arturbosch.detekt") version "1.23.4"
    id("org.jlleitschuh.gradle.ktlint") version "12.0.3"
}
```

## Application Configuration

### Main Class

```kotlin
application {
    mainClass.set("com.example.ApplicationKt")
    
    val isDevelopment: Boolean = project.ext.has("development")
    applicationDefaultJvmArgs = listOf("-Dio.ktor.development=$isDevelopment")
}
```

## Testing Configuration

### JUnit Platform

```kotlin
tasks.test {
    useJUnitPlatform()
}
```

### Test Dependencies

- Use `testImplementation` for test-only dependencies
- Include in-memory database (H2) for integration tests
- Include mocking library (MockK)

## Repository Configuration

### Maven Central

```kotlin
repositories {
    mavenCentral()
}
```

## Project Metadata

### Group and Version

```kotlin
group = "com.example"
version = "0.0.1"
```

Use semantic versioning: MAJOR.MINOR.PATCH

## Best Practices

1. **Consistency**: Keep version management consistent across all dependencies
2. **Comments**: Add comments to group related dependencies
3. **Order**: Maintain logical ordering of dependencies
4. **Testing**: Always configure test framework (JUnit Platform for Kotlin)
5. **Linting**: Consider adding detekt or ktlint for code quality
6. **Wrapper**: Include Gradle wrapper for reproducible builds

## Common Patterns

### Ktor Server Setup

```kotlin
dependencies {
    implementation("io.ktor:ktor-server-core-jvm")
    implementation("io.ktor:ktor-server-netty-jvm")
    implementation("io.ktor:ktor-server-content-negotiation-jvm")
    implementation("io.ktor:ktor-serialization-kotlinx-json-jvm")
}
```

### Exposed ORM Setup

```kotlin
dependencies {
    implementation("org.jetbrains.exposed:exposed-core:$exposed_version")
    implementation("org.jetbrains.exposed:exposed-dao:$exposed_version")
    implementation("org.jetbrains.exposed:exposed-jdbc:$exposed_version")
    implementation("org.jetbrains.exposed:exposed-kotlin-datetime:$exposed_version")
}
```

### Koin Dependency Injection

```kotlin
dependencies {
    implementation("io.insert-koin:koin-ktor:$koin_version")
    implementation("io.insert-koin:koin-logger-slf4j:$koin_version")
    testImplementation("io.insert-koin:koin-test:$koin_version")
}
```

## Validation

Run Gradle validation:

```bash
./gradlew tasks --dry-run
```

Check for dependency updates:

```bash
./gradlew dependencyUpdates
```
