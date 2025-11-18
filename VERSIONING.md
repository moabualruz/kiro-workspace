# Workspace Versioning Strategy

This document defines the versioning strategy for the workspace, including semantic versioning, change management, and migration procedures.

## Table of Contents

1. [Semantic Versioning](#semantic-versioning)
2. [Version Components](#version-components)
3. [Change Types](#change-types)
4. [Release Process](#release-process)
5. [Changelog Management](#changelog-management)
6. [Migration Guides](#migration-guides)
7. [Backward Compatibility](#backward-compatibility)
8. [Deprecation Policy](#deprecation-policy)

## Semantic Versioning

The workspace uses semantic versioning (MAJOR.MINOR.PATCH) for all versioned components:

- **MAJOR**: Breaking changes that require migration
- **MINOR**: New features that are backward compatible
- **PATCH**: Bug fixes and improvements that are backward compatible

### Version Format

```
MAJOR.MINOR.PATCH[-PRERELEASE][+BUILD]

Examples:
1.0.0           # Release version
1.1.0           # Minor release
1.0.1           # Patch release
2.0.0-beta.1    # Pre-release version
1.0.0+build.123 # Build metadata
```

### Version Constraints

When specifying version requirements:

```
1.0.0           # Exact version
^1.0.0          # Compatible with 1.0.0 (>=1.0.0, <2.0.0)
~1.0.0          # Approximately 1.0.0 (>=1.0.0, <1.1.0)
>=1.0.0         # Greater than or equal to 1.0.0
>=1.0.0, <2.0.0 # Range
```

## Version Components

Different components of the workspace have their own versions:

### Workspace Version

The overall workspace version indicates the maturity and feature set:

- **0.x.y**: Alpha/Beta - Unstable, breaking changes expected
- **1.x.y**: Stable - Production ready, backward compatibility maintained
- **2.x.y**: Major evolution - Significant new capabilities

### Template Versions

Each template has its own version:

```yaml
template:
  name: "nestjs-service"
  version: "1.2.3"
  compatibility:
    nestjs: ">=9.0.0"
    typescript: ">=4.8.0"
```

### Boilerplate Versions

Each boilerplate has its own version:

```yaml
boilerplate:
  name: "nestjs-microservice"
  version: "2.1.0"
  compatibility:
    workspace: ">=1.0.0"
    node: ">=16.0.0"
```

### Rule Versions

Workspace rules are versioned:

```yaml
rules:
  version: "1.0.0"
  rules:
    - id: "project-isolation"
      version: "1.0.0"
      description: "Each project is isolated by default"
```

### Metadata Schema Version

The metadata schema has its own version:

```yaml
metadata:
  schema_version: "1.0"
  version: "1.0.0"
```

## Change Types

### MAJOR Changes (Breaking)

Breaking changes require a MAJOR version bump:

**Examples**:
- Removing a required field from metadata
- Changing the structure of generated code
- Removing a template or boilerplate
- Changing rule enforcement behavior
- Modifying API signatures

**Migration Required**: Yes
**Backward Compatibility**: No
**Grace Period**: 2 releases (minimum 3 months)

### MINOR Changes (Features)

New features require a MINOR version bump:

**Examples**:
- Adding a new template
- Adding a new boilerplate
- Adding a new rule
- Adding a new generator
- Adding a new validator

**Migration Required**: No
**Backward Compatibility**: Yes
**Grace Period**: None

### PATCH Changes (Fixes)

Bug fixes and improvements require a PATCH version bump:

**Examples**:
- Fixing a bug in a template
- Improving error messages
- Optimizing performance
- Fixing documentation
- Fixing a validation rule

**Migration Required**: No
**Backward Compatibility**: Yes
**Grace Period**: None

### Pre-Release Versions

Pre-release versions are used for testing:

**Format**: `MAJOR.MINOR.PATCH-PRERELEASE`

**Examples**:
- `1.0.0-alpha.1` - Alpha release
- `1.0.0-beta.1` - Beta release
- `1.0.0-rc.1` - Release candidate

**Stability**: Unstable, breaking changes possible
**Support**: Limited support
**Upgrade Path**: To stable release

## Release Process

### Release Planning

1. **Identify Changes**: Collect all changes since last release
2. **Categorize**: Categorize as MAJOR, MINOR, or PATCH
3. **Determine Version**: Calculate new version number
4. **Plan Timeline**: Schedule release date
5. **Communicate**: Announce upcoming release

### Release Preparation

1. **Update Changelog**: Document all changes
2. **Update Documentation**: Update affected documentation
3. **Create Release Branch**: Create release branch from main
4. **Update Version**: Update version numbers
5. **Create Release Notes**: Write comprehensive release notes

### Release Validation

1. **Run Tests**: Run all tests
2. **Test Migrations**: Test migration procedures
3. **Test Compatibility**: Test with sample projects
4. **Security Review**: Review for security issues
5. **Performance Check**: Verify performance

### Release Publishing

1. **Tag Release**: Create git tag for release
2. **Build Artifacts**: Build release artifacts
3. **Publish**: Publish to registries
4. **Announce**: Announce release to community
5. **Update Docs**: Update documentation

### Post-Release

1. **Monitor**: Monitor for issues
2. **Support**: Provide support for issues
3. **Patch**: Release patches for critical issues
4. **Feedback**: Collect feedback from users

### Release Timeline

| Phase | Duration | Activities |
|-------|----------|------------|
| Planning | 1 week | Identify changes, plan release |
| Preparation | 1 week | Update docs, create branch |
| Validation | 1 week | Run tests, test migrations |
| Publishing | 1 day | Tag, build, publish |
| Support | Ongoing | Monitor, support, patch |

## Changelog Management

### Changelog Format

The workspace maintains a CHANGELOG.md file:

```markdown
# Changelog

All notable changes to this project are documented in this file.

## [1.1.0] - 2024-01-15

### Added
- New GraphQL template for microservices
- Support for custom validators
- Improved error messages

### Changed
- Updated NestJS boilerplate to v10
- Improved performance of metadata sync

### Fixed
- Fixed bug in template substitution
- Fixed issue with cross-project references

### Deprecated
- Old REST template (use new GraphQL template)

### Removed
- Removed legacy boilerplate

### Security
- Fixed security vulnerability in validation

## [1.0.0] - 2024-01-01

### Added
- Initial release
- Core metadata system
- Template engine
- Boilerplate system
```

### Changelog Sections

Each release includes:

- **Added**: New features and capabilities
- **Changed**: Changes to existing features
- **Fixed**: Bug fixes
- **Deprecated**: Features being phased out
- **Removed**: Features that were removed
- **Security**: Security fixes and improvements

### Changelog Guidelines

When updating changelog:

1. **Be Descriptive**: Clearly describe what changed
2. **Be Specific**: Include affected components
3. **Be Organized**: Group related changes
4. **Be Consistent**: Use consistent format
5. **Be Timely**: Update as changes are made

### Changelog Automation

Changelog can be generated from commit messages:

```bash
# Generate changelog from commits
git log --oneline v1.0.0..HEAD | grep -E "^[a-f0-9]+ (feat|fix|docs|style|refactor|perf|test|chore):"
```

## Migration Guides

### When to Provide Migration Guide

Provide migration guides for:

- MAJOR version changes (breaking changes)
- Significant MINOR changes (new required fields)
- Deprecated features (moving to new approach)
- Significant PATCH changes (behavior changes)

### Migration Guide Structure

```markdown
# Migration Guide: v1.0.0 → v2.0.0

## Overview
Summary of major changes and why they were made.

## Breaking Changes
List of breaking changes and their impact.

## Migration Steps

### Step 1: Update Metadata
Instructions for updating metadata.

### Step 2: Update Templates
Instructions for updating templates.

### Step 3: Validate Changes
Instructions for validating changes.

## Troubleshooting
Common issues and solutions.

## Support
How to get help with migration.
```

### Migration Automation

Provide tools to automate migration:

```bash
# Automated migration
wst migrate v1.0.0 v2.0.0

# Dry run
wst migrate v1.0.0 v2.0.0 --dry-run

# Rollback
wst migrate rollback
```

## Backward Compatibility

### Compatibility Guarantees

The workspace guarantees:

- **MINOR Versions**: Backward compatible
- **PATCH Versions**: Backward compatible
- **MAJOR Versions**: Breaking changes allowed

### Compatibility Testing

Before release, test:

1. **Existing Projects**: Verify existing projects still work
2. **Existing Templates**: Verify existing templates still work
3. **Existing Rules**: Verify existing rules still work
4. **Existing Metadata**: Verify existing metadata still works

### Compatibility Matrix

Maintain a compatibility matrix:

```
| Workspace | Node | Rust | TypeScript |
|-----------|------|------|------------|
| 1.0.0     | 16+  | 1.70 | 4.8+       |
| 1.1.0     | 16+  | 1.70 | 4.8+       |
| 2.0.0     | 18+  | 1.75 | 5.0+       |
```

## Deprecation Policy

### Deprecation Process

When deprecating a feature:

1. **Announce**: Announce deprecation in release notes
2. **Document**: Document deprecation in code and docs
3. **Provide Alternative**: Provide alternative approach
4. **Grace Period**: Maintain for grace period
5. **Remove**: Remove after grace period

### Deprecation Timeline

| Phase | Duration | Activities |
|-------|----------|------------|
| Announcement | Release | Announce in release notes |
| Support | 2 releases | Continue supporting feature |
| Removal | Next release | Remove feature |

**Minimum Grace Period**: 3 months

### Deprecation Warnings

Include deprecation warnings in code:

```rust
#[deprecated(since = "1.1.0", note = "use new_function instead")]
pub fn old_function() {
    // Implementation
}
```

### Deprecation Documentation

Document deprecation:

```markdown
## Deprecated Features

### Old REST Template (Deprecated in 1.1.0)

**Status**: Deprecated, will be removed in 2.0.0

**Reason**: Replaced by new GraphQL template

**Migration**: See [Migration Guide](MIGRATION.md)

**Alternative**: Use new GraphQL template
```

## Version Numbering Examples

### Scenario 1: Bug Fix

```
Current: 1.2.3
Change: Fix bug in template substitution
New Version: 1.2.4
Type: PATCH
```

### Scenario 2: New Feature

```
Current: 1.2.4
Change: Add new GraphQL template
New Version: 1.3.0
Type: MINOR
```

### Scenario 3: Breaking Change

```
Current: 1.3.0
Change: Change metadata schema structure
New Version: 2.0.0
Type: MAJOR
Migration: Required
```

### Scenario 4: Pre-Release

```
Current: 1.3.0
Change: Beta version of new feature
New Version: 2.0.0-beta.1
Type: Pre-release
Stability: Unstable
```

## Tools and Automation

### Version Management

```bash
# Check current version
wst version

# Update version
wst version set 1.1.0

# Show version history
wst version history
```

### Release Automation

```bash
# Create release
wst release create 1.1.0

# Publish release
wst release publish 1.1.0

# Create release notes
wst release notes 1.1.0
```

### Migration Tools

```bash
# Check compatibility
wst compatibility check 1.0.0 2.0.0

# Perform migration
wst migrate 1.0.0 2.0.0

# Verify migration
wst migrate verify
```

## Questions and Support

For questions about versioning:

- **Version Questions**: See this document
- **Migration Help**: See migration guides
- **Release Questions**: Contact maintainers
- **Support**: See CONTRIBUTING.md

---

**Last Updated**: 2024-01-01
**Version**: 1.0.0
**Maintained By**: Workspace Maintainers
