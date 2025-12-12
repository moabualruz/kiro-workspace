# Rust Static Analysis Checklist

## Overview

This checklist ensures comprehensive static analysis of Rust projects. Use this checklist to verify code quality, catch bugs, and enforce best practices.

## Compiler Checks

- [ ] **Compilation Succeeds**
  - Run: `cargo build`
  - Verify: Build completes without errors
  - Check: No compilation errors
  - Success Criteria: Exit code 0, build succeeds

- [ ] **No Compiler Warnings**
  - Run: `cargo build 2>&1 | grep -i warning`
  - Verify: No compiler warnings
  - Check: All warnings are addressed
  - Success Criteria: No warnings found

- [ ] **Strict Warnings Enabled**
  - Verify: `#![deny(warnings)]` in lib.rs or main.rs
  - Check: Warnings are treated as errors
  - Check: Enforces code quality
  - Success Criteria: Warnings are denied

- [ ] **Type Checking Passes**
  - Run: `cargo check`
  - Verify: No type errors
  - Check: All types are correct
  - Success Criteria: Exit code 0, no errors

## Clippy Analysis

- [ ] **Clippy Runs Successfully**
  - Run: `cargo clippy`
  - Verify: Clippy completes
  - Check: No internal errors
  - Success Criteria: Clippy runs successfully

- [ ] **No Clippy Warnings**
  - Run: `cargo clippy -- -D warnings`
  - Verify: No clippy warnings
  - Check: All suggestions are addressed
  - Success Criteria: Exit code 0, no warnings

- [ ] **Clippy Pedantic Checked** (optional)
  - Run: `cargo clippy -- -W clippy::pedantic`
  - Verify: Pedantic warnings are reviewed
  - Check: Warnings are justified or fixed
  - Success Criteria: Pedantic warnings are addressed

- [ ] **Clippy Nursery Checked** (optional)
  - Run: `cargo clippy -- -W clippy::nursery`
  - Verify: Nursery warnings are reviewed
  - Check: Warnings are justified or fixed
  - Success Criteria: Nursery warnings are addressed

- [ ] **Clippy Correctness Checked**
  - Run: `cargo clippy -- -W clippy::correctness`
  - Verify: No correctness issues
  - Check: Logic errors are caught
  - Success Criteria: No correctness issues

- [ ] **Clippy Performance Checked**
  - Run: `cargo clippy -- -W clippy::perf`
  - Verify: No performance issues
  - Check: Inefficient patterns are caught
  - Success Criteria: No performance issues

- [ ] **Clippy Style Checked**
  - Run: `cargo clippy -- -W clippy::style`
  - Verify: Code follows style guidelines
  - Check: Idiomatic Rust is used
  - Success Criteria: Code style is correct

## Code Formatting

- [ ] **Rustfmt Runs Successfully**
  - Run: `cargo fmt -- --check`
  - Verify: Formatting check completes
  - Check: No internal errors
  - Success Criteria: Rustfmt runs successfully

- [ ] **Code Is Formatted**
  - Run: `cargo fmt -- --check`
  - Verify: All code is formatted
  - Check: No formatting issues
  - Success Criteria: Exit code 0, code is formatted

- [ ] **Consistent Formatting**
  - Verify: All files follow same format
  - Check: No mixed formatting styles
  - Check: Indentation is consistent
  - Success Criteria: Formatting is consistent

- [ ] **Rustfmt Configuration**
  - Verify: `rustfmt.toml` exists (if needed)
  - Check: Configuration is documented
  - Check: Team agrees on settings
  - Success Criteria: Rustfmt is configured

## Documentation Analysis

- [ ] **Documentation Builds**
  - Run: `cargo doc --no-deps`
  - Verify: Documentation builds successfully
  - Check: No build errors
  - Success Criteria: Documentation builds

- [ ] **No Missing Documentation**
  - Run: `cargo doc --no-deps 2>&1 | grep "missing"`
  - Verify: No missing documentation warnings
  - Check: All public items are documented
  - Success Criteria: No missing documentation

- [ ] **Documentation Examples Compile**
  - Run: `cargo test --doc`
  - Verify: All doc examples compile
  - Check: No compilation errors
  - Success Criteria: Doc examples compile

- [ ] **Documentation Links Valid**
  - Verify: All links in documentation are valid
  - Check: No broken links
  - Check: Links point to correct items
  - Success Criteria: All links are valid

- [ ] **Documentation Accurate**
  - Verify: Documentation matches implementation
  - Check: Examples are correct
  - Check: Descriptions are accurate
  - Success Criteria: Documentation is accurate

## Dependency Analysis

- [ ] **Cargo Audit Passes**
  - Run: `cargo audit`
  - Verify: No known vulnerabilities
  - Check: All dependencies are safe
  - Success Criteria: Exit code 0, no vulnerabilities

- [ ] **Cargo Deny Passes** (if configured)
  - Run: `cargo deny check`
  - Verify: No denied dependencies
  - Check: No incompatible licenses
  - Success Criteria: Exit code 0, all checks pass

- [ ] **Dependency Tree Analyzed**
  - Run: `cargo tree`
  - Verify: Dependency tree is reasonable
  - Check: No circular dependencies
  - Check: No duplicate dependencies
  - Success Criteria: Dependency tree is clean

- [ ] **Outdated Dependencies Checked**
  - Run: `cargo outdated`
  - Verify: Dependencies are up to date
  - Check: No unmaintained dependencies
  - Check: Updates are available
  - Success Criteria: Dependencies are current

- [ ] **Unused Dependencies Removed**
  - Run: `cargo machete` (if installed)
  - Verify: No unused dependencies
  - Check: All dependencies are needed
  - Success Criteria: No unused dependencies

## Code Coverage

- [ ] **Test Coverage Measured**
  - Run: `cargo tarpaulin` or `cargo llvm-cov`
  - Verify: Coverage is measured
  - Check: Coverage report is generated
  - Success Criteria: Coverage is measured

- [ ] **Coverage Meets Standards**
  - Verify: Coverage is above threshold (typically 80%+)
  - Check: Critical code is covered
  - Check: Edge cases are tested
  - Success Criteria: Coverage meets standards

- [ ] **Uncovered Code Reviewed**
  - Verify: Uncovered code is reviewed
  - Check: Coverage gaps are justified
  - Check: Missing tests are identified
  - Success Criteria: Uncovered code is justified

## Unsafe Code Analysis

- [ ] **Unsafe Code Documented**
  - Verify: All `unsafe` blocks have comments
  - Check: Safety invariants are documented
  - Check: Rationale is explained
  - Success Criteria: Unsafe code is documented

- [ ] **Unsafe Code Minimized**
  - Verify: Unsafe code is minimal
  - Check: Only used when necessary
  - Check: Safe alternatives are considered
  - Success Criteria: Unsafe code is minimized

- [ ] **Unsafe Code Reviewed**
  - Verify: Unsafe code is carefully reviewed
  - Check: Safety is verified
  - Check: No undefined behavior
  - Success Criteria: Unsafe code is safe

- [ ] **Miri Checks Pass** (optional)
  - Run: `cargo +nightly miri test`
  - Verify: No undefined behavior detected
  - Check: Memory safety is verified
  - Success Criteria: Miri checks pass

## Linting & Analysis Tools

- [ ] **Cargo Check Passes**
  - Run: `cargo check`
  - Verify: No errors or warnings
  - Check: All checks pass
  - Success Criteria: Exit code 0, no issues

- [ ] **Cargo Expand Reviewed** (optional)
  - Run: `cargo expand`
  - Verify: Macro expansion is correct
  - Check: No unexpected code generation
  - Success Criteria: Macro expansion is correct

- [ ] **Cargo Bloat Analyzed** (optional)
  - Run: `cargo bloat --release`
  - Verify: Binary size is reasonable
  - Check: No unexpected bloat
  - Success Criteria: Binary size is acceptable

- [ ] **Cargo Geiger Checked** (optional)
  - Run: `cargo geiger`
  - Verify: Unsafe code count is acceptable
  - Check: Unsafe code is justified
  - Success Criteria: Unsafe code is minimal

## Testing Analysis

- [ ] **All Tests Pass**
  - Run: `cargo test`
  - Verify: All tests pass
  - Check: No test failures
  - Success Criteria: Exit code 0, all tests pass

- [ ] **Tests Are Deterministic**
  - Verify: Tests pass consistently
  - Check: No flaky tests
  - Check: No race conditions
  - Success Criteria: Tests are deterministic

- [ ] **Test Coverage Complete**
  - Verify: All code paths are tested
  - Check: Edge cases are covered
  - Check: Error cases are tested
  - Success Criteria: Test coverage is complete

## Continuous Integration

- [ ] **CI Pipeline Configured**
  - Verify: CI configuration exists
  - Check: All checks are automated
  - Check: Failures block merges
  - Success Criteria: CI is configured

- [ ] **All Checks Pass in CI**
  - Verify: All CI checks pass
  - Check: No failing jobs
  - Check: No skipped checks
  - Success Criteria: CI passes

- [ ] **Code Coverage in CI**
  - Verify: Coverage is measured in CI
  - Check: Coverage reports are generated
  - Check: Coverage trends are tracked
  - Success Criteria: Coverage is in CI

## Documentation

- [ ] **Analysis Results Documented**
  - Verify: Analysis results are recorded
  - Check: Trends are tracked
  - Check: Issues are documented
  - Success Criteria: Results are documented

- [ ] **Tool Configuration Documented**
  - Verify: Tool configurations are documented
  - Check: Rationale is explained
  - Check: Team agrees on settings
  - Success Criteria: Configuration is documented

- [ ] **Analysis Process Documented**
  - Verify: Analysis process is documented
  - Check: Steps are clear
  - Check: Tools are listed
  - Success Criteria: Process is documented

## Related Documentation

- **Best Practices**: [best-practices/rust/README.md](../../best-practices/rust/README.md)
- **Clippy**: https://github.com/rust-lang/rust-clippy
- **Cargo Audit**: https://github.com/rustsec/cargo-audit
- **Cargo Deny**: https://embarkstudios.github.io/cargo-deny/
- **Rust Performance Book**: https://nnethercote.github.io/perf-book/

## Notes

- Run static analysis regularly, not just before release
- Integrate static analysis into CI/CD pipeline
- Address warnings promptly - they often indicate real issues
- Keep tools and dependencies up to date
- Document any exceptions or suppressions
- Use multiple tools for comprehensive analysis
- Consider using `cargo-make` to automate analysis tasks
