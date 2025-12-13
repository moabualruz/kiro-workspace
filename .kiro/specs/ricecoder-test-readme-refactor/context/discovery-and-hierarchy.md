# Test Organization and README Refactoring - Discovery & Hierarchy

## Context

RiceCoder is a multi-crate Rust workspace with 35+ individual crates under `crates/`. The current codebase has inconsistent test organization and missing documentation.

## Current State Analysis

### Test Organization Issues
- **Inline Tests**: Many crates have `#[test]` and `#[cfg(test)]` modules directly in source files
- **Mixed Organization**: Some crates have dedicated `tests/` directories, others don't
- **Inconsistent Structure**: Tests are scattered across source files without clear organization

### Documentation Issues
- **Missing READMEs**: Many crates lack README.md files
- **Inconsistent Coverage**: Some crates have detailed READMEs, others have none
- **No Standards**: No consistent format or content requirements for crate documentation

## Hierarchy of Changes

### Primary Goals
1. **Test Isolation**: Move all inline tests to dedicated test files
2. **Directory Structure**: Ensure all test files are under `tests/` directories
3. **Documentation Coverage**: Provide README.md for every crate

### Secondary Goals
1. **Consistency**: Standardize test file naming and organization
2. **Maintainability**: Improve test discoverability and maintenance
3. **Documentation Quality**: Ensure READMEs provide clear crate descriptions

## Impact Assessment

### Scope
- **35+ Crates**: All crates in `crates/` directory
- **100+ Test Modules**: Inline test modules to be extracted
- **Documentation**: README creation for crates without them

### Risk Level
- **High**: Large-scale refactoring affecting test execution
- **Medium**: Documentation changes are additive
- **Low**: No functional code changes, only organization

## Success Criteria

### Test Organization
- [ ] Zero inline `#[test]` functions in source files
- [ ] Zero `#[cfg(test)]` modules in source files
- [ ] All tests in dedicated files under `tests/` directories
- [ ] All tests pass after reorganization

### Documentation
- [ ] Every crate has a README.md file
- [ ] READMEs follow consistent format and provide clear descriptions
- [ ] READMEs include crate purpose, usage, and dependencies

## Dependencies

### Prerequisites
- Current test suite passes before changes
- Backup of current codebase structure
- Understanding of each crate's purpose and functionality

### Post-Requisites
- Full test suite validation
- Documentation review and approval
- Update to any CI/CD configurations if needed

## Related Specifications

- **Architecture Standards**: [.kiro/detailed-steering/architecture-standards.md](../detailed-steering/architecture-standards.md)
- **Quality Standards**: [.kiro/detailed-steering/quality-standards.md](../detailed-steering/quality-standards.md)
- **RiceCoder Reuse**: [.kiro/detailed-steering/ricecoder-reuse.md](../detailed-steering/ricecoder-reuse.md)