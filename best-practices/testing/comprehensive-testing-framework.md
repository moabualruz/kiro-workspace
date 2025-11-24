# Comprehensive Testing Framework

**Last Updated**: November 2025  
**Research Sources**: Jest 2025, Vitest, insta, pytest best practices, snapshot testing patterns

---

## Overview

This framework provides comprehensive testing guidance across all languages and platforms, covering unit tests, integration tests, snapshot testing, and approval workflows.

**Core Principle**: Testing is not optional—it's essential for code quality, confidence, and maintainability.

---

## Table of Contents

1. [Testing Pyramid](#testing-pyramid)
2. [Test Organization](#test-organization)
3. [Snapshot Testing](#snapshot-testing)
4. [Approval Workflows](#approval-workflows)
5. [Test Extraction](#test-extraction)
6. [Language-Specific Implementations](#language-specific-implementations)
7. [Related Resources](#related-resources)

---

## Testing Pyramid

### Level 1: Unit Tests (70%)

**Purpose**: Test individual components in isolation

**Characteristics**:
- Fast execution (< 100ms per test)
- No external dependencies
- High code coverage (80%+)
- Test single responsibility

**When to Write**:
- ✅ Business logic
- ✅ Domain models
- ✅ Utility functions
- ✅ Validation logic
- ✅ Calculations and algorithms

**When to Skip**:
- ❌ Simple getters/setters
- ❌ Framework code
- ❌ Configuration files
- ❌ Trivial mappings

---

### Level 2: Integration Tests (20%)

**Purpose**: Test component interactions

**Characteristics**:
- Moderate execution time (< 5s per test)
- Real dependencies (database, message queue)
- Test integration points
- Verify contracts

**When to Write**:
- ✅ Repository implementations
- ✅ API endpoints
- ✅ Message handlers
- ✅ External service integrations
- ✅ Database queries

---

### Level 3: End-to-End Tests (10%)

**Purpose**: Test complete user workflows

**Characteristics**:
- Slow execution (10s+ per test)
- Full system deployment
- User perspective
- Critical paths only

**When to Write**:
- ✅ Critical user journeys
- ✅ Payment flows
- ✅ Authentication flows
- ✅ Data migration paths

---

## Test Organization

### Directory Structure

```
projects/my-api/
├── src/
│   ├── domain/
│   │   ├── entities/
│   │   │   ├── user.entity.ts
│   │   │   └── user.entity.spec.ts      # Unit tests
│   │   └── services/
│   │       ├── user.service.ts
│   │       └── user.service.spec.ts
│   └── infrastructure/
│       ├── repositories/
│       │   ├── user.repository.ts
│       │   └── user.repository.integration.spec.ts  # Integration tests
│       └── api/
│           ├── user.controller.ts
│           └── user.controller.integration.spec.ts
└── tests/
    ├── e2e/
    │   └── user-registration.e2e.spec.ts  # E2E tests
    ├── fixtures/
    │   └── user.fixtures.ts
    └── helpers/
        └── test-database.ts
```

### Naming Conventions

- **Unit Tests**: `*.spec.ts`, `*_test.rs`, `*_test.py`
- **Integration Tests**: `*.integration.spec.ts`, `*_integration_test.go`
- **E2E Tests**: `*.e2e.spec.ts`, `*_e2e_test.go`
- **Fixtures**: `*.fixtures.ts`, `*_fixtures.py`
- **Helpers**: `test-*.ts`, `test_*.py`

---

## Snapshot Testing

Snapshot testing captures output and compares against reference snapshots.

### When to Use Snapshots

**Good Use Cases**:
- ✅ CLI output verification
- ✅ API response validation
- ✅ Generated file content
- ✅ Error message formatting
- ✅ Configuration output

**Bad Use Cases**:
- ❌ Large components (>500 lines)
- ❌ Frequently changing output
- ❌ Non-deterministic output
- ❌ Sensitive data

### Snapshot Testing Tools

**TypeScript/JavaScript**:
- Jest (built-in)
- Vitest (built-in)
- insta (Rust-inspired)

**Python**:
- pytest-insta
- syrupy

**Rust**:
- insta
- snapbox

**Go**:
- cupaloy
- go-snapshot

### Implementation Examples

**TypeScript/Jest**:
```typescript
describe('UserService', () => {
    it('should format user response', () => {
        const user = { id: '123', name: 'John', email: 'john@example.com' };
        const formatted = formatUserResponse(user);
        
        expect(formatted).toMatchSnapshot();
    });
});

// Snapshot file: __snapshots__/user.service.spec.ts.snap
// exports[`UserService should format user response 1`] = `
// {
//   "id": "123",
//   "name": "John",
//   "email": "john@example.com",
//   "createdAt": "2025-11-24T10:30:00Z"
// }
// `;
```

**Python/pytest-insta**:
```python
def test_format_user_response(snapshot):
    user = {'id': '123', 'name': 'John', 'email': 'john@example.com'}
    formatted = format_user_response(user)
    
    assert formatted == snapshot
```

**Rust/insta**:
```rust
#[test]
fn test_format_user_response() {
    let user = User {
        id: "123".to_string(),
        name: "John".to_string(),
        email: "john@example.com".to_string(),
    };
    let formatted = format_user_response(&user);
    
    insta::assert_json_snapshot!(formatted);
}
```

### Snapshot Normalization

Normalize volatile data before comparison:

**TypeScript/Jest**:
```typescript
expect(response).toMatchSnapshot({
    timestamp: expect.any(String),
    id: expect.any(String),
    duration_ms: expect.any(Number)
});
```

**Python/pytest-insta**:
```python
def test_with_normalization(snapshot):
    response = get_response()
    
    # Normalize volatile data
    response['timestamp'] = '<timestamp>'
    response['id'] = '<id>'
    
    assert response == snapshot
```

**Rust/insta**:
```rust
#[test]
fn test_with_normalization() {
    let response = get_response();
    
    insta::assert_json_snapshot!(response, {
        ".timestamp" => "<timestamp>",
        ".id" => "<id>"
    });
}
```

---

## Approval Workflows

### Snapshot Review Process

1. **Run Tests**: Execute test suite
2. **Review Diffs**: Examine snapshot changes
3. **Approve/Reject**: Accept or reject changes
4. **Commit**: Version control snapshots

### Tools for Approval

**TypeScript/Jest**:
```bash
# Update all snapshots
npm test -- -u

# Update specific snapshot
npm test -- user.service.spec.ts -u
```

**Python/pytest-insta**:
```bash
# Review and approve snapshots
pytest --snapshot-update

# Interactive review
pytest --snapshot-review
```

**Rust/insta**:
```bash
# Review snapshots
cargo insta review

# Accept all
cargo insta accept
```

### CI/CD Integration

**GitHub Actions Example**:
```yaml
name: Tests

on: [push, pull_request]

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      
      - name: Run tests
        run: npm test
      
      - name: Check for snapshot changes
        run: |
          if [ -n "$(git status --porcelain)" ]; then
            echo "Snapshot changes detected. Please review and commit."
            git diff
            exit 1
          fi
```

---

## Test Extraction

### Extracting Inline Tests

**Before** (inline tests):
```typescript
// user.service.ts
export class UserService {
    createUser(name: string): User {
        return { id: uuid(), name };
    }
}

// Inline tests
describe('UserService', () => {
    it('should create user', () => {
        const service = new UserService();
        const user = service.createUser('John');
        expect(user.name).toBe('John');
    });
});
```

**After** (extracted tests):
```typescript
// src/domain/services/user.service.ts
export class UserService {
    createUser(name: string): User {
        return { id: uuid(), name };
    }
}

// tests/domain/services/user.service.spec.ts
import { UserService } from '../../../src/domain/services/user.service';

describe('UserService', () => {
    it('should create user', () => {
        const service = new UserService();
        const user = service.createUser('John');
        expect(user.name).toBe('John');
    });
});
```

### Extraction Process

1. **Identify inline tests**: Find `#[cfg(test)]` blocks or test files
2. **Create test files**: Create corresponding test files in `tests/` directory
3. **Move tests**: Copy test code to new files
4. **Update imports**: Fix import paths
5. **Remove inline tests**: Delete `#[cfg(test)]` blocks
6. **Verify**: Run tests to ensure they still pass

### Verification After Extraction

```bash
# Run all tests
npm test

# Run specific test file
npm test user.service.spec.ts

# Run with coverage
npm test -- --coverage

# Run in watch mode
npm test -- --watch
```

---

## Language-Specific Implementations

### TypeScript/Jest

**Setup**:
```bash
npm install --save-dev jest @types/jest ts-jest
```

**Configuration**:
```javascript
// jest.config.js
module.exports = {
    preset: 'ts-jest',
    testEnvironment: 'node',
    testMatch: ['**/*.spec.ts'],
    collectCoverageFrom: ['src/**/*.ts'],
    coverageThreshold: {
        global: {
            branches: 80,
            functions: 80,
            lines: 80,
            statements: 80
        }
    }
};
```

**Example Test**:
```typescript
describe('UserService', () => {
    let service: UserService;
    
    beforeEach(() => {
        service = new UserService();
    });
    
    it('should create user', () => {
        const user = service.createUser('John');
        expect(user.name).toBe('John');
    });
    
    it('should match snapshot', () => {
        const user = service.createUser('John');
        expect(user).toMatchSnapshot();
    });
});
```

### Python/pytest

**Setup**:
```bash
pip install pytest pytest-cov pytest-insta
```

**Configuration**:
```ini
# pytest.ini
[pytest]
testpaths = tests
python_files = test_*.py
python_classes = Test*
python_functions = test_*
addopts = --cov=src --cov-report=html
```

**Example Test**:
```python
import pytest
from src.domain.services.user_service import UserService

class TestUserService:
    @pytest.fixture
    def service(self):
        return UserService()
    
    def test_create_user(self, service):
        user = service.create_user('John')
        assert user.name == 'John'
    
    def test_match_snapshot(self, service, snapshot):
        user = service.create_user('John')
        assert user == snapshot
```

### Rust/cargo test

**Setup**:
```bash
cargo add --dev insta
```

**Configuration**:
```toml
# Cargo.toml
[dev-dependencies]
insta = { version = "1.32", features = ["redactions"] }
```

**Example Test**:
```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_create_user() {
        let service = UserService::new();
        let user = service.create_user("John");
        assert_eq!(user.name, "John");
    }
    
    #[test]
    fn test_match_snapshot() {
        let service = UserService::new();
        let user = service.create_user("John");
        insta::assert_json_snapshot!(user);
    }
}
```

### Go/testing

**Example Test**:
```go
package services

import (
    "testing"
)

func TestCreateUser(t *testing.T) {
    service := NewUserService()
    user := service.CreateUser("John")
    
    if user.Name != "John" {
        t.Errorf("Expected name 'John', got '%s'", user.Name)
    }
}
```

---

## Related Resources

### Workspace Steering Rules
- [quality-standards.md](.kiro/steering/quality-standards.md) - Quality standards and testing guidance

### Workspace Specs
- [automation-refactor/F1](.kiro/specs/automation-refactor/milestones/m1-restructuring/features/f1-test-extraction/tasks.md) - Test extraction
- [regression-testing-system](.kiro/specs/regression-testing-system/requirements.md) - Snapshot testing
- [rust-cli-guide](.kiro/specs/rust-cli-guide/requirements.md) - CLI testing

### External Resources
- [Jest Documentation](https://jestjs.io/docs/snapshot-testing)
- [Vitest Snapshot Testing](https://vitest.dev/guide/snapshot)
- [insta Documentation](https://insta.rs/)
- [pytest Documentation](https://docs.pytest.org/)

---

## Summary

Implement testing systematically:

1. **Unit Tests**: Fast, isolated, high coverage
2. **Integration Tests**: Real dependencies, integration points
3. **E2E Tests**: Critical user journeys only
4. **Snapshots**: Output verification with approval workflows
5. **Organization**: Clear directory structure and naming
6. **Extraction**: Move inline tests to separate files
7. **CI/CD**: Automate testing in pipelines

Use language-specific testing frameworks and tools, but follow consistent patterns across all languages.
