# Kotlin Gradle Standards

**Command**: Externalize versions. Group dependencies. Use semantic versioning. Enable quality plugins.

## Standards

| Aspect | Requirement | Enforcement |
|--------|-------------|-------------|
| **Version Management** | All versions in gradle.properties | CI fails on hardcoded versions |
| **Dependency Organization** | Grouped with comments, logical order | Code review checks |
| **Plugin Configuration** | Quality plugins (detekt, ktlint) enabled | CI fails on missing plugins |
| **Testing** | JUnit Platform configured, testImplementation used | CI coverage gates |

## Version Management Rules

**Always Externalize**: Store all dependency versions in `gradle.properties`
**Never Hardcode**: Versions directly in build.gradle.kts

## Dependency Organization Rules

**Group with Comments**: Framework, Database, DI, Logging, Utils, Testing
**Order Dependencies**: Framework → Database → DI → Logging → Utils → Testing

## Plugin Requirements

**Always Include**: kotlin("jvm"), detekt, ktlint
**Consider Adding**: serialization, all-open for testing

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "kotlin gradle", "build.gradle.kts", "kotlin build", "gradle kotlin", "kotlin dependencies"

**Build Enforcement**:

- Require version externalization
- Validate dependency grouping
- Ensure quality plugins are configured
- Check semantic versioning usage

## Conditional Loading

**Always Load When**: Setting up Kotlin Gradle builds, configuring dependencies, establishing build standards

**Load When Needed** (trigger keywords in parentheses):

- **Ktor Setup** (ktor, kotlin web): Use Ktor server dependencies pattern
- **Database Setup** (exposed, kotlin orm): Use Exposed ORM dependencies pattern
- **DI Setup** (koin, kotlin injection): Use Koin dependency injection pattern
- **Quality Setup** (lint, detekt, ktlint): Configure quality plugins

## Resources

**Build Patterns**: learning/style-guides/kotlin-gradle.md for detailed patterns and examples

**Related Standards**: [Kotlin Standards](./kotlin-standards.md) | [Quality Standards](./quality-standards.md) | [Language Steering](./language-steering.md)