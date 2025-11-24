# Test Quarantine System Setup

## Overview

The test quarantine system has been successfully set up across the workspace. This document provides a quick reference for using the system.

## What Was Created

### 1. Policy Document
**Location**: `.kiro/steering/quality-standards.md` (Test Failure Handling section)

Comprehensive policy defining:
- Core principle: Assertion failures must be fixed; structural errors can be quarantined
- Definitions of assertion failures vs structural errors
- Quarantine process and lifecycle
- Expiration and escalation rules
- Test run behavior (default vs full)
- Best practices and anti-patterns

### 2. Configuration File
**Location**: `.kiro/config/test-quarantine.toml`

Configurable parameters:
- `attempt_threshold`: Max fix attempts before quarantine (default: 3)
- `expiration_duration_days`: Days before quarantine expires (default: 7)
- `max_cycles_before_escalation`: Max quarantine cycles (default: 3)
- `registry_path`: Location of quarantine registry
- `auto_skip_in_default_runs`: Skip quarantined tests in default runs (default: true)
- `include_in_full_runs`: Include quarantined tests in full runs (default: true)
- Framework-specific settings for Rust, TypeScript, Python

### 3. Quarantine Registry
**Location**: `.kiro/test-quarantine-registry.yaml`

Central registry tracking:
- All quarantined tests
- Failure type and reason
- Number of fix attempts
- Quarantine dates and expiration
- Quarantine cycle count
- Responsible module/team
- Historical records of resolved quarantines

### 4. Framework Guides

#### Rust (Cargo)
**Location**: `.kiro/test-frameworks/rust-cargo.md`

Covers:
- Test skipping mechanisms (built-in, environment variables, custom harness)
- Differentiating assertion failures vs structural errors
- Test filtering with cargo
- CI/CD integration
- Async test handling
- Debugging and common issues

#### TypeScript/Node.js (Jest/Vitest)
**Location**: `.kiro/test-frameworks/typescript-jest.md`

Covers:
- Test skipping mechanisms (skip methods, environment variables, test patterns)
- Jest and Vitest configuration
- Differentiating assertion failures vs structural errors
- Test filtering and coverage
- CI/CD integration
- Mocking and fixtures
- Debugging and common issues

#### Python (pytest)
**Location**: `.kiro/test-frameworks/python-pytest.md`

Covers:
- Test skipping mechanisms (decorators, environment variables, markers)
- pytest configuration
- Differentiating assertion failures vs structural errors
- Test filtering and markers
- CI/CD integration
- Fixtures and mocking
- Async test handling
- Debugging and common issues

#### Framework Index
**Location**: `.kiro/test-frameworks/README.md`

Quick navigation and overview of all framework guides.

## How to Use

### For Developers

#### Running Tests

```bash
# Default run (skips quarantined tests)
cargo test                    # Rust
npm test                      # TypeScript/Node.js
pytest                        # Python

# Full run (includes quarantined tests)
cargo test -- --include-ignored
INCLUDE_QUARANTINED=1 npm test
INCLUDE_QUARANTINED=1 pytest
```

#### When a Test Fails

1. **Identify the failure type**:
   - Does the test reach assertions? → Assertion failure (fix it)
   - Does the test fail before assertions? → Structural error (attempt fixes)

2. **For assertion failures**:
   - Fix the code or test logic
   - Never quarantine

3. **For structural errors**:
   - Attempt up to 3 meaningful fixes
   - If still failing, the system will quarantine it
   - Check the quarantine registry for status

#### Checking Quarantine Status

```bash
# View quarantine registry
cat .kiro/test-quarantine-registry.yaml

# Run full tests to see quarantined test status
INCLUDE_QUARANTINED=1 npm test
```

### For CI/CD

#### Pull Requests

Use default test run (skips quarantined tests):

```yaml
- name: Run tests
  run: npm test
```

#### Main Branch / Release

Use full test run (includes quarantined tests):

```yaml
- name: Run full test suite
  run: INCLUDE_QUARANTINED=1 npm test
```

### For Maintenance

#### Review Quarantine Registry

Periodically review `.kiro/test-quarantine-registry.yaml` to:
- Check for tests approaching expiration
- Identify patterns in failures
- Assign ownership to responsible teams
- Plan fixes for escalated tests

#### Cleanup Expired Quarantines

When a quarantined test expires:
1. It automatically retries in the next test run
2. If it passes, it's removed from the registry
3. If it still fails, it enters a new quarantine cycle

#### Escalation

When a test reaches `max_cycles_reached: true`:
1. It stops being automatically quarantined
2. Responsible developers are notified
3. Manual intervention is required
4. Create an issue with:
   - Test location and failure history
   - All attempted fixes
   - Root cause analysis
   - Recommended next steps

## Configuration

### Adjust Thresholds

Edit `.kiro/config/test-quarantine.toml`:

```toml
[quarantine]
attempt_threshold = 5              # Increase to 5 attempts
expiration_duration_days = 14      # Increase to 14 days
max_cycles_before_escalation = 5   # Increase to 5 cycles
```

### Add Framework Support

1. Research the framework's test skipping mechanisms
2. Create a guide in `.kiro/test-frameworks/<language>-<framework>.md`
3. Update `.kiro/test-frameworks/README.md`
4. Add framework configuration to `.kiro/config/test-quarantine.toml`

## Key Principles

### ✅ Do

- Fix assertion failures immediately
- Attempt meaningful fixes for structural errors
- Document quarantine reasons clearly
- Review registry regularly
- Use full test runs to detect regressions
- Escalate tests that exceed max cycles

### ❌ Don't

- Quarantine assertion failures
- Modify test files to disable tests
- Delete tests automatically
- Ignore escalation notifications
- Leave tests quarantined indefinitely
- Skip the attempt phase

## Quick Reference

| Task | Command |
|------|---------|
| Run default tests | `cargo test` / `npm test` / `pytest` |
| Run full tests | `cargo test -- --include-ignored` / `INCLUDE_QUARANTINED=1 npm test` / `INCLUDE_QUARANTINED=1 pytest` |
| View quarantine status | `cat .kiro/test-quarantine-registry.yaml` |
| Run specific test | `cargo test name -- --exact` / `npm test -- --testNamePattern="name"` / `pytest tests/test_file.py::name` |
| Debug test | `RUST_BACKTRACE=1 cargo test` / `npm test -- --verbose` / `pytest --pdb` |

## Documentation

- **Policy**: [.kiro/steering/quality-standards.md](./steering/quality-standards.md) (Test Failure Handling section)
- **Configuration**: [.kiro/config/test-quarantine.toml](./config/test-quarantine.toml)
- **Registry**: [.kiro/test-quarantine-registry.yaml](./test-quarantine-registry.yaml)
- **Framework Guides**: [best-practices/testing/test-frameworks/](../best-practices/testing/test-frameworks/)

## Support

For questions or issues:

1. Check the relevant framework guide in `.kiro/test-frameworks/`
2. Review the policy in `.kiro/steering/quality-standards.md`
3. Check the configuration in `.kiro/config/test-quarantine.toml`
4. Review the quarantine registry for similar cases

## Next Steps

1. **Integrate with CI/CD**: Update your GitHub Actions or CI/CD pipeline to use the quarantine system
2. **Train Team**: Share this document with your team
3. **Monitor**: Review the quarantine registry regularly
4. **Iterate**: Adjust thresholds based on your team's needs

---

**Created**: 2024-11-21
**Version**: 1.0.0
