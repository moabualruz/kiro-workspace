# Migration Guide: wst → AutoHelper

This guide helps you migrate from the legacy `wst` command to the new `autohelper` command.

## Overview

The workspace automation tool has been renamed from `wst` (Workspace Tools) to `autohelper` to better reflect its purpose as an AI-augmented workspace automation system. This migration guide provides step-by-step instructions for updating your workflows and configuration.

## Migration Timeline

The migration follows a phased approach to minimize disruption:

- **Phase 1 (Months 1-3)**: Both `wst` and `autohelper` commands work identically
- **Phase 2 (Months 4-6)**: `wst` shows deprecation warnings but still works
- **Phase 3 (Months 7-9)**: `wst` requires explicit `--allow-deprecated` flag
- **Phase 4 (Month 10+)**: `wst` command removed entirely

## Breaking Changes

### Command Name

**Before:**

```bash
wst project create --name my-project
wst generate --template entity
wst test --filter my-project
```

**After:**

```bash
autohelper project create --name my-project
autohelper generate --template entity
autohelper test --filter my-project
```

**Migration:** Replace `wst` with `autohelper` in all scripts and documentation.

### Configuration Location

**Before:**

```
~/.workspace/config.yaml
~/.workspace/config.json
```

**After:**

```
~/.config/autohelper/config.json
```

**Migration:** Run `autohelper migrate config` to automatically migrate your configuration.

### Metadata Format

**Before:** JSON format with legacy structure

**After:** YAML format with new structure

**Migration:** Run `autohelper migrate metadata` to automatically convert metadata.

### Command Aliases

**Before:** No command aliases

**After:** `wst` is an alias for `autohelper` (during transition period)

**Migration:** No action required during transition period. Update scripts before Phase 4.

## Non-Breaking Changes

### All Commands

- All `wst` commands work with `autohelper`
- Command syntax unchanged
- Options and flags unchanged
- Output format unchanged

### Configuration

- Legacy configuration still supported
- Automatic migration on first run
- Backward compatibility maintained

## Step-by-Step Migration

### Step 1: Update Installation

If you installed `wst` via package manager:

```bash
# Uninstall old version
cargo uninstall wst

# Install new version
cargo install autohelper
```

Or if using a binary:

```bash
# Download and install autohelper binary
# See installation instructions at https://docs.workspace.dev/install
```

### Step 2: Verify Installation

```bash
# Check that autohelper is installed
autohelper --version

# Check that wst still works (during transition period)
wst --version
```

### Step 3: Migrate Configuration

```bash
# Automatically migrate configuration
autohelper migrate config

# Check migration status
autohelper migrate status
```

### Step 4: Update Scripts and Documentation

Replace all occurrences of `wst` with `autohelper`:

**Bash scripts:**

```bash
# Before
#!/bin/bash
wst project create --name my-project
wst generate --template entity

# After
#!/bin/bash
autohelper project create --name my-project
autohelper generate --template entity
```

**CI/CD pipelines:**

```yaml
# Before
- run: wst test --filter my-project

# After
- run: autohelper test --filter my-project
```

**Documentation:**

- Update README files
- Update wiki pages
- Update team documentation
- Update runbooks

### Step 5: Test Migration

```bash
# Run a test command with new name
autohelper project list

# Verify configuration was migrated
autohelper standards show

# Check migration status
autohelper migrate status
```

### Step 6: Rollback (if needed)

If you encounter issues during migration:

```bash
# Rollback configuration
autohelper migrate rollback

# This restores the backup configuration created during migration
```

## Common Scenarios

### Scenario 1: Automated Scripts

**Problem:** You have many scripts using `wst` command

**Solution:**

```bash
# Find all scripts using wst
grep -r "wst " . --include="*.sh" --include="*.bash"

# Use sed to replace wst with autohelper
find . -name "*.sh" -o -name "*.bash" | xargs sed -i 's/wst /autohelper /g'

# Verify changes
grep -r "autohelper " . --include="*.sh" --include="*.bash"
```

### Scenario 2: Docker Images

**Problem:** Your Docker image uses `wst` command

**Solution:**

```dockerfile
# Before
FROM rust:latest
RUN cargo install wst

# After
FROM rust:latest
RUN cargo install autohelper
```

### Scenario 3: CI/CD Pipelines

**Problem:** Your CI/CD pipeline uses `wst` command

**Solution:**

```yaml
# GitHub Actions
- name: Run workspace automation
  run: autohelper generate --project my-project

# GitLab CI
script:
  - autohelper generate --project my-project

# Jenkins
sh 'autohelper generate --project my-project'
```

### Scenario 4: Team Workflows

**Problem:** Your team uses `wst` in daily workflows

**Solution:**

1. Announce migration timeline to team
2. Provide this migration guide
3. Update team documentation
4. Schedule training session if needed
5. Monitor migration progress with `autohelper migrate status`

## Migration Commands

### Check Migration Status

```bash
autohelper migrate status
```

Shows:

- Number of `wst` command usages
- Number of `autohelper` command usages
- Migration percentage
- Whether migration is complete

### Migrate Configuration

```bash
autohelper migrate config
```

Automatically:

1. Detects legacy configuration
2. Creates backup
3. Converts to new format
4. Validates new configuration
5. Writes new configuration

### Migrate Metadata

```bash
autohelper migrate metadata
```

Automatically:

1. Detects legacy metadata
2. Creates backup
3. Converts to new format
4. Validates new metadata
5. Writes new metadata

### Rollback Migration

```bash
autohelper migrate rollback
```

Restores:

- Configuration backup
- Metadata backup
- Previous state

### Check Migration Readiness

```bash
autohelper migrate check
```

Verifies:

- All scripts updated
- All documentation updated
- Configuration migrated
- Metadata migrated
- No legacy command usage

## Troubleshooting

### Issue: "wst command not found"

**Solution:** Install `autohelper` or use the `--allow-deprecated` flag during Phase 3.

```bash
# Install autohelper
cargo install autohelper

# Or use legacy command with flag (Phase 3 only)
wst --allow-deprecated project list
```

### Issue: Configuration not migrated

**Solution:** Run migration manually.

```bash
autohelper migrate config
```

### Issue: Scripts still using `wst`

**Solution:** Update scripts to use `autohelper`.

```bash
# Find scripts using wst
grep -r "wst " . --include="*.sh"

# Update scripts
sed -i 's/wst /autohelper /g' script.sh
```

### Issue: Rollback needed

**Solution:** Use rollback command.

```bash
autohelper migrate rollback
```

## FAQ

### Q: Do I have to migrate immediately?

**A:** No. During Phase 1 and 2, both `wst` and `autohelper` work identically. You can migrate at your own pace.

### Q: Will my scripts break?

**A:** No. During the transition period (Phases 1-3), `wst` commands continue to work. Update scripts before Phase 4 when `wst` is removed.

### Q: Can I use both `wst` and `autohelper`?

**A:** Yes, during the transition period. Both commands work identically and share the same configuration.

### Q: What if I find a bug during migration?

**A:** Report the bug and use `autohelper migrate rollback` to restore the previous state.

### Q: How long is the transition period?

**A:** Approximately 10 months across 4 phases. See Migration Timeline section.

### Q: Can I skip the migration?

**A:** No. After Phase 4, only `autohelper` is supported. Plan your migration accordingly.

### Q: What about team members?

**A:** Share this migration guide with your team. Coordinate migration to minimize disruption.

## Support

For migration support:

1. Check this guide for common scenarios
2. Run `autohelper migrate check` to verify readiness
3. Use `autohelper migrate status` to track progress
4. Report issues at <https://github.com/workspace-automation/autohelper/issues>

## Summary

The migration from `wst` to `autohelper` is straightforward:

1. Install `autohelper`
2. Run `autohelper migrate config`
3. Update scripts and documentation
4. Test with `autohelper` commands
5. Monitor migration progress

The transition period provides ample time to update your workflows without disruption.
