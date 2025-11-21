# Rust Release Checklist

## Overview

This checklist ensures comprehensive verification before releasing a Rust project. Use this checklist to validate that your project is ready for production release.

## Pre-Release Testing

- [ ] **Unit Tests Pass**
  - Run: `cargo test --lib`
  - Verify: All tests pass with no failures
  - Success Criteria: Exit code 0, all tests green

- [ ] **Integration Tests Pass**
  - Run: `cargo test --test '*'`
  - Verify: All integration tests pass
  - Success Criteria: Exit code 0, all tests green

- [ ] **Doc Tests Pass**
  - Run: `cargo test --doc`
  - Verify: All documentation examples compile and run
  - Success Criteria: Exit code 0, all doc tests green

- [ ] **Test Coverage Adequate**
  - Run: `cargo tarpaulin` or `cargo llvm-cov`
  - Verify: Coverage meets project standards (typically 80%+)
  - Success Criteria: Coverage percentage acceptable

- [ ] **Release Build Succeeds**
  - Run: `cargo build --release`
  - Verify: Build completes without errors or warnings
  - Success Criteria: Binary created in `target/release/`

- [ ] **Cross-Platform Testing** (if applicable)
  - Run: `cargo build --release --target <target>`
  - Verify: Builds successfully for all supported platforms
  - Success Criteria: All target builds succeed

## Code Quality

- [ ] **No Clippy Warnings**
  - Run: `cargo clippy -- -D warnings`
  - Verify: No warnings or errors from clippy
  - Success Criteria: Exit code 0, no warnings

- [ ] **Code Formatted**
  - Run: `cargo fmt -- --check`
  - Verify: All code follows formatting standards
  - Success Criteria: Exit code 0, no formatting issues

- [ ] **Type Checking Passes**
  - Run: `cargo check`
  - Verify: No type errors or warnings
  - Success Criteria: Exit code 0, no errors

- [ ] **No Compiler Warnings**
  - Run: `cargo build --release 2>&1 | grep -i warning`
  - Verify: No compiler warnings in release build
  - Success Criteria: No warnings found

## Security Review

- [ ] **Dependency Audit Passes**
  - Run: `cargo audit`
  - Verify: No known vulnerabilities in dependencies
  - Success Criteria: Exit code 0, no vulnerabilities

- [ ] **Dependency Deny Passes** (if configured)
  - Run: `cargo deny check`
  - Verify: No denied dependencies or licenses
  - Success Criteria: Exit code 0, all checks pass

- [ ] **Security Review Completed**
  - Verify: Code reviewed for security issues
  - Check: No hardcoded secrets, credentials, or API keys
  - Success Criteria: Security review document signed off

- [ ] **Input Validation Verified**
  - Verify: All user inputs are validated
  - Check: No injection vulnerabilities
  - Success Criteria: Security review confirms validation

## Documentation

- [ ] **README Updated**
  - Verify: README reflects current functionality
  - Check: Installation instructions are accurate
  - Check: Usage examples are current
  - Success Criteria: README is complete and accurate

- [ ] **CHANGELOG Updated**
  - Verify: All changes documented
  - Check: Version number matches release
  - Check: Date is current
  - Success Criteria: CHANGELOG is complete and accurate

- [ ] **API Documentation Complete**
  - Run: `cargo doc --no-deps --open`
  - Verify: All public items have documentation
  - Check: Examples are provided where appropriate
  - Success Criteria: No missing documentation warnings

- [ ] **License File Present**
  - Verify: LICENSE file exists in root
  - Check: License matches Cargo.toml
  - Success Criteria: License file is present and correct

- [ ] **Contributing Guide Updated** (if applicable)
  - Verify: CONTRIBUTING.md is current
  - Check: Development setup instructions are accurate
  - Success Criteria: Contributing guide is complete

## Version Management

- [ ] **Version Bumped Correctly**
  - Verify: Version in Cargo.toml updated
  - Check: Follows semantic versioning (MAJOR.MINOR.PATCH)
  - Check: Version matches git tag (if applicable)
  - Success Criteria: Version is correct and consistent

- [ ] **Dependency Versions Pinned**
  - Verify: No wildcard versions in Cargo.toml
  - Check: All dependencies have specific versions
  - Success Criteria: All versions are pinned

- [ ] **MSRV Documented** (if applicable)
  - Verify: Minimum Supported Rust Version is documented
  - Check: MSRV is tested in CI
  - Success Criteria: MSRV is clear and tested

## Git Management

- [ ] **All Changes Committed**
  - Run: `git status`
  - Verify: No uncommitted changes
  - Success Criteria: Working directory is clean

- [ ] **Commit History Clean**
  - Verify: Commits are logical and well-documented
  - Check: No merge commits in linear history (if applicable)
  - Success Criteria: Commit history is clean

- [ ] **Git Tag Created**
  - Run: `git tag -a v<version> -m "Release v<version>"`
  - Verify: Tag matches version in Cargo.toml
  - Success Criteria: Tag is created and pushed

- [ ] **Branch Protection Verified**
  - Verify: Release branch is protected
  - Check: All required checks pass
  - Success Criteria: Branch protection is in place

## Performance Verification

- [ ] **Performance Baseline Established**
  - Run: `cargo bench` (if benchmarks exist)
  - Verify: Benchmarks complete successfully
  - Check: No significant performance regressions
  - Success Criteria: Benchmarks pass and are documented

- [ ] **Binary Size Acceptable**
  - Run: `ls -lh target/release/<binary>`
  - Verify: Binary size is reasonable
  - Check: No unexpected size increases
  - Success Criteria: Binary size is acceptable

- [ ] **Startup Time Acceptable**
  - Verify: Application starts quickly
  - Check: No unexpected delays
  - Success Criteria: Startup time is acceptable

## Final Verification

- [ ] **Release Notes Prepared**
  - Verify: Release notes are written
  - Check: Highlights key features and fixes
  - Check: Includes migration guide if needed
  - Success Criteria: Release notes are complete

- [ ] **Announcement Prepared** (if applicable)
  - Verify: Blog post or announcement is ready
  - Check: Highlights are accurate
  - Success Criteria: Announcement is ready to publish

- [ ] **Stakeholders Notified**
  - Verify: Team is aware of release
  - Check: Timing is appropriate
  - Success Criteria: Stakeholders are informed

- [ ] **Rollback Plan Ready**
  - Verify: Rollback procedure is documented
  - Check: Previous version is available
  - Success Criteria: Rollback plan is in place

## Post-Release

- [ ] **Release Published**
  - Verify: Release is available to users
  - Check: Download links work
  - Success Criteria: Release is live

- [ ] **Release Announcement Published**
  - Verify: Announcement is published
  - Check: Links are correct
  - Success Criteria: Announcement is live

- [ ] **Monitoring Enabled**
  - Verify: Error tracking is active
  - Check: Metrics are being collected
  - Success Criteria: Monitoring is operational

- [ ] **User Feedback Monitored**
  - Verify: Support channels are monitored
  - Check: Issues are being tracked
  - Success Criteria: Feedback is being collected

## Related Documentation

- **Best Practices**: [best-practices/rust/README.md](../../best-practices/rust/README.md)
- **Operations Guide**: [operations/rust/release-automation.md](../../operations/rust/release-automation.md)
- **Versioning Strategies**: [operations/rust/versioning-strategies.md](../../operations/rust/versioning-strategies.md)
- **Semantic Versioning**: https://semver.org/

## Notes

- Adapt this checklist to your project's specific needs
- Some items may not apply to all projects (e.g., cross-platform testing)
- Consider automating checklist items in CI/CD pipeline
- Review and update this checklist regularly
