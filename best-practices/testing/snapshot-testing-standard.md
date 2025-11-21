# Standard: Snapshot Testing

## Description

Snapshot Testing captures the output of a component or function and compares it against a stored snapshot. It's useful for detecting unintended changes in output.

## Applicability

This standard applies to:

- UI component rendering
- API response formatting
- Report generation
- Data transformation output
- Configuration serialization

## Requirements

1. **Compare Against Snapshots**
   - Capture initial output
   - Compare against stored snapshot
   - Review changes
   - Update snapshots

2. **Review Changes**
   - Manually review snapshot changes
   - Verify intentional changes
   - Reject unintended changes
   - Document changes

3. **Support Updates**
   - Update snapshots when intentional
   - Support snapshot regeneration
   - Version snapshots
   - Track snapshot history

4. **Version Snapshots**
   - Store snapshots in version control
   - Track snapshot changes
   - Support rollback
   - Document snapshot versions

## Implementation

### Step 1: Choose Snapshot Library

- Jest snapshots
- Insta snapshots (Rust)
- Snapbox snapshots (Rust)
- Vitest snapshots

### Step 2: Create Initial Snapshots

Generate initial snapshots for components.

### Step 3: Review Changes

Manually review snapshot changes before updating.

### Step 4: Update Snapshots

Update snapshots when changes are intentional.

## Examples

### Jest Snapshot Test

```typescript
describe('UserCard', () => {
  it('should render user card correctly', () => {
    const user = { id: '1', name: 'John', email: 'john@example.com' };
    const component = render(<UserCard user={user} />);
    
    expect(component).toMatchSnapshot();
  });
});
```

### Insta Snapshot Test (Rust)

```rust
#[test]
fn test_user_serialization() {
    let user = User::new("john@example.com", "John");
    insta::assert_json_snapshot!(user);
}
```

## Related Standards

- [Unit Testing](./unit-testing-standard.md)
- [E2E Testing](./e2e-testing-standard.md)

## Sources

- **Pattern**: Snapshot Testing
- **Extracted from**: 3 workspace documents
- **Industry Standard**: Useful for UI and output testing
- **References**:
  - Jest Snapshot Testing
  - Insta Documentation

## Traceability

**Source Requirements**:
- Requirement 3.2: Generalize patterns into reusable standards
- Requirement 3.3: Convert specific requirements into best practices
- Requirement 3.4: Ensure standards are measurable and actionable

**Related Acceptance Criteria**:
- 3.2.1: Patterns identified and generalized
- 3.3.1: Standards converted to best practices
- 3.4.1: Standards are traceable to source requirements
