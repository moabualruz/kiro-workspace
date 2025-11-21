# Versioning Strategies

## Overview

This guide covers semantic versioning (SemVer), changelog generation, and version management for Rust projects. Proper versioning ensures users understand compatibility and changes between releases.

## Semantic Versioning (SemVer)

### Version Format

Semantic versioning follows the format: `MAJOR.MINOR.PATCH[-PRERELEASE][+BUILD]`

Example: `1.2.3-alpha.1+build.123`

### Version Components

**MAJOR**: Increment for breaking changes
- Incompatible API changes
- Removed functionality
- Changed behavior

**MINOR**: Increment for new features (backward compatible)
- New functionality
- Deprecated features
- Performance improvements

**PATCH**: Increment for bug fixes (backward compatible)
- Bug fixes
- Security patches
- Documentation updates

### Pre-release Versions

Pre-release versions indicate unstable releases:

```
1.0.0-alpha      # Alpha release
1.0.0-alpha.1    # Alpha release 1
1.0.0-beta       # Beta release
1.0.0-rc.1       # Release candidate 1
```

Pre-release versions have lower precedence than release versions:
- `1.0.0-alpha < 1.0.0-beta < 1.0.0-rc.1 < 1.0.0`

### Build Metadata

Build metadata doesn't affect version precedence:

```
1.0.0+build.1
1.0.0+20130313144700
1.0.0+exp.sha.5114f85
```

## Version Management in Cargo

### Cargo.toml Version

```toml
[package]
name = "myapp"
version = "1.2.3"
```

### Dependency Versioning

Specify version requirements for dependencies:

```toml
[dependencies]
# Exact version
tokio = "1.0.0"

# Compatible versions (caret)
tokio = "^1.2.3"  # >= 1.2.3, < 2.0.0

# Compatible versions (tilde)
tokio = "~1.2.3"  # >= 1.2.3, < 1.3.0

# Range
tokio = ">= 1.0, < 2.0"

# Wildcard
tokio = "1.*"     # >= 1.0.0, < 2.0.0

# Pre-release
tokio = "1.0.0-beta"
```

## Changelog Generation

### Manual Changelog

Create `CHANGELOG.md`:

```markdown
# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.2.0] - 2024-11-20

### Added
- New feature X
- New feature Y

### Changed
- Modified behavior of Z

### Fixed
- Fixed bug A
- Fixed bug B

### Deprecated
- Deprecated function C

### Removed
- Removed old API D

### Security
- Fixed security vulnerability E

## [1.1.0] - 2024-10-15

### Added
- Initial release features
```

### Automated Changelog Generation

#### Using `git-cliff`

Install:
```bash
cargo install git-cliff
```

Generate changelog:
```bash
git-cliff > CHANGELOG.md
```

Configure in `cliff.toml`:

```toml
[changelog]
# Changelog header
header = """
# Changelog

All notable changes to this project will be documented in this file.
"""

# Changelog body
body = """
{% if version %}\
    ## [{{ version }}] - {{ timestamp | date(format="%Y-%m-%d") }}
{% else %}\
    ## [Unreleased]
{% endif %}\
{% for group, commits in commits | group_by(attribute="group") %}
    ### {{ group | upper }}
    {% for commit in commits %}
        - {% if commit.breaking %}[BREAKING] {% endif %}{{ commit.message | upper_first }}
    {% endfor %}
{% endfor %}
"""

# Commit groups
[[git.commit_parsers]]
message = "^feat"
group = "Features"

[[git.commit_parsers]]
message = "^fix"
group = "Bug Fixes"

[[git.commit_parsers]]
message = "^doc"
group = "Documentation"

[[git.commit_parsers]]
message = "^perf"
group = "Performance"

[[git.commit_parsers]]
message = "^refactor"
group = "Refactoring"

[[git.commit_parsers]]
message = "^test"
group = "Testing"

[[git.commit_parsers]]
message = "^chore"
skip = true
```

#### Using Conventional Commits

Follow conventional commit format:

```
<type>[optional scope]: <description>

[optional body]

[optional footer(s)]
```

Examples:
```
feat: add new feature X
fix: resolve bug in module Y
docs: update README
perf: improve performance of Z
refactor: reorganize code structure
test: add tests for feature X
chore: update dependencies
```

## Release Automation Tools

### cargo-release

Automate versioning and releases:

```bash
# Install
cargo install cargo-release

# Prepare release
cargo release --dry-run

# Perform release
cargo release
```

Configure in `Cargo.toml`:

```toml
[package.metadata.release]
pre-release-commit-message = "chore: release {{version}}"
tag-message = "{{version}}"
tag-prefix = "v"
```

### release-plz

Automated semantic versioning and releases:

```bash
# Install
cargo install release-plz

# Create release PR
release-plz create-pr

# Publish release
release-plz publish
```

Configure in `release-plz.toml`:

```toml
[workspace]
changelog_update = true
git_push = true
git_tag = true
publish = true

[changelog]
# Changelog configuration
```

### cargo-semver-checks

Verify semantic versioning compliance:

```bash
# Install
cargo install cargo-semver-checks

# Check for breaking changes
cargo semver-checks check-release
```

## Version Bumping Workflow

### Manual Bumping

1. Update version in `Cargo.toml`:
   ```toml
   [package]
   version = "1.2.3"
   ```

2. Update `CHANGELOG.md`:
   ```markdown
   ## [1.2.3] - 2024-11-20
   
   ### Fixed
   - Fixed bug X
   ```

3. Commit changes:
   ```bash
   git add Cargo.toml CHANGELOG.md
   git commit -m "chore: release 1.2.3"
   ```

4. Tag release:
   ```bash
   git tag -a v1.2.3 -m "Release 1.2.3"
   git push origin v1.2.3
   ```

### Automated Bumping

Using `cargo-release`:

```bash
# Bump patch version
cargo release patch

# Bump minor version
cargo release minor

# Bump major version
cargo release major
```

## CI/CD Integration

### GitHub Actions Release

```yaml
name: Release

on:
  push:
    tags:
      - 'v*'

jobs:
  release:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      
      - uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
      
      - run: cargo publish --token ${{ secrets.CARGO_TOKEN }}
      
      - uses: softprops/action-gh-release@v1
        with:
          body_path: CHANGELOG.md
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
```

### GitLab CI Release

```yaml
release:
  stage: release
  image: rust:latest
  script:
    - cargo publish --token $CARGO_TOKEN
  only:
    - tags
```

## Version Constraints

### For Libraries

Libraries should be conservative with version constraints:

```toml
[dependencies]
# Allow patch updates
tokio = "1.0"

# Allow minor updates
serde = "1.0"

# Specific version for critical dependencies
openssl = "0.10.55"
```

### For Applications

Applications can be more flexible:

```toml
[dependencies]
# Allow any compatible version
tokio = "1"
serde = "1"
```

## Breaking Changes

### Detecting Breaking Changes

Use `cargo-semver-checks`:

```bash
cargo semver-checks check-release
```

### Documenting Breaking Changes

In `CHANGELOG.md`:

```markdown
## [2.0.0] - 2024-11-20

### BREAKING CHANGES
- Removed deprecated function `old_api()`
- Changed return type of `process()` from `String` to `Result<String>`
- Renamed module `old_module` to `new_module`

### Migration Guide
- Replace `old_api()` with `new_api()`
- Handle `Result` from `process()`
- Update imports from `old_module` to `new_module`
```

## Version Numbering Examples

### Initial Release
```
0.1.0  # First alpha
0.2.0  # Beta
1.0.0  # Stable release
```

### Feature Release
```
1.0.0  # Current version
1.1.0  # New features added
```

### Bug Fix Release
```
1.1.0  # Current version
1.1.1  # Bug fix
```

### Major Release
```
1.1.1  # Current version
2.0.0  # Breaking changes
```

## Best Practices

1. **Follow SemVer**: Use semantic versioning consistently
2. **Maintain Changelog**: Keep changelog up-to-date
3. **Use Conventional Commits**: Structure commits for automation
4. **Verify Compatibility**: Use `cargo-semver-checks` before release
5. **Tag Releases**: Use git tags for version tracking
6. **Automate Releases**: Use CI/CD for consistent releases
7. **Document Breaking Changes**: Clearly explain migration paths
8. **Pre-release Testing**: Use alpha/beta versions for testing
9. **Communicate Changes**: Announce releases to users
10. **Version Dependencies**: Be explicit about dependency versions

## Related Documentation

- **[Release Automation](release-automation.md)** - Automated release workflows
- **[CI/CD Pipelines](ci-cd-pipelines.md)** - Continuous integration setup
- **[Packaging and Distribution](packaging-distribution.md)** - Distributing releases

## Resources

- [Semantic Versioning](https://semver.org/)
- [Keep a Changelog](https://keepachangelog.com/)
- [Conventional Commits](https://www.conventionalcommits.org/)
- [Cargo Book: Publishing](https://doc.rust-lang.org/cargo/reference/publishing.html)
- [cargo-release](https://github.com/crate-ci/cargo-release)
- [release-plz](https://release-plz.ieni.dev/)
- [git-cliff](https://git-cliff.org/)
- [cargo-semver-checks](https://github.com/obi1kenobi/cargo-semver-checks)

