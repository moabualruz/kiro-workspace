# Breaking Changes Policy

## Overview

This document defines the policy for breaking changes in the workspace, including deprecation periods, communication strategies, and migration paths.

## Breaking Change Definition

A breaking change is any modification that requires users to update their code, configuration, or processes to maintain compatibility. This includes:

- **API Changes**: Removed or renamed functions, classes, or interfaces
- **Configuration Changes**: Renamed or removed configuration properties
- **Directory Structure Changes**: Reorganized boilerplate or template structure
- **Dependency Changes**: Major version upgrades of required frameworks
- **Behavior Changes**: Altered default behavior or processing logic
- **File Format Changes**: Changes to configuration file formats or schemas

## Deprecation Policy

### Deprecation Timeline

All breaking changes follow a minimum deprecation timeline:

```
Release N (MINOR)     → Deprecation announced
Release N+1 (MINOR)   → Deprecation period (minimum 1 month)
Release N+2 (MAJOR)   → Breaking change implemented
```

**Minimum Duration**: 2 MINOR releases or 3 months, whichever is longer

### Deprecation Announcement

When deprecating a component:

1. **Add Deprecation Notice**

   ```markdown
   > **⚠️ DEPRECATED**: This component is deprecated as of v1.5.0 and will be removed in v2.0.0.
   > 
   > **Reason**: [Explain why]
   > 
   > **Replacement**: Use [new component] instead.
   > 
   > **Migration**: See [MIGRATION.md](./MIGRATION.md) for upgrade instructions.
   > 
   > **Sunset Date**: [DATE]
   ```

2. **Update Documentation**
   - Add deprecation notice to README
   - Add deprecation notice to code comments
   - Add deprecation notice to API documentation

3. **Provide Migration Path**
   - Document how to migrate
   - Provide code examples
   - Provide automated migration tools if possible

4. **Update CHANGELOG.md**
   - Document deprecation
   - Link to migration guide

### Deprecation Exceptions

Breaking changes may be implemented immediately (without deprecation period) in these cases:

- **Security Issues**: Critical security vulnerabilities
- **Bug Fixes**: Fixing incorrect behavior that contradicts documentation
- **Pre-Release Versions**: Alpha/Beta versions (marked as unstable)
- **Major Version Jumps**: Explicitly planned breaking changes (v1.x → v2.0)

## Breaking Change Categories

### Category 1: Boilerplate Structure Changes

**Examples**:

- Reorganizing directory structure
- Renaming modules or packages
- Changing file organization

**Deprecation Period**: 2 MINOR releases (minimum 3 months)

**Migration Effort**: Medium (1-4 hours per project)

**Example**:

```markdown
## v2.0.0 - Modular Monolith Structure

### Breaking Change: Module Organization

**Old Structure**:
```

src/main/kotlin/com/example/
├── domain/
├── application/
├── infrastructure/
└── interfaces/

```

**New Structure**:
```

modules/
├── shared/
│   └── src/main/kotlin/com/example/shared/
├── identity/
│   └── src/main/kotlin/com/example/identity/
└── orders/
    └── src/main/kotlin/com/example/orders/

```

**Migration**: See [MIGRATION.md](./MIGRATION.md#module-reorganization)
```

### Category 2: API/Configuration Changes

**Examples**:

- Renamed configuration properties
- Changed API endpoints
- Modified function signatures

**Deprecation Period**: 2 MINOR releases (minimum 3 months)

**Migration Effort**: Low to Medium (30 minutes - 2 hours)

**Example**:

```markdown
## v1.5.0 - Configuration Property Rename

### Breaking Change: Multi-Tenant Configuration

**Old Property**:
```yaml
app:
  tenant:
    isolation-strategy: schema-per-tenant
```

**New Property**:

```yaml
app:
  multi-tenancy:
    isolation-mode: schema-per-tenant
```

**Deprecation**: Old property still works in v1.5.0 with warning
**Removal**: Old property removed in v2.0.0

**Migration**: Update `application.yml` with new property names

```

### Category 3: Dependency Version Changes

**Examples**:
- Spring Boot 3.2 → 3.4
- Kotlin 1.9 → 2.0
- Flutter 3.19 → 3.24

**Deprecation Period**: 1 MINOR release (minimum 1 month)

**Migration Effort**: Medium to High (2-8 hours per project)

**Example**:
```markdown
## v2.0.0 - Spring Boot 3.4 Upgrade

### Breaking Change: Spring Boot Version

**Old Version**: Spring Boot 3.2.x
**New Version**: Spring Boot 3.4.x

**Breaking Changes in Spring Boot 3.4**:
- [List specific breaking changes]
- [Link to Spring Boot migration guide]

**Migration**: See [MIGRATION.md](./MIGRATION.md#spring-boot-upgrade)
```

### Category 4: Behavior Changes

**Examples**:

- Changed default behavior
- Modified processing logic
- Altered error handling

**Deprecation Period**: 2 MINOR releases (minimum 3 months)

**Migration Effort**: Low to High (depends on impact)

**Example**:

```markdown
## v1.6.0 - Tenant Context Propagation

### Breaking Change: Default Tenant Isolation

**Old Behavior**: Tenant context not automatically propagated to async tasks
**New Behavior**: Tenant context automatically propagated to async tasks

**Impact**: Async tasks now run with correct tenant context by default

**Migration**: Review async task implementations to ensure they don't duplicate tenant context
```

## Communication Strategy

### Announcement Timeline

1. **Announcement** (MINOR release)
   - Update CHANGELOG.md
   - Add deprecation notices to documentation
   - Create migration guide
   - Announce in release notes

2. **Transition Period** (1-2 MINOR releases)
   - Keep deprecated component functional
   - Show deprecation warnings
   - Gather community feedback
   - Refine migration guide

3. **Removal** (MAJOR release)
   - Remove deprecated component
   - Document in BREAKING-CHANGES.md
   - Provide final migration guide
   - Announce in release notes

### Communication Channels

- **CHANGELOG.md**: Detailed technical changes
- **BREAKING-CHANGES.md**: This document
- **MIGRATION.md**: Step-by-step migration guides
- **Release Notes**: High-level summary
- **Documentation**: Updated guides and examples

## Migration Guides

### Migration Guide Template

```markdown
## Migrating from v1.x to v2.0

### Overview
[Brief description of changes]

### Step 1: [First Step]
[Detailed instructions]

### Step 2: [Second Step]
[Detailed instructions]

### Verification
[How to verify the migration was successful]

### Troubleshooting
[Common issues and solutions]

### Examples
[Before and after code examples]
```

### Example: Module Reorganization Migration

```markdown
## Migrating Module Structure

### Before (v1.x)
```

src/main/kotlin/com/example/
├── domain/
├── application/
├── infrastructure/
└── interfaces/

```

### After (v2.0)
```

modules/
├── shared/
│   └── src/main/kotlin/com/example/shared/
├── identity/
│   └── src/main/kotlin/com/example/identity/
└── orders/
    └── src/main/kotlin/com/example/orders/

```

### Migration Steps

1. Create new module structure
2. Move code to appropriate modules
3. Update imports
4. Update build configuration
5. Run tests
```


## Versioning for Breaking Changes

### Major Version Bumps

Breaking changes trigger MAJOR version bumps:

- `1.0.0` → `2.0.0` (breaking changes)
- `2.0.0` → `3.0.0` (breaking changes)

### Multiple Breaking Changes

If multiple breaking changes are planned:

- Group them in a single MAJOR release
- Announce all changes together
- Provide comprehensive migration guide
- Allow longer deprecation period (6 months recommended)

## Breaking Changes Log

### v2.0.0 (Planned)

**Release Date**: [DATE]

**Breaking Changes**:

1. Module structure reorganization
2. Spring Boot 3.4 upgrade
3. Kotlin 2.0 upgrade
4. Multi-tenancy configuration changes
5. Event-driven architecture changes

**Migration Guide**: See [MIGRATION.md](./MIGRATION.md)

**Deprecation Started**: v1.5.0
**Deprecation Period**: 6 months

### v1.5.0 (Current)

**Release Date**: [DATE]

**Deprecations**:

1. Old module structure (deprecated, will be removed in v2.0.0)
2. Old configuration properties (deprecated, will be removed in v2.0.0)

## Feedback and Exceptions

### Requesting Deprecation Period Extension

If you need more time to migrate:

1. Create an issue in the workspace repository
2. Explain your situation
3. Request extension period
4. Provide timeline for migration

**Note**: Extensions are considered on a case-by-case basis

### Reporting Breaking Change Issues

If you encounter issues during migration:

1. Create an issue with:
   - Version you're upgrading from
   - Version you're upgrading to
   - Error messages
   - Reproduction steps
   - Your project configuration

2. Include:
   - Framework versions
   - Project structure
   - Configuration files (sanitized)

## References

- [WORKSPACE-VERSIONING.md](./WORKSPACE-VERSIONING.md) - Versioning strategy
- [UPGRADE-GUIDE.md](./UPGRADE-GUIDE.md) - Upgrade instructions
- [MIGRATION.md](./MIGRATION.md) - Migration guides
- [CHANGELOG.md](./CHANGELOG.md) - Version history
