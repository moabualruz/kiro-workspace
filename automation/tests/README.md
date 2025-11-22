# Tests Directory Organization

This directory contains all test files for the automation project, organized to mirror the source code structure in `src/`.

## Directory Structure

```
tests/
├── cli/                    # Tests for CLI module (src/cli/)
├── commands/               # Tests for commands module (src/commands/)
├── core/                   # Tests for core module (src/core/)
├── infrastructure/         # Tests for infrastructure module (src/infrastructure/)
├── utils/                  # Tests for utils module (src/utils/)
├── common/                 # Shared test utilities and helpers
├── fixtures/               # Test data and fixtures
├── snapshots/              # Snapshot test data
└── [integration tests]     # Integration and E2E tests at root level
```

## Test Organization Principles

### 1. Mirror Source Structure

Each module in `src/` has a corresponding directory in `tests/`:

- `src/cli/` → `tests/cli/`
- `src/commands/` → `tests/commands/`
- `src/core/` → `tests/core/`
- `src/infrastructure/` → `tests/infrastructure/`
- `src/utils/` → `tests/utils/`

### 2. Test File Naming

Test files follow these naming conventions:

- **Unit Tests**: `{module}_unit_tests.rs`
- **Integration Tests**: `{module}_integration_tests.rs`
- **Property Tests**: `{module}_property_tests.rs`
- **E2E Tests**: `{module}_e2e_tests.rs`

### 3. Test Types

#### Unit Tests
- Test individual functions and components in isolation
- Located in module-specific subdirectories
- Use mocks for external dependencies
- Fast execution (< 100ms per test)

#### Integration Tests
- Test interactions between components
- Located in module-specific subdirectories
- Use real dependencies where possible
- Moderate execution time (< 5s per test)

#### Property-Based Tests
- Test universal properties across many inputs
- Use proptest or quickcheck frameworks
- Validate correctness properties
- Located in module-specific subdirectories

#### E2E Tests
- Test complete workflows from user perspective
- Located at root level or in specific feature directories
- Full system deployment
- Slow execution (10s+ per test)

### 4. Shared Test Utilities

**common/** - Shared test helpers and utilities:
- Test database setup
- Mock factories
- Common assertions
- Test fixtures

**fixtures/** - Test data:
- JSON fixtures
- Sample data
- Configuration examples

**snapshots/** - Snapshot test data:
- Expected outputs
- Serialized objects
- Regression test data

## Running Tests

### Run All Tests
```bash
cargo test --all
```

### Run Tests for Specific Module
```bash
cargo test --test cli_*
cargo test --test commands_*
cargo test --test core_*
```

### Run Specific Test Type
```bash
# Unit tests only
cargo test --lib

# Integration tests only
cargo test --test '*'

# Property tests
cargo test --test '*_property_tests'
```

### Run with Output
```bash
cargo test -- --nocapture
```

### Run Single Test
```bash
cargo test test_name -- --exact
```

## Test Coverage

Target coverage goals:

- **Unit Tests**: 80%+ coverage for business logic
- **Integration Tests**: 60%+ coverage for integration points
- **Overall**: 75%+ total coverage

Generate coverage report:
```bash
cargo tarpaulin --out Html
```

## Adding New Tests

When adding a new module to `src/`:

1. Create corresponding directory in `tests/`
2. Create test files following naming conventions
3. Add tests for public API
4. Add integration tests for module interactions
5. Update this README if adding new test categories

## Test Maintenance

- Review and update tests when code changes
- Remove obsolete tests
- Keep test data current
- Maintain test documentation
- Monitor test execution time

## See Also

- [Testing Strategies](../../best-practices/testing/testing-strategy.md)
- [Rust Testing Guide](../../testing/rust/)
- [Property-Based Testing](../../knowledge-base/testing/property-based-testing.md)
