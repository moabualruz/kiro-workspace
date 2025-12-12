# Standard: Unit Testing

## Description

Unit Testing is the practice of testing individual components or functions in isolation to verify they work correctly. Unit tests are fast, focused, and provide immediate feedback during development.

## Applicability

This standard applies to:

- All projects
- Business logic and domain models
- Utility functions and helpers
- Service layer implementations
- Any code with testable behavior

## Requirements

1. **Test Individual Components**
   - Test functions and methods in isolation
   - Mock external dependencies
   - Verify single responsibility
   - Test one behavior per test

2. **Achieve 80%+ Coverage**
   - Cover happy paths
   - Cover error cases
   - Cover edge cases
   - Avoid testing framework code

3. **Use Fast Execution**
   - Tests should run in milliseconds
   - No external I/O
   - No database access
   - No network calls

4. **Isolate Dependencies**
   - Mock external services
   - Use test doubles
   - Avoid integration
   - Support parallel execution

## Implementation

### Step 1: Choose Testing Framework

- TypeScript/JavaScript: Jest, Vitest, Mocha
- Python: pytest, unittest
- Rust: cargo test
- Go: testing package
- Kotlin: JUnit, Kotest

### Step 2: Write Test Fixtures

Create reusable test data and setup.

### Step 3: Implement Mocking

Mock external dependencies to isolate the unit under test.

### Step 4: Organize Tests

- Co-locate tests with source code
- Use descriptive test names
- Group related tests
- Support parallel execution

## Examples

### TypeScript/Jest Unit Test

```typescript
describe('UserService', () => {
  let userService: UserService;
  let userRepository: jest.Mocked<UserRepository>;

  beforeEach(() => {
    userRepository = {
      findById: jest.fn(),
      save: jest.fn(),
    } as any;
    userService = new UserService(userRepository);
  });

  describe('createUser', () => {
    it('should create a user with valid email and name', async () => {
      const user = await userService.createUser('user@example.com', 'John');
      
      expect(user.email).toBe('user@example.com');
      expect(user.name).toBe('John');
      expect(userRepository.save).toHaveBeenCalledWith(user);
    });

    it('should throw error for invalid email', async () => {
      await expect(
        userService.createUser('invalid-email', 'John')
      ).rejects.toThrow('Invalid email');
    });
  });
});
```

### Python/pytest Unit Test

```python
import pytest
from unittest.mock import Mock

class TestUserService:
    @pytest.fixture
    def user_repository(self):
        return Mock()

    @pytest.fixture
    def user_service(self, user_repository):
        return UserService(user_repository)

    def test_create_user_with_valid_data(self, user_service, user_repository):
        user = user_service.create_user('user@example.com', 'John')
        
        assert user.email == 'user@example.com'
        assert user.name == 'John'
        user_repository.save.assert_called_once_with(user)

    def test_create_user_with_invalid_email(self, user_service):
        with pytest.raises(ValueError, match='Invalid email'):
            user_service.create_user('invalid-email', 'John')
```

## Related Standards

- [Integration Testing](./integration-testing-standard.md)
- [Property-Based Testing](./property-based-testing-standard.md)

## Sources

- **Pattern**: Unit Testing (XP Practices)
- **Extracted from**: 8 workspace documents
- **Industry Standard**: Fundamental testing practice
- **References**:
  - Test Driven Development by Kent Beck
  - Working Effectively with Legacy Code by Michael Feathers

## Traceability

**Source Requirements**:
- Requirement 3.2: Generalize patterns into reusable standards
- Requirement 3.3: Convert specific requirements into best practices
- Requirement 3.4: Ensure standards are measurable and actionable

**Related Acceptance Criteria**:
- 3.2.1: Patterns identified and generalized
- 3.3.1: Standards converted to best practices
- 3.4.1: Standards are traceable to source requirements
