# Test Framework Guides

**⚠️ AI Agent Use Only**: These guides are designed for AI agents implementing test quarantine and filtering mechanisms. Developers should refer to the main testing strategies guide.

This directory contains comprehensive guides for implementing test skipping, filtering, and quarantine mechanisms across all testing frameworks used in the workspace.

## Quick Navigation

### By Framework

- **Rust (Cargo)**: [rust-cargo.md](./rust-cargo.md)
  - Built-in test framework
  - Supports unit, integration, and doc tests
  - Used in: `automation/`, `projects/rust-*`

- **TypeScript/Node.js (Jest/Vitest)**: [typescript-jest.md](./typescript-jest.md)
  - Jest and Vitest test runners
  - Supports unit and integration tests
  - Used in: `boilerplates/typescript-*`, `boilerplates/sveltekit-*`

- **Python (pytest)**: [python-pytest.md](./python-pytest.md)
  - pytest test framework
  - Supports unit, integration, and functional tests
  - Used in: Python projects

- **Java (JUnit/Maven/Gradle)**: [java-junit.md](./java-junit.md)
  - JUnit 4/5 test framework
  - Maven and Gradle build tools
  - Used in: `boilerplates/java-*`

- **Kotlin (JUnit/Gradle)**: [kotlin-junit.md](./kotlin-junit.md)
  - JUnit 4/5 test framework
  - Gradle build tool
  - Used in: `boilerplates/kotlin-*`

- **Dart/Flutter (test)**: [dart-flutter.md](./dart-flutter.md)
  - Dart test framework
  - Flutter integration testing
  - Used in: `boilerplates/flutter-*`

### By Topic

- **Test Skipping Mechanisms**: See "Test Skipping Mechanisms" section in each framework guide
- **Differentiating Failures**: See "Differentiating Assertion Failures vs Structural Errors" in each guide
- **Test Filtering**: See "Test Filtering" section in each guide
- **CI/CD Integration**: See "CI/CD Integration" section in each guide
- **Debugging**: See "Debugging Test Failures" section in each guide

## Framework Overview

| Framework | Language | Status | Guide |
|-----------|----------|--------|-------|
| Cargo | Rust | ✅ Documented | [rust-cargo.md](./rust-cargo.md) |
| Jest/Vitest | TypeScript/Node.js | ✅ Documented | [typescript-jest.md](./typescript-jest.md) |
| pytest | Python | ✅ Documented | [python-pytest.md](./python-pytest.md) |
| JUnit/Maven/Gradle | Java | ✅ Documented | [java-junit.md](./java-junit.md) |
| JUnit/Gradle | Kotlin | ✅ Documented | [kotlin-junit.md](./kotlin-junit.md) |
| test/Flutter | Dart | ✅ Documented | [dart-flutter.md](./dart-flutter.md) |

## Key Concepts

### Assertion Failure vs Structural Error

**Assertion Failure**: Test executes but assertion condition fails
- Example: Expected `"John"` but got `"Jane"`
- Action: Always fix the code or test logic
- Never quarantine

**Structural Error**: Test fails before reaching assertions
- Example: Import error, missing mock, timeout
- Action: Attempt fixes, then quarantine if persistent
- Can be temporarily quarantined

### Quarantine Mechanism

Tests that fail due to structural errors can be temporarily quarantined:

1. Attempt up to 3 meaningful fixes (configurable)
2. If still failing, add to quarantine registry
3. Test is skipped in default runs
4. After 7 days (configurable), test expires and retries
5. If still failing, enters new quarantine cycle
6. After 3 cycles (configurable), escalate to human review

### Test Run Types

**Default Test Run**:
- Skips quarantined tests
- Used for development and pull requests
- Fast feedback loop

**Full Test Run**:
- Includes all tests (including quarantined)
- Used for main branch and releases
- Detects regressions in quarantined tests

## Implementation Patterns

### Pattern 1: Environment Variable Filtering

Skip tests based on environment variables without modifying test files:

```bash
# Skip specific tests
QUARANTINE_SKIP_TESTS="test_user_creation,test_order_processing" npm test

# Run full suite including quarantined
INCLUDE_QUARANTINED=1 npm test
```

**Recommended for**: Quarantine system

### Pattern 2: Test Name Patterns

Filter tests by name pattern:

```bash
# Run tests matching pattern
pytest -k "user"

# Run tests NOT matching pattern
npm test -- --testNamePattern="!slow"
```

**Recommended for**: Ad-hoc filtering

### Pattern 3: Custom Markers/Tags

Organize tests with custom markers:

```bash
# Run only slow tests
pytest -m slow

# Run all except slow tests
pytest -m "not slow"
```

**Recommended for**: Test organization

## Configuration

Test failure handling is configured in:

- **Policy**: [.kiro/steering/test-failure-handling.md](../../steering/test-failure-handling.md)
- **Configuration**: [.kiro/config/test-quarantine.toml](../../config/test-quarantine.toml)
- **Registry**: [.kiro/test-quarantine-registry.yaml](../../test-quarantine-registry.yaml)

## Common Tasks

### Run Default Tests (Skip Quarantined)

```bash
# Rust
cargo test

# TypeScript/Node.js
npm test

# Python
pytest

# Java
mvn test

# Kotlin
gradle test

# Dart/Flutter
flutter test
```

### Run Full Tests (Include Quarantined)

```bash
# Rust
cargo test -- --include-ignored

# TypeScript/Node.js
INCLUDE_QUARANTINED=1 npm test

# Python
INCLUDE_QUARANTINED=1 pytest

# Java
mvn test -DincludeQuarantined=true

# Kotlin
gradle test -PincludeQuarantined=true

# Dart/Flutter
flutter test --include-quarantined
```

### Run Specific Test

```bash
# Rust
cargo test test_name -- --exact

# TypeScript/Node.js
npm test -- --testNamePattern="test_name"

# Python
pytest tests/test_file.py::test_name

# Java
mvn test -Dtest=TestClass#testMethod

# Kotlin
gradle test --tests TestClass.testMethod

# Dart/Flutter
flutter test --name "test_name"
```

### Run with Coverage

```bash
# Rust
cargo tarpaulin

# TypeScript/Node.js
npm test -- --coverage

# Python
pytest --cov=src

# Java
mvn test jacoco:report

# Kotlin
gradle test jacocoTestReport

# Dart/Flutter
flutter test --coverage
```

### Debug Test Failure

```bash
# Rust
RUST_BACKTRACE=1 cargo test test_name -- --nocapture

# TypeScript/Node.js
node --inspect-brk node_modules/.bin/jest --runInBand

# Python
pytest --pdb tests/test_file.py::test_name

# Java
mvn test -Dtest=TestClass#testMethod -X

# Kotlin
gradle test --debug-jvm

# Dart/Flutter
flutter test --verbose
```

## Best Practices

### Do

- ✅ Fix assertion failures immediately
- ✅ Attempt meaningful fixes for structural errors
- ✅ Document the reason for quarantine clearly
- ✅ Review quarantine registry regularly
- ✅ Use full test runs to detect regressions
- ✅ Escalate tests that exceed max cycles

### Don't

- ❌ Quarantine assertion failures
- ❌ Modify test files to disable tests
- ❌ Delete tests automatically
- ❌ Ignore max_cycles_reached escalations
- ❌ Leave tests quarantined indefinitely

## Troubleshooting

### Test Hangs

**Cause**: Deadlock or infinite loop

**Solution**:
- Run with timeout: `pytest --timeout=30`
- Run single-threaded: `cargo test -- --test-threads=1`
- Check for blocking operations

### Flaky Tests

**Cause**: Race condition or timing dependency

**Solution**:
- Add synchronization or delays
- Use retry mechanisms
- Isolate test state

### Test Pollution

**Cause**: Tests affecting each other

**Solution**:
- Reset state in setup/teardown
- Use isolated fixtures
- Run tests in separate processes

## Related Documentation

- **Test Failure Handling Policy**: [.kiro/steering/test-failure-handling.md](../../steering/test-failure-handling.md)
- **Testing Strategies**: [.kiro/steering/testing-strategies.md](../../steering/testing-strategies.md)
- **Code Quality Standards**: [.kiro/steering/code-quality-standards.md](../../steering/code-quality-standards.md)

## Contributing

When adding support for a new test framework:

1. Create a new guide file: `<language>-<framework>.md`
2. Follow the structure of existing guides
3. Include all sections: Overview, Skipping, Differentiation, Filtering, Configuration, CI/CD, Organization, Debugging, Issues, Quick Reference
4. Add framework to this README
5. Update configuration to support the framework

## Version History

- **v1.0.0** (2024-11-21): Initial framework guides for Rust, TypeScript/Jest, Python/pytest, Java, Kotlin, Dart/Flutter
