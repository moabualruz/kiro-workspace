# Test Quarantine System - Quick Start

## 30-Second Overview

The test quarantine system automatically manages failing tests:

1. **Assertion failures** → Always fix (never quarantine)
2. **Structural errors** → Attempt 3 fixes, then quarantine
3. **Quarantine expires** → After 7 days, test retries
4. **Max cycles reached** → After 3 cycles, escalate to humans

## Running Tests

```bash
# Default (skip quarantined tests)
cargo test          # Rust
npm test            # TypeScript
pytest              # Python

# Full (include quarantined tests)
cargo test -- --include-ignored
INCLUDE_QUARANTINED=1 npm test
INCLUDE_QUARANTINED=1 pytest
```

## When a Test Fails

### Step 1: Identify the Failure Type

```
Does the test reach assertions?
├─ YES: Assertion failure → FIX IT (never quarantine)
└─ NO: Structural error → Attempt fixes
```

### Step 2: For Structural Errors

1. Analyze the error (API change? Missing mock? Timeout?)
2. Implement a fix
3. Re-run the test
4. If still failing and attempts remain, repeat
5. If still failing after 3 attempts, system quarantines it

### Step 3: Check Quarantine Status

```bash
cat .kiro/test-quarantine-registry.yaml
```

## Key Files

| File | Purpose |
|------|---------|
| `.kiro/steering/quality-standards.md` | Complete policy (includes test failure handling) |
| `.kiro/config/test-quarantine.toml` | Configuration (thresholds, etc.) |
| `.kiro/test-quarantine-registry.yaml` | Registry of quarantined tests |
| `.kiro/test-frameworks/` | Framework-specific guides |

## Configuration

Edit `.kiro/config/test-quarantine.toml` to adjust:

```toml
attempt_threshold = 3              # Attempts before quarantine
expiration_duration_days = 7       # Days before retry
max_cycles_before_escalation = 3   # Cycles before escalation
```

## Framework Guides

- **Rust**: [best-practices/testing/test-frameworks/rust-cargo.md](../best-practices/testing/test-frameworks/rust-cargo.md)
- **TypeScript/Jest**: [best-practices/testing/test-frameworks/typescript-jest.md](../best-practices/testing/test-frameworks/typescript-jest.md)
- **Python/pytest**: [best-practices/testing/test-frameworks/python-pytest.md](../best-practices/testing/test-frameworks/python-pytest.md)
- **Java/JUnit**: [best-practices/testing/test-frameworks/java-junit.md](../best-practices/testing/test-frameworks/java-junit.md)
- **Kotlin/JUnit**: [best-practices/testing/test-frameworks/kotlin-junit.md](../best-practices/testing/test-frameworks/kotlin-junit.md)
- **Go**: [best-practices/testing/test-frameworks/go-testing.md](../best-practices/testing/test-frameworks/go-testing.md)
- **Dart/Flutter**: [best-practices/testing/test-frameworks/dart-flutter.md](../best-practices/testing/test-frameworks/dart-flutter.md)

## Common Tasks

### Run Specific Test

```bash
cargo test name -- --exact
npm test -- --testNamePattern="name"
pytest tests/test_file.py::name
```

### Debug Test

```bash
RUST_BACKTRACE=1 cargo test
npm test -- --verbose
pytest --pdb
```

### View Quarantined Tests

```bash
cat .kiro/test-quarantine-registry.yaml
```

### Run Full Suite (Including Quarantined)

```bash
cargo test -- --include-ignored
INCLUDE_QUARANTINED=1 npm test
INCLUDE_QUARANTINED=1 pytest
```

## Best Practices

✅ **Do**:
- Fix assertion failures immediately
- Attempt meaningful fixes for structural errors
- Document quarantine reasons
- Review registry regularly
- Use full test runs on main branch

❌ **Don't**:
- Quarantine assertion failures
- Modify test files to disable tests
- Delete tests automatically
- Ignore escalation notifications
- Leave tests quarantined indefinitely

## Escalation

When a test reaches `max_cycles_reached: true`:

1. Check the registry for failure history
2. Review all attempted fixes
3. Create an issue with:
   - Test location
   - Failure history
   - Attempted fixes
   - Root cause analysis
   - Recommended next steps
4. Assign to responsible team

## Need Help?

1. **Policy details**: Read [.kiro/steering/quality-standards.md](./steering/quality-standards.md)
2. **Framework specifics**: Check [.kiro/test-frameworks/](./test-frameworks/)
3. **Configuration**: Edit [.kiro/config/test-quarantine.toml](./config/test-quarantine.toml)
4. **Full setup guide**: See [.kiro/TEST-QUARANTINE-SETUP.md](./TEST-QUARANTINE-SETUP.md)

---

**Quick Links**:
- [Full Setup Guide](./TEST-QUARANTINE-SETUP.md)
- [Policy Document](./steering/quality-standards.md)
- [Framework Guides](./test-frameworks/)
- [Configuration](./config/test-quarantine.toml)
- [Registry](./test-quarantine-registry.yaml)
