# Workspace Versioning Strategy

## Overview

This workspace uses **Semantic Versioning (SemVer)** for all releases, combined with **Calendar Versioning (CalVer)** for tracking release dates. This hybrid approach provides both semantic meaning and temporal context.

## Versioning Format

```
MAJOR.MINOR.PATCH-PRERELEASE+BUILD
YYYY.MM.PATCH-PRERELEASE+BUILD
```

### Components

- **MAJOR**: Significant breaking changes or major feature releases
- **MINOR**: New features, enhancements, or non-breaking additions
- **PATCH**: Bug fixes, documentation updates, or minor improvements
- **PRERELEASE**: Optional pre-release identifier (alpha, beta, rc)
- **BUILD**: Optional build metadata (commit hash, build number)

### Examples

- `1.0.0` - Initial stable release
- `1.2.3` - Patch release with bug fixes
- `2.0.0` - Major version with breaking changes
- `2024.11.0` - Calendar-based release (November 2024)
- `2.0.0-beta.1` - Beta pre-release
- `2.0.0-rc.1+build.123` - Release candidate with build metadata

## Release Cycle

### Major Releases (MAJOR)

**Frequency**: Annually or as needed for significant changes

**Triggers**:
- Breaking changes to boilerplate structure
- Removal of deprecated components
- Major framework version upgrades (e.g., Spring Boot 3.x → 4.x)
- Significant architectural changes

**Process**:
1. Plan breaking changes 2-3 releases in advance
2. Deprecate affected components in MINOR releases
3. Document migration path in MIGRATION.md
4. Release with comprehensive CHANGELOG entry
5. Provide upgrade guide with step-by-step instructions

### Minor Releases (MINOR)

**Frequency**: Monthly or as features are completed

**Triggers**:
- New boilerplates or templates
- New knowledge base articles
- New best practices guides
- New operational playbooks
- Feature additions to existing components
- Non-breaking enhancements

**Process**:
1. Collect features and enhancements
2. Update CHANGELOG.md
3. Tag release with version
4. Publish release notes

### Patch Releases (PATCH)

**Frequency**: As needed (weekly or more frequently)

**Triggers**:
- Bug fixes in boilerplates
- Documentation corrections
- Typo fixes
- Minor improvements
- Security patches

**Process**:
1. Fix issue
2. Update CHANGELOG.md
3. Tag release
4. No formal release notes required (changelog is sufficient)

## Pre-Release Versions

### Alpha (α)

**Format**: `X.Y.Z-alpha.N`

**Use Cases**:
- Early feature previews
- Experimental boilerplates
- Proof-of-concept implementations

**Stability**: Unstable, breaking changes possible

**Support**: No support, for testing only

### Beta (β)

**Format**: `X.Y.Z-beta.N`

**Use Cases**:
- Feature-complete but not fully tested
- Ready for community feedback
- Approaching stability

**Stability**: Mostly stable, minor breaking changes possible

**Support**: Limited support, feedback encouraged

### Release Candidate (RC)

**Format**: `X.Y.Z-rc.N`

**Use Cases**:
- Final testing before release
- All features complete
- Ready for production use

**Stability**: Stable, no breaking changes expected

**Support**: Full support

## Deprecation Policy

### Deprecation Timeline

1. **Announcement** (MINOR release):
   - Mark component as deprecated
   - Add deprecation notice to documentation
   - Provide migration path
   - Set sunset date (minimum 2 releases or 3 months)

2. **Transition Period** (1-2 MINOR releases):
   - Component remains functional
   - Deprecation warnings in documentation
   - Migration guides available
   - Community feedback incorporated

3. **Removal** (MAJOR release):
   - Component removed
   - Documented in BREAKING-CHANGES.md
   - Migration guide provided

### Deprecation Notice Format

```markdown
> **⚠️ DEPRECATED**: This component is deprecated as of v2.1.0 and will be removed in v3.0.0.
> 
> **Reason**: [Explain why]
> 
> **Migration**: See [MIGRATION.md](./MIGRATION.md) for upgrade instructions.
> 
> **Timeline**: Sunset date: [DATE]
```

## Version Tracking

### workspace-version.yml

Located at workspace root, tracks current version and metadata:

```yaml
version: "2.0.0"
releaseDate: "2024-11-15"
codeName: "Enterprise Foundation"
status: "stable"
supportedUntil: "2025-11-15"
nextMajor: "3.0.0"
nextMajorPlanned: "2025-11-15"
```

### Version Bumping Process

1. **Determine version type**: MAJOR, MINOR, or PATCH
2. **Update workspace-version.yml**
3. **Update CHANGELOG.md**
4. **Create git tag**: `git tag -a v2.0.0 -m "Release v2.0.0"`
5. **Push tag**: `git push origin v2.0.0`
6. **Create release notes** on GitHub/GitLab

## Compatibility Matrix

### Boilerplate Versions

Each boilerplate maintains its own version aligned with workspace version:

```
workspace/
├── boilerplates/
│   ├── kotlin-spring-boot-enterprise/
│   │   └── VERSION: 2.0.0 (matches workspace)
│   ├── flutter-melos-monorepo/
│   │   └── VERSION: 2.0.0 (matches workspace)
│   └── [other boilerplates]/
│       └── VERSION: 2.0.0 (matches workspace)
```

### Framework Compatibility

Document minimum and maximum framework versions:

```markdown
## Compatibility

- **Spring Boot**: 3.2.x - 3.4.x
- **Kotlin**: 1.9.x - 2.0.x
- **Flutter**: 3.19.x - 3.24.x
- **PostgreSQL**: 14.x - 16.x
- **Kafka**: 3.5.x - 3.7.x
```

## Long-Term Support (LTS)

### LTS Releases

Designated releases receive extended support:

- **LTS Duration**: 2 years from release date
- **Patch Support**: Security and critical bug fixes only
- **No New Features**: LTS versions receive no new features
- **Marked in CHANGELOG**: `[LTS]` prefix

### Current LTS Versions

- `1.0.0` - LTS until [DATE]
- `2.0.0` - LTS until [DATE]

## Breaking Changes

See [BREAKING-CHANGES.md](./BREAKING-CHANGES.md) for detailed breaking change policy and examples.

## References

- [Semantic Versioning](https://semver.org/)
- [Calendar Versioning](https://calver.org/)
- [Python PEP 440](https://www.python.org/dev/peps/pep-0440/)
- [Node.js Versioning](https://nodejs.org/en/about/releases/)
