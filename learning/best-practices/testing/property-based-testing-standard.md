# Standard: Property-Based Testing

## Description

Property-Based Testing is a testing approach where you specify properties that should hold true for all valid inputs. The testing framework generates random inputs to verify these properties.

## Applicability

This standard applies to:

- Core logic and algorithms
- Data transformation functions
- Validation logic
- Mathematical operations
- Complex business rules

## Requirements

1. **Test Universal Properties**
   - Specify properties that should always hold
   - Test across many random inputs
   - Verify invariants
   - Test edge cases

2. **Generate Random Inputs**
   - Use property-based testing frameworks
   - Generate valid inputs
   - Support custom generators
   - Handle edge cases

3. **Verify Invariants**
   - Test properties that should always be true
   - Verify round-trip properties
   - Test idempotence
   - Verify metamorphic properties

4. **Shrink Failing Examples**
   - Reduce failing examples to minimal cases
   - Provide clear error messages
   - Support debugging
   - Enable reproduction

## Implementation

### Step 1: Choose PBT Framework

- Rust: proptest, quickcheck
- Python: Hypothesis
- JavaScript: fast-check
- Go: gopter

### Step 2: Define Properties

Specify properties that should hold for all valid inputs.

### Step 3: Implement Generators

Create generators for valid inputs.

### Step 4: Configure Shrinking

Configure how failing examples are shrunk.

## Examples

### Rust/proptest Property Test

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn test_user_email_validation(email in ".*@.*\\..*") {
        let result = User::new(&email, "John");
        prop_assert!(result.is_ok());
    }

    #[test]
    fn test_user_creation_round_trip(
        email in ".*@.*\\..*",
        name in "[a-zA-Z ]{1,100}"
    ) {
        let user = User::new(&email, &name).unwrap();
        assert_eq!(user.email, email);
        assert_eq!(user.name, name);
    }
}
```

### Python/Hypothesis Property Test

```python
from hypothesis import given, strategies as st

class TestUserService:
    @given(
        email=st.emails(),
        name=st.text(min_size=1, max_size=100)
    )
    def test_create_user_with_valid_data(self, email, name):
        user = UserService.create_user(email, name)
        assert user.email == email
        assert user.name == name

    @given(
        email=st.emails(),
        name=st.text(min_size=1, max_size=100)
    )
    def test_user_serialization_round_trip(self, email, name):
        user = User(email, name)
        serialized = user.to_dict()
        deserialized = User.from_dict(serialized)
        assert deserialized.email == user.email
        assert deserialized.name == user.name
```

## Related Standards

- [Unit Testing](./unit-testing-standard.md)
- [Integration Testing](./integration-testing-standard.md)

## Sources

- **Pattern**: Property-Based Testing
- **Extracted from**: 5 workspace documents
- **Industry Standard**: Recommended for critical logic
- **References**:
  - Property-Based Testing with PropTest by Alastair Pharo
  - Hypothesis Documentation

## Traceability

**Source Requirements**:
- Requirement 3.2: Generalize patterns into reusable standards
- Requirement 3.3: Convert specific requirements into best practices
- Requirement 3.4: Ensure standards are measurable and actionable

**Related Acceptance Criteria**:
- 3.2.1: Patterns identified and generalized
- 3.3.1: Standards converted to best practices
- 3.4.1: Standards are traceable to source requirements
