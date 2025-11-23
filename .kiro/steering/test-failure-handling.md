# Test Failure Handling Policy

## Overview

This policy establishes a systematic approach to managing failing tests across the workspace. The goal is to maintain high development velocity while preserving test coverage and ensuring persistent structural failures don't block progress.

The policy distinguishes between **assertion failures** (logical/behavioral issues that must be fixed) and **structural errors** (environmental/infrastructure issues that can be temporarily quarantined). It provides automated quarantine mechanisms with expiration and escalation to prevent tests from being permanently suppressed.

## Core Principle

**Assertion failures must always be fixed. Structural errors can be temporarily quarantined with automatic expiration and escalation.**

## Definitions

### Assertion Failure

A test failure where the test logic executes but the assertion condition is not met. Examples:

- Expected value `"John"` but got `"Jane"`
- Expected array length 5 but got 3
- Expected exception `UserNotFound` but got `ValidationError`
- Expected HTTP status 200 but got 404

**Action**: Always fix the code or test. Never quarantine.

### Structural Error

A test failure caused by infrastructure, environment, or framework issues that prevent the test from executing properly. Examples:

- Changed API, interface, or method signature
- Missing mocks or dependency injection configuration
- Failing external services or network issues
- Filesystem, CI/CD, or runtime environment problems
- Timeouts, race conditions, or async/thread failures
- Test harness or framework-level issues
- Missing or incompatible dependencies

**Action**: Attempt automated fixes up to the configured threshold, then quarantine with expiration.

### Attempt

A meaningful fix attempt for a structural error. Repeated executions of the same test without code changes do not count as attempts. Only changes to fix the underlying issue count.

Examples of valid attempts:

- Adding missing mock configuration
- Updating API call to match new signature
- Fixing dependency injection setup
- Increasing timeout threshold
- Adding synchronization for race condition

Examples of invalid attempts:

- Running the test again without changes
- Restarting the test runner
- Clearing cache and re-running

### Quarantine

Temporary exclusion of a test from the default test run while tracking metadata about why it was excluded and when it should be retried.

### Quarantine Cycle

One complete cycle of quarantine → expiration → retry. If the test still errors after retry, it enters a new cycle.

### Expiration

The point at which a quarantined test is automatically removed from quarantine and allowed to run again in the default test suite.

## When to Skip Tests

### Skip (Quarantine) When:

- ✅ Structural error after 3 meaningful fix attempts (configurable)
- ✅ Environmental issue blocking multiple tests
- ✅ External service dependency unavailable
- ✅ Known race condition or timeout issue
- ✅ Framework or CI/CD infrastructure problem

### Never Skip When:

- ❌ Assertion failure (fix the code instead)
- ❌ Logic error in test or implementation
- ❌ Behavioral difference from requirements
- ❌ Regression in functionality

## Quarantine Process

### Step 1: Identify Error Type

Determine if the failure is an assertion failure or structural error:

```
Is the test executing and reaching assertions?
├─ YES: Assertion failure → FIX (never quarantine)
└─ NO: Structural error → Continue to Step 2
```

### Step 2: Attempt Automated Fixes

For structural errors, attempt up to the configured threshold (default: 3) of meaningful fixes:

1. Analyze the error message and stack trace
2. Identify the root cause (API change, missing mock, timeout, etc.)
3. Implement a fix
4. Re-run the test
5. If still erroring and attempts remain, go to step 2
6. If still erroring and attempts exhausted, go to Step 3

### Step 3: Quarantine the Test

When a test reaches the attempt threshold and still errors:

1. Add entry to the quarantine registry with full metadata
2. Configure test runner to skip this test in default runs
3. Set expiration date (default: 7 days from now)
4. Document the reason and attempts made
5. Assign ownership if known

### Step 4: Track in Registry

Record the quarantine in the centralized registry with:

- **test_location**: Full path to test file and test name
- **failure_type**: Type of structural error (api_change, missing_mock, timeout, external_service, etc.)
- **reason**: Detailed explanation of why it was quarantined
- **fix_attempts**: Number of meaningful fix attempts made
- **quarantined_at**: ISO 8601 timestamp when quarantine began
- **expires_at**: ISO 8601 timestamp when quarantine expires
- **quarantine_cycle**: Current cycle number (starts at 1)
- **max_cycles_reached**: Boolean indicating if max cycles exceeded
- **responsible_module**: Module or team responsible for fixing
- **notes**: Additional context or attempted fixes

## Expiration and Recovery

### Automatic Expiration

When a quarantined test reaches its expiration date:

1. Remove the skip state
2. Allow the test to run in the default test suite
3. If test passes: Remove from registry
4. If test still errors:
   - Increment quarantine_cycle
   - Set new expiration date
   - Return to quarantine
   - Repeat quarantine process

### Escalation

If a test exceeds the maximum quarantine cycles (default: 3):

1. Set `max_cycles_reached: true` in registry
2. Stop automatically quarantining the test
3. Notify responsible developers or team
4. Log all attempted fixes for human review
5. Require manual intervention to continue

## Test Run Behavior

### Default Test Run

Default test runs (e.g., `cargo test`, `npm test`) should:

- Execute all tests EXCEPT those in the quarantine registry
- Reference the registry to determine which tests to skip
- Provide clear output about skipped tests
- Not modify test files to disable tests

### Full Test Run

Scheduled full test runs (e.g., nightly, pre-release) should:

- Execute ALL tests including quarantined ones
- Provide visibility into quarantined test status
- Detect regressions or fixes in quarantined tests
- Update registry based on results

### CI/CD Integration

CI/CD pipelines should:

- Use default test run for pull requests (skip quarantined tests)
- Use full test run for main branch or release branches
- Report quarantine status in build logs
- Fail if max_cycles_reached tests are encountered

## Configuration

Test failure handling behavior is configured in `.kiro/config/test-quarantine.toml`:

```toml
[quarantine]
# Maximum number of meaningful fix attempts before quarantine
attempt_threshold = 3

# Duration before quarantined test expires and retries (in days)
expiration_duration_days = 7

# Maximum number of quarantine cycles before escalation
max_cycles_before_escalation = 3

# Path to quarantine registry
registry_path = ".kiro/test-quarantine-registry.yaml"

# Whether to automatically skip quarantined tests in default runs
auto_skip_in_default_runs = true

# Whether to include quarantined tests in full runs
include_in_full_runs = true
```

## Registry Format

The quarantine registry is maintained in `.kiro/test-quarantine-registry.yaml`:

```yaml
version: "1.0"
last_updated: "2024-11-21T10:30:00Z"
quarantined_tests:
  - test_location: "automation/src/infrastructure/generation/tests.rs::test_template_rendering"
    failure_type: "external_service"
    reason: "Template API service unavailable in CI environment"
    fix_attempts: 2
    quarantined_at: "2024-11-21T10:00:00Z"
    expires_at: "2024-11-28T10:00:00Z"
    quarantine_cycle: 1
    max_cycles_reached: false
    responsible_module: "infrastructure::generation"
    notes: "Attempted to add mock service, needs environment variable configuration"
```

## Auditing Quarantined Tests

### View Current Quarantines

```bash
# List all quarantined tests
wst test --show-quarantined

# Show detailed quarantine info
wst test --show-quarantine-details
```

### Audit History

The registry maintains a complete history of:

- When tests were quarantined
- How many attempts were made
- What fixes were tried
- When tests expired and retried
- How many cycles each test has gone through

### Cleanup Expired Quarantines

Periodically review and clean up expired quarantines:

```bash
# Remove expired quarantines from registry
wst test --cleanup-expired-quarantines
```

## Framework-Specific Implementation

Each testing framework has specific mechanisms for skipping tests without modifying test logic. See the framework-specific guides in `best-practices/testing/test-frameworks/`:

- **Rust (cargo test)**: [rust-cargo.md](../../best-practices/testing/test-frameworks/rust-cargo.md)
- **TypeScript/Node.js (Jest/Vitest)**: [typescript-jest.md](../../best-practices/testing/test-frameworks/typescript-jest.md)
- **Python (pytest)**: [python-pytest.md](../../best-practices/testing/test-frameworks/python-pytest.md)
- **Java (JUnit/Maven/Gradle)**: [java-junit.md](../../best-practices/testing/test-frameworks/java-junit.md)
- **Kotlin (JUnit/Gradle)**: [kotlin-junit.md](../../best-practices/testing/test-frameworks/kotlin-junit.md)
- **Go (testing)**: [go-testing.md](../../best-practices/testing/test-frameworks/go-testing.md)
- **Dart/Flutter (test)**: [dart-flutter.md](../../best-practices/testing/test-frameworks/dart-flutter.md)

## Best Practices

### Do

- ✅ Fix assertion failures immediately
- ✅ Attempt meaningful fixes for structural errors
- ✅ Document the reason for quarantine clearly
- ✅ Assign ownership to responsible module/team
- ✅ Review quarantine registry regularly
- ✅ Escalate tests that exceed max cycles
- ✅ Use full test runs to detect regressions

### Don't

- ❌ Quarantine assertion failures
- ❌ Modify test files to disable tests
- ❌ Delete tests automatically
- ❌ Ignore max_cycles_reached escalations
- ❌ Leave tests quarantined indefinitely
- ❌ Skip the attempt phase for structural errors

## Escalation Path

When a test reaches `max_cycles_reached: true`:

1. **Notify**: Alert responsible developers via issue/ticket
2. **Document**: Create detailed issue with:
   - Test location and failure history
   - All attempted fixes
   - Root cause analysis
   - Recommended next steps
3. **Assign**: Assign to responsible module owner
4. **Track**: Monitor until resolved
5. **Resolve**: Either fix the issue or decide to remove the test

## Related Documentation

- **Testing Strategies**: [.kiro/steering/testing-strategies.md](./testing-strategies.md)
- **Code Quality Standards**: [.kiro/steering/code-quality-standards.md](./code-quality-standards.md)
- **Command Logging**: [.kiro/steering/command-logging.md](./command-logging.md)
- **Framework Guides**: [.kiro/test-frameworks/](../test-frameworks/)

## Version History

- **v1.0.0** (2024-11-21): Initial comprehensive test failure handling policy
