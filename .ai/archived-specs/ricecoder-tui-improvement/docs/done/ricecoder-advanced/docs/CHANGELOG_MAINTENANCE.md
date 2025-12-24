# CHANGELOG Maintenance Guide

**Purpose**: Guidelines for maintaining CHANGELOG.md for Cargo publishing

---

## Overview

The CHANGELOG.md file is critical for Cargo publishing and user communication. It must be:

- ✅ Accurate and up-to-date
- ✅ Well-organized and easy to read
- ✅ Cargo-compatible format
- ✅ Semantic versioning compliant

---

## Format

RiceCoder uses [Keep a Changelog](https://keepachangelog.com/) format:

```markdown
## [Version] - YYYY-MM-DD

### Added
- New features

### Changed
- Modified features

### Fixed
- Bug fixes

### Removed
- Removed features

### Deprecated
- Deprecated features

### Security
- Security fixes
```

---

## Sections

### Added
New features and capabilities:

```markdown
### Added
- Feature description
- Another feature
- Third feature
```

### Changed
Changes to existing features:

```markdown
### Changed
- Modified behavior
- Improved performance
- Enhanced documentation
```

### Fixed
Bug fixes and corrections:

```markdown
### Fixed
- Fixed issue #123
- Corrected behavior
- Resolved edge case
```

### Removed
Removed features or functionality:

```markdown
### Removed
- Deprecated feature
- Old API
- Legacy support
```

### Deprecated
Features marked for future removal:

```markdown
### Deprecated
- Old API (use new API instead)
- Legacy feature (will be removed in v1.0)
```

### Security
Security fixes and updates:

```markdown
### Security
- Fixed vulnerability #456
- Enhanced input validation
- Improved API key handling
```

---

## Workflow

### During Development

1. **Create Unreleased Section**
   ```markdown
   ## [Unreleased]

   ### Added
   - New feature 1
   - New feature 2
   ```

2. **Add Changes as You Go**
   - Add to appropriate section
   - Keep entries brief and clear
   - Use present tense

3. **Update Before Release**
   - Review all entries
   - Ensure accuracy
   - Fix typos and formatting

### Before Release

1. **Prepare Release Section**
   ```markdown
   ## [0.1.72] - 2025-12-09

   ### Added
   - Feature 1
   - Feature 2
   ```

2. **Move Unreleased to Release**
   - Copy Unreleased section
   - Create new Unreleased section
   - Update version and date

3. **Verify Accuracy**
   - Check all entries are correct
   - Ensure no duplicates
   - Verify formatting

4. **Commit Changes**
   ```bash
   git add CHANGELOG.md
   git commit -m "Update CHANGELOG for v0.1.72"
   ```

---

## Entry Guidelines

### Be Specific

❌ **Bad**: "Fixed bugs"
✅ **Good**: "Fixed terminal resize handling in TUI"

### Use Present Tense

❌ **Bad**: "Added support for themes"
✅ **Good**: "Add support for themes"

### Reference Issues

✅ **Good**: "Fixed issue #123 - terminal crash on resize"

### Group Related Changes

✅ **Good**:
```markdown
### Added
- LSP integration for Rust
- LSP integration for TypeScript
- LSP integration for Python
```

### Keep Entries Brief

✅ **Good**: "Add support for custom themes"
❌ **Bad**: "Add comprehensive support for custom themes with hot-reload, persistence, and marketplace integration"

---

## Version Format

### Semantic Versioning

```
MAJOR.MINOR.PATCH

0.1.72
│ │ └─ Patch: Bug fixes, no new features
│ └─── Minor: New features, backward compatible
└───── Major: Breaking changes
```

### Date Format

Use ISO 8601 format: `YYYY-MM-DD`

```markdown
## [0.1.72] - 2025-12-09
```

---

## Release Checklist

Before releasing a new version:

- [ ] Version updated in Cargo.toml
- [ ] CHANGELOG.md updated with new version
- [ ] All entries are accurate
- [ ] Entries are well-organized
- [ ] No typos or formatting issues
- [ ] Date is correct (YYYY-MM-DD)
- [ ] Unreleased section is empty or removed
- [ ] Changes are committed to git

---

## Examples

### Good CHANGELOG Entry

```markdown
## [0.1.72] - 2025-12-09

### Added
- Installation scripts for all platforms
- Curl-based remote installation
- Comprehensive installation documentation

### Changed
- Updated all installation URLs to GitHub raw content
- Improved installation documentation structure

### Fixed
- Removed references to non-existent install.ricecoder.dev domain
- Fixed Docker image references
- Updated all installation examples

### Security
- Enhanced input validation in installation scripts
```

### Bad CHANGELOG Entry

```markdown
## [0.1.72]

### Changes
- Stuff was added
- Things were fixed
- More things changed
```

---

## Common Mistakes

### ❌ Mistake 1: Vague Entries

```markdown
### Added
- Improvements
- Fixes
- Updates
```

**Fix**: Be specific about what was added/fixed/changed.

### ❌ Mistake 2: Inconsistent Format

```markdown
### Added
- Added new feature
- New feature 2
- Feature 3 was added
```

**Fix**: Use consistent format (present tense, no "Added" prefix).

### ❌ Mistake 3: Missing Date

```markdown
## [0.1.72]
```

**Fix**: Include date in ISO 8601 format.

### ❌ Mistake 4: Unreleased Not Updated

```markdown
## [Unreleased]

### Added
- Old feature from v0.1.71
```

**Fix**: Keep Unreleased section current with new changes.

### ❌ Mistake 5: Duplicate Entries

```markdown
### Added
- Feature 1
- Feature 1 (again)
```

**Fix**: Review for duplicates before release.

---

## Tools

### Validation

Check CHANGELOG format:

```bash
# Check for common issues
grep -n "^## \[" CHANGELOG.md

# Verify date format
grep -E "^## \[[0-9]+\.[0-9]+\.[0-9]+\] - [0-9]{4}-[0-9]{2}-[0-9]{2}$" CHANGELOG.md
```

### Automation

Consider using tools like:

- [Conventional Commits](https://www.conventionalcommits.org/) - Standardized commit messages
- [Commitizen](http://commitizen.github.io/) - Interactive commit tool
- [Standard Version](https://github.com/conventional-changelog/standard-version) - Automated versioning

---

## Integration with Cargo

### Publishing

When publishing to crates.io:

1. Update CHANGELOG.md with new version
2. Update version in Cargo.toml
3. Commit changes
4. Run `cargo publish`

### Crates.io Display

The CHANGELOG.md is displayed on crates.io:

- First section (latest version) is shown on package page
- Full CHANGELOG is available in repository
- Keep entries clear and professional

---

## Maintenance Schedule

### Weekly
- Review Unreleased section
- Add new changes
- Fix typos

### Before Release
- Update version section
- Verify all entries
- Check formatting
- Commit changes

### Monthly
- Review overall structure
- Update links if needed
- Check for consistency

---

## Template

Use this template for new releases:

```markdown
## [X.Y.Z] - YYYY-MM-DD

### Added
- 

### Changed
- 

### Fixed
- 

### Removed
- 

### Deprecated
- 

### Security
- 
```

---

## Links

- **Keep a Changelog**: https://keepachangelog.com/
- **Semantic Versioning**: https://semver.org/
- **Conventional Commits**: https://www.conventionalcommits.org/
- **Crates.io**: https://crates.io/

---

## See Also

- [CHANGELOG.md](./CHANGELOG.md) - Master changelog
- [CARGO_PUBLISHING_GUIDE.md](./CARGO_PUBLISHING_GUIDE.md) - Publishing guide
- [CARGO_PUBLISHING_CHECKLIST.md](./CARGO_PUBLISHING_CHECKLIST.md) - Publishing checklist

---

**Last Updated**: December 9, 2025

**Status**: Active ✅

**Maintained by**: RiceCoder Development Team
