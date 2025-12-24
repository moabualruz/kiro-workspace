# Workspace Upgrade Guide

## Overview

This guide provides step-by-step instructions for upgrading to new workspace versions. Each version may introduce new features, improvements, or breaking changes.

## Before You Upgrade

### Prerequisites

- Review [BREAKING-CHANGES.md](./BREAKING-CHANGES.md) for your target version
- Backup your project configuration
- Review the [CHANGELOG.md](./CHANGELOG.md) for detailed changes
- Ensure your projects are using compatible framework versions

### Compatibility Check

```bash
# Check current workspace version
cat workspace-version.yml | grep version

# Check your project's framework versions
# For Spring Boot projects
grep "spring-boot" boilerplates/kotlin-spring-boot-enterprise/build.gradle.kts

# For Flutter projects
grep "flutter:" boilerplates/flutter-melos-monorepo/pubspec.yaml
```

## Upgrade Paths

### Minor Version Upgrades (1.x → 1.y)

**Risk Level**: Low

**Time Required**: 15-30 minutes

**Steps**:

1. **Review Changes**
   ```bash
   # Read the changelog for your version
   cat CHANGELOG.md | grep -A 20 "## [1.y.0]"
   ```

2. **Update Boilerplates**
   ```bash
   # Pull latest workspace changes
   git pull origin main
   
   # Update boilerplate references in your projects
   # (Usually just documentation and examples)
   ```

3. **Update Documentation**
   - Review new best practices guides
   - Update project README if referencing workspace patterns
   - Check for new templates or examples

4. **Test Your Projects**
   ```bash
   # Run your project tests
   cd projects/your-project
   npm test  # or equivalent for your language
   ```

5. **Commit Changes**
   ```bash
   git add .
   git commit -m "chore: upgrade workspace to v1.y.0"
   ```

### Major Version Upgrades (1.x → 2.0)

**Risk Level**: High

**Time Required**: 2-8 hours per project

**Steps**:

1. **Read Migration Guide**
   ```bash
   # Review the migration guide for your version
   cat MIGRATION.md
   ```

2. **Review Breaking Changes**
   ```bash
   # Understand what changed
   cat BREAKING-CHANGES.md | grep -A 50 "## Version 2.0.0"
   ```

3. **Create Upgrade Branch**
   ```bash
   git checkout -b upgrade/workspace-2.0.0
   ```

4. **Update Project Structure** (if applicable)
   - Follow migration guide for directory structure changes
   - Update configuration files
   - Update imports and references

5. **Update Dependencies**
   ```bash
   # For Spring Boot projects
   ./gradlew clean build
   
   # For Flutter projects
   flutter pub upgrade
   ```

6. **Update Code**
   - Replace deprecated APIs with new ones
   - Update configuration patterns
   - Update test fixtures

7. **Run Full Test Suite**
   ```bash
   # Comprehensive testing
   npm test -- --coverage
   flutter test
   ```

8. **Update Documentation**
   - Update README files
   - Update architecture documentation
   - Update deployment guides

9. **Code Review**
   - Have team review changes
   - Verify all tests pass
   - Check for missed deprecations

10. **Merge and Deploy**
    ```bash
    git add .
    git commit -m "chore: upgrade workspace to v2.0.0"
    git push origin upgrade/workspace-2.0.0
    # Create pull request and merge after review
    ```

## Version-Specific Upgrade Guides

### Upgrading to v2.0.0

**Key Changes**:
- Modular monolith architecture introduced
- Spring Boot 3.4 + Kotlin 2.0 required
- Multi-tenancy patterns standardized
- Event-driven architecture enhanced

**Migration Steps**:

1. **Update Spring Boot Projects**
   ```bash
   # Update build.gradle.kts
   # Change: spring-boot 3.2.x → 3.4.x
   # Change: kotlin 1.9.x → 2.0.x
   ```

2. **Update Module Structure**
   ```bash
   # Reorganize packages to match modular monolith pattern
   # Old: src/main/kotlin/com/example/
   # New: modules/*/src/main/kotlin/com/example/
   ```

3. **Update Configuration**
   ```yaml
   # application.yml changes
   # Add multi-tenant configuration
   # Add event-driven settings
   ```

4. **Update Tests**
   - Update test containers configuration
   - Update integration test setup
   - Update mock data

5. **Verify Deployment**
   - Test monolith mode
   - Test microservices mode
   - Verify observability integration

### Upgrading to v1.5.0

**Key Changes**:
- Flutter 3.24 support
- New observability stack documentation
- Enhanced security patterns

**Migration Steps**:

1. **Update Flutter Projects**
   ```bash
   flutter upgrade
   flutter pub upgrade
   ```

2. **Update Observability**
   - Review new OpenTelemetry patterns
   - Update instrumentation if needed

3. **Review Security Updates**
   - Check for new security best practices
   - Update authentication patterns if applicable

## Rollback Procedure

If you encounter issues after upgrading:

1. **Identify the Issue**
   ```bash
   # Check error logs
   # Review recent changes
   ```

2. **Rollback to Previous Version**
   ```bash
   # Revert to previous commit
   git revert HEAD
   
   # Or reset to previous tag
   git reset --hard v1.x.0
   ```

3. **Report the Issue**
   - Document the problem
   - Create an issue in the workspace repository
   - Include error logs and reproduction steps

4. **Wait for Patch**
   - A patch release will be issued
   - Upgrade to the patched version

## Troubleshooting

### Common Issues

#### Issue: Build Fails After Upgrade

**Solution**:
```bash
# Clear build cache
./gradlew clean
flutter clean

# Rebuild
./gradlew build
flutter pub get
```

#### Issue: Tests Fail After Upgrade

**Solution**:
1. Review test error messages
2. Check for deprecated test utilities
3. Update test fixtures
4. Consult BREAKING-CHANGES.md for test-related changes

#### Issue: Dependency Conflicts

**Solution**:
```bash
# Check dependency tree
./gradlew dependencies
flutter pub deps

# Resolve conflicts manually
# Update version constraints in build files
```

#### Issue: Configuration Not Recognized

**Solution**:
1. Review configuration schema changes
2. Update configuration files
3. Check for renamed properties
4. Consult BREAKING-CHANGES.md for config changes

### Getting Help

1. **Check Documentation**
   - Review BREAKING-CHANGES.md
   - Check MIGRATION.md
   - Review CHANGELOG.md

2. **Search Issues**
   - Look for similar issues in repository
   - Check closed issues for solutions

3. **Create an Issue**
   - Provide version information
   - Include error logs
   - Describe reproduction steps
   - Include your project configuration

## Upgrade Checklist

Use this checklist for major version upgrades:

- [ ] Read BREAKING-CHANGES.md
- [ ] Read MIGRATION.md
- [ ] Create upgrade branch
- [ ] Update dependencies
- [ ] Update project structure
- [ ] Update configuration
- [ ] Update code
- [ ] Run tests
- [ ] Update documentation
- [ ] Code review
- [ ] Merge changes
- [ ] Deploy to staging
- [ ] Test in staging
- [ ] Deploy to production

## Staying Updated

### Subscribe to Updates

- Watch the workspace repository
- Enable notifications for releases
- Review CHANGELOG.md regularly

### Regular Maintenance

- Upgrade to latest PATCH versions monthly
- Upgrade to latest MINOR versions quarterly
- Plan MAJOR version upgrades annually

### Security Updates

- Apply security patches immediately
- Review security advisories
- Update dependencies for security fixes

## References

- [CHANGELOG.md](./CHANGELOG.md) - Detailed version history
- [BREAKING-CHANGES.md](./BREAKING-CHANGES.md) - Breaking change policy
- [MIGRATION.md](./MIGRATION.md) - Migration guides
- [WORKSPACE-VERSIONING.md](./WORKSPACE-VERSIONING.md) - Versioning strategy
