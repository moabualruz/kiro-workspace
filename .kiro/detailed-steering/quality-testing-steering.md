# Quality Testing Steering

**Command**: Test all public APIs. Achieve 80% coverage minimum. Use language-native frameworks. 70% unit, 20% integration, 10% E2E.

## Standards

**Testing Framework Requirements**:
- Rust: `cargo test` with property-based testing
- TypeScript: `Jest` with coverage reporting
- Python: `pytest` with fixtures and mocking
- Go: Standard `testing` package with benchmarks
- Java: `JUnit` with Mockito

**Coverage Gates**: 80% minimum, CI fails below threshold.

## Test Requirements

**Always Test**: Public APIs, error handling, business logic, I/O, concurrent code
**Never Test**: Trivial getters, framework boilerplate, third-party code, UI rendering
**Test Types**: Unit (70%), Integration (20%), E2E (10%)

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "test", "testing", "coverage", "unit test", "integration", "e2e"

**Testing Enforcement**:
- Write tests for all new functionality
- Maintain minimum coverage requirements
- Use appropriate testing frameworks
- Integrate testing into CI/CD

## Conditional Loading

**Always Load**: When developing features, setting up projects, establishing quality standards

**Load When Needed** (trigger keywords in parentheses):
- **Unit Testing** (unit test, component test): ../../learning/best-practices/testing/unit-testing-standard.md
- **Integration Testing** (integration, api test): ../../learning/best-practices/testing/integration-testing-standard.md
- **E2E Testing** (e2e, end-to-end, ui test): ../../learning/best-practices/testing/e2e-testing-standard.md
- **Property-Based Testing** (property test, fuzzing): ../../learning/best-practices/testing/property-based-testing-standard.md
- **Language-Specific Testing** (rust, python, typescript, go, java): Load {lang}-testing.md from ../../learning/best-practices/testing/test-frameworks/
- **CI/CD Integration** (CI, coverage, gates): [operations.md](../operations.md) + ../../learning/operations/ci-examples/

## Resources

**Testing Guides**: ../../learning/best-practices/testing/comprehensive-guide.md, ../../learning/best-practices/testing/comprehensive-testing-framework.md
**Test Frameworks**: ../../learning/best-practices/testing/test-frameworks/README.md, ../../learning/best-practices/testing/test-frameworks/rust-cargo.md, ../../learning/best-practices/testing/test-frameworks/typescript-jest.md, ../../learning/best-practices/testing/test-frameworks/python-pytest.md
**Specialized Testing**: ../../learning/best-practices/testing/async-testing-standard.md, ../../learning/best-practices/testing/security-testing-standard.md, ../../learning/best-practices/testing/performance-testing-standard.md