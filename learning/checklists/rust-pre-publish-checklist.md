# Rust Pre-Publish Checklist

## Overview

This checklist ensures your Rust crate is ready for publication to crates.io. Use this checklist before running `cargo publish`.

## Crate Metadata

- [ ] **Crate Name Valid**
  - Verify: Name follows crate naming conventions
  - Check: Name is descriptive and unique
  - Check: Name is lowercase with hyphens
  - Success Criteria: Name is valid and available

- [ ] **Version Correct**
  - Verify: Version in Cargo.toml is correct
  - Check: Follows semantic versioning (MAJOR.MINOR.PATCH)
  - Check: Version is not already published
  - Success Criteria: Version is correct

- [ ] **Description Complete**
  - Verify: Description is present
  - Check: Description is concise (one line)
  - Check: Description is accurate
  - Success Criteria: Description is complete

- [ ] **License Specified**
  - Verify: License field in Cargo.toml
  - Check: License is SPDX identifier
  - Check: License file exists
  - Success Criteria: License is specified

- [ ] **Authors Listed**
  - Verify: Authors field in Cargo.toml
  - Check: All contributors are listed
  - Check: Format is correct
  - Success Criteria: Authors are listed

- [ ] **Repository URL Provided**
  - Verify: Repository field in Cargo.toml
  - Check: URL is valid and accessible
  - Check: Repository is public
  - Success Criteria: Repository URL is provided

- [ ] **Homepage URL Provided** (if applicable)
  - Verify: Homepage field in Cargo.toml
  - Check: URL is valid and accessible
  - Check: Homepage is relevant
  - Success Criteria: Homepage URL is provided

- [ ] **Documentation URL Provided** (if applicable)
  - Verify: Documentation field in Cargo.toml
  - Check: URL is valid and accessible
  - Check: Documentation is complete
  - Success Criteria: Documentation URL is provided

## Keywords & Categories

- [ ] **Keywords Specified**
  - Verify: Keywords field in Cargo.toml
  - Check: Up to 5 keywords
  - Check: Keywords are relevant
  - Success Criteria: Keywords are specified

- [ ] **Categories Specified**
  - Verify: Categories field in Cargo.toml
  - Check: Up to 5 categories
  - Check: Categories are appropriate
  - Success Criteria: Categories are specified

- [ ] **Keywords & Categories Accurate**
  - Verify: Keywords match crate functionality
  - Check: Categories match crate purpose
  - Check: Help users find the crate
  - Success Criteria: Keywords and categories are accurate

## Documentation

- [ ] **README Present**
  - Verify: README.md exists
  - Check: README is in root directory
  - Check: README is referenced in Cargo.toml
  - Success Criteria: README is present

- [ ] **README Complete**
  - Verify: README has overview
  - Check: README has usage examples
  - Check: README has installation instructions
  - Check: README has license information
  - Success Criteria: README is complete

- [ ] **API Documentation Complete**
  - Run: `cargo doc --no-deps --open`
  - Verify: All public items have doc comments
  - Check: Examples are provided
  - Check: No missing documentation warnings
  - Success Criteria: API documentation is complete

- [ ] **Doc Comments Accurate**
  - Verify: Doc comments are accurate
  - Check: Examples compile and run
  - Check: No broken links
  - Success Criteria: Doc comments are accurate

- [ ] **CHANGELOG Present**
  - Verify: CHANGELOG.md exists
  - Check: CHANGELOG is in root directory
  - Check: Current version is documented
  - Success Criteria: CHANGELOG is present

- [ ] **CHANGELOG Complete**
  - Verify: All changes are documented
  - Check: Version matches Cargo.toml
  - Check: Date is current
  - Check: Format is consistent
  - Success Criteria: CHANGELOG is complete

- [ ] **License File Present**
  - Verify: LICENSE file exists
  - Check: LICENSE is in root directory
  - Check: License matches Cargo.toml
  - Success Criteria: License file is present

## Code Quality

- [ ] **No Clippy Warnings**
  - Run: `cargo clippy -- -D warnings`
  - Verify: No warnings or errors
  - Check: All suggestions are addressed
  - Success Criteria: Exit code 0, no warnings

- [ ] **Code Formatted**
  - Run: `cargo fmt -- --check`
  - Verify: All code is formatted
  - Check: No formatting issues
  - Success Criteria: Exit code 0, no issues

- [ ] **Tests Pass**
  - Run: `cargo test`
  - Verify: All tests pass
  - Check: No test failures
  - Success Criteria: Exit code 0, all tests pass

- [ ] **Doc Tests Pass**
  - Run: `cargo test --doc`
  - Verify: All doc examples compile and run
  - Check: No doc test failures
  - Success Criteria: Exit code 0, all doc tests pass

- [ ] **Build Succeeds**
  - Run: `cargo build --release`
  - Verify: Build completes successfully
  - Check: No compilation errors
  - Success Criteria: Binary is created

## Dependencies

- [ ] **Dependency Versions Pinned**
  - Verify: No wildcard versions
  - Check: All versions are specific
  - Check: No `*` in version specifiers
  - Success Criteria: All versions are pinned

- [ ] **No Dev Dependencies in Release**
  - Verify: Dev dependencies are in `[dev-dependencies]`
  - Check: Not in `[dependencies]`
  - Check: Reduces binary size
  - Success Criteria: Dev dependencies are separated

- [ ] **Dependency Audit Passes**
  - Run: `cargo audit`
  - Verify: No known vulnerabilities
  - Check: All dependencies are safe
  - Success Criteria: Exit code 0, no vulnerabilities

- [ ] **Minimal Dependencies**
  - Verify: No unnecessary dependencies
  - Check: Each dependency is justified
  - Check: No duplicate functionality
  - Success Criteria: Dependencies are minimal

## MSRV (Minimum Supported Rust Version)

- [ ] **MSRV Documented**
  - Verify: MSRV is specified in Cargo.toml
  - Check: MSRV is realistic
  - Check: MSRV is tested
  - Success Criteria: MSRV is documented

- [ ] **MSRV Tested**
  - Run: `rustup install <msrv-version>`
  - Run: `cargo +<msrv-version> build`
  - Verify: Build succeeds on MSRV
  - Check: No newer features used
  - Success Criteria: MSRV build succeeds

## Features & Flags

- [ ] **Features Documented**
  - Verify: All features are documented
  - Check: Feature descriptions are clear
  - Check: Feature dependencies are documented
  - Success Criteria: Features are documented

- [ ] **Default Features Appropriate**
  - Verify: Default features are sensible
  - Check: Not too many features enabled
  - Check: Common use case is covered
  - Success Criteria: Default features are appropriate

- [ ] **Feature Combinations Tested**
  - Run: `cargo test --all-features`
  - Run: `cargo test --no-default-features`
  - Verify: All combinations work
  - Check: No feature conflicts
  - Success Criteria: Feature combinations work

## Metadata Validation

- [ ] **Cargo.toml Valid**
  - Run: `cargo check`
  - Verify: Cargo.toml is valid
  - Check: No syntax errors
  - Success Criteria: Cargo.toml is valid

- [ ] **Manifest Metadata Complete**
  - Run: `cargo metadata`
  - Verify: All required fields present
  - Check: No missing metadata
  - Success Criteria: Metadata is complete

- [ ] **Package Metadata Correct**
  - Verify: Package name matches crate name
  - Check: Version is correct
  - Check: All metadata is accurate
  - Success Criteria: Package metadata is correct

## Pre-Publish Verification

- [ ] **Dry Run Succeeds**
  - Run: `cargo publish --dry-run`
  - Verify: Dry run completes successfully
  - Check: No errors or warnings
  - Success Criteria: Dry run passes

- [ ] **Crate Can Be Downloaded**
  - Verify: Crate is accessible on crates.io
  - Check: Documentation is generated
  - Check: Metadata is correct
  - Success Criteria: Crate is accessible

- [ ] **Documentation Builds**
  - Verify: docs.rs builds documentation
  - Check: No build errors
  - Check: Documentation is complete
  - Success Criteria: Documentation builds

## Final Checks

- [ ] **Git Tag Created**
  - Run: `git tag -a v<version> -m "Release v<version>"`
  - Verify: Tag matches version
  - Check: Tag is annotated
  - Success Criteria: Git tag is created

- [ ] **All Changes Committed**
  - Run: `git status`
  - Verify: No uncommitted changes
  - Check: Working directory is clean
  - Success Criteria: All changes are committed

- [ ] **Release Notes Prepared**
  - Verify: Release notes are written
  - Check: Highlights key features
  - Check: Includes migration guide if needed
  - Success Criteria: Release notes are ready

- [ ] **Announcement Prepared** (if applicable)
  - Verify: Blog post or announcement is ready
  - Check: Highlights are accurate
  - Check: Links are correct
  - Success Criteria: Announcement is ready

## Publishing

- [ ] **Publish to crates.io**
  - Run: `cargo publish`
  - Verify: Publish succeeds
  - Check: No errors
  - Success Criteria: Crate is published

- [ ] **Verify Publication**
  - Visit: https://crates.io/crates/<crate-name>
  - Verify: Crate is listed
  - Check: Metadata is correct
  - Check: Documentation is available
  - Success Criteria: Crate is published and visible

- [ ] **Announce Release**
  - Verify: Release is announced
  - Check: Links are correct
  - Check: Announcement is published
  - Success Criteria: Release is announced

## Post-Publication

- [ ] **Monitor for Issues**
  - Verify: GitHub issues are monitored
  - Check: User feedback is collected
  - Check: Bugs are tracked
  - Success Criteria: Issues are monitored

- [ ] **Respond to Feedback**
  - Verify: User feedback is addressed
  - Check: Issues are triaged
  - Check: Responses are timely
  - Success Criteria: Feedback is addressed

- [ ] **Plan Next Release**
  - Verify: Next version is planned
  - Check: Roadmap is updated
  - Check: Issues are prioritized
  - Success Criteria: Next release is planned

## Related Documentation

- **Publishing Guide**: https://doc.rust-lang.org/cargo/reference/publishing.html
- **Crate Metadata**: https://doc.rust-lang.org/cargo/reference/manifest.html
- **Cargo Publish**: https://doc.rust-lang.org/cargo/commands/cargo-publish.html
- **Operations Guide**: [operations/rust/README.md](../../operations/rust/README.md)

## Notes

- Review this checklist before every publication
- Use `cargo publish --dry-run` to verify before publishing
- Once published, a version cannot be deleted (only yanked)
- Plan your versioning strategy carefully
- Consider using `cargo-release` for automated releases
