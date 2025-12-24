# Design: M1.F1 - Test Code Extraction

## Overview

Feature F1 extracts 27,000+ lines of test code from 398 source files into a proper test directory structure.

## Architecture

### Test Identification System

- Scan all source files for test modules
- Identify inline tests with `#[cfg(test)]`
- Classify test types (unit, integration, property-based)
- Map test dependencies

### Test Directory Structure

```
tests/
├── integration/          # Integration tests
│   ├── module1/
│   ├── module2/
│   └── ...
├── fixtures/            # Test fixtures and data
├── helpers/             # Test utilities
└── common.rs            # Shared test code
```

### Test Migration Process

1. Create target directory structure
2. Extract test modules from source files
3. Create standalone test files
4. Update imports and dependencies
5. Verify all tests pass

### Validation Framework

- Run full test suite
- Compare test counts
- Verify test output
- Analyze coverage

## Components

1. **Test Scanner** - Identifies test code
2. **Directory Manager** - Creates structure
3. **Migration Engine** - Moves test code
4. **Validator** - Verifies extraction

## Exit Criteria

- [ ] All 27,000+ lines of test code extracted
- [ ] Test directory structure created
- [ ] All tests passing (`cargo test --all` exit code 0)
- [ ] Test count verified and documented
- [ ] No functionality lost
- [ ] Extraction report provided
