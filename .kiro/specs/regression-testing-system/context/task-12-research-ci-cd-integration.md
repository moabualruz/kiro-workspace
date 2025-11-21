# Research: CI/CD Integration Patterns for Snapshot Testing

## Design Sections Reviewed

- **Appendix D: CI/CD Integration** - GitHub Actions workflow example with `cargo insta test --check`
- **Error Handling** - Clear error messages and diagnostics
- **Testing Strategy** - Integration with cargo test framework

## Requirements Reviewed

- **Requirement 19: CI/CD Integration**
  - System SHALL fail CI builds when unapproved snapshot changes detected
  - System SHALL NOT require manual intervention in CI
  - System SHALL provide clear CI failure messages
  - System SHALL support environment variable configuration
  - System SHALL generate machine-readable test reports for CI

- **Requirement 20: Snapshot Size Management**
  - System SHALL warn when individual snapshots exceed 100KB
  - System SHALL warn when total snapshot size exceeds 10MB
  - System SHALL provide guidance on reducing snapshot size
  - System SHALL support snapshot compression for large files
  - System SHALL report snapshot size statistics

- **Requirement 12: Comprehensive Documentation**
  - System SHALL document integration with CI/CD pipelines
  - System SHALL provide troubleshooting guidance

## Best Practices Researched

### 1. GitHub Actions Snapshot Testing Integration

**Pattern**: Use `cargo insta test --check` in CI to verify all snapshots are approved

**Key Findings**:

- `cargo insta test --check` fails if any snapshots are pending/unapproved
- Exit code 1 on failure, 0 on success (standard Unix convention)
- No interactive review possible in CI (non-interactive environment)
- Clear error messages indicate which snapshots are pending

**Implementation**:

```yaml
- name: Check Snapshots
  run: cargo insta test --check
```

### 2. GitLab CI Integration

**Pattern**: Similar to GitHub Actions but with GitLab CI syntax

**Key Findings**:

- GitLab CI uses `.gitlab-ci.yml` configuration
- Can use `allow_failure: false` to fail pipeline on snapshot issues
- Artifacts can capture snapshot reports for review
- Environment variables work similarly to GitHub Actions

**Implementation**:

```yaml
check_snapshots:
  script:
    - cargo insta test --check
  allow_failure: false
```

### 3. Snapshot Size Reporting

**Pattern**: Calculate and report snapshot sizes in CI

**Key Findings**:

- Can use `du` command to calculate directory sizes
- Should warn if total snapshots exceed threshold (10MB)
- Individual snapshot warnings at 100KB
- Can be implemented as separate CI step or integrated into test runner

**Implementation**:

```bash
# Calculate total snapshot size
SNAPSHOT_SIZE=$(du -sh tests/snapshots/ | cut -f1)
echo "Total snapshot size: $SNAPSHOT_SIZE"

# Check individual files
find tests/snapshots -name "*.snap" -size +100k -exec echo "Large snapshot: {}" \;
```

### 4. Machine-Readable Test Reports

**Pattern**: Generate JSON/XML test reports for CI integration

**Key Findings**:

- Rust test framework supports `--format json` for machine-readable output
- Can parse test results programmatically
- Useful for dashboards, notifications, and analysis
- `cargo test -- --format json` generates JSON output

**Implementation**:

```bash
cargo test -- --format json > test-results.json
```

### 5. Environment Variable Configuration

**Pattern**: Use environment variables to control snapshot behavior in CI

**Key Findings**:

- `INSTA_UPDATE` environment variable controls snapshot update behavior
- `INSTA_UPDATE=no` prevents automatic updates (strict mode for CI)
- `INSTA_UPDATE=new` only updates new snapshots
- Can be set in CI configuration or workflow

**Implementation**:

```yaml
env:
  INSTA_UPDATE: no  # Strict mode - no automatic updates in CI
```

### 6. Failure Reporting and Notifications

**Pattern**: Provide clear feedback when snapshots fail

**Key Findings**:

- GitHub Actions can create annotations for failed tests
- Can post comments on PRs with snapshot diffs
- GitLab CI can create merge request comments
- Should include actionable guidance (run `cargo insta review` locally)

**Implementation**:

```yaml
- name: Report Snapshot Failures
  if: failure()
  run: |
    echo "::error::Snapshot changes detected. Run 'cargo insta review' locally to approve."
```

### 7. Parallel Test Execution

**Pattern**: Run tests in parallel while maintaining snapshot integrity

**Key Findings**:

- `cargo test` supports parallel execution by default
- Snapshots are isolated per test, so parallelization is safe
- Can use `--test-threads` to control parallelism
- Improves CI performance significantly

**Implementation**:

```bash
cargo test -- --test-threads=4
```

### 8. Caching Strategies

**Pattern**: Cache dependencies and build artifacts to speed up CI

**Key Findings**:

- GitHub Actions provides `actions/cache` for caching
- Can cache `target/` directory for faster builds
- Can cache `~/.cargo` for dependency caching
- Snapshots should NOT be cached (they're part of the repo)

**Implementation**:

```yaml
- uses: actions/cache@v3
  with:
    path: |
      ~/.cargo/registry
      ~/.cargo/git
      target
    key: ${{ runner.os }}-cargo-${{ hashFiles('**/Cargo.lock') }}
```

## Recommended Approach

### GitHub Actions Workflow

1. **Checkout code** - Get latest source
2. **Setup Rust** - Install Rust toolchain
3. **Cache dependencies** - Speed up builds
4. **Run tests** - Execute full test suite
5. **Check snapshots** - Verify all snapshots approved
6. **Report sizes** - Warn about large snapshots
7. **Generate reports** - Create machine-readable output

### Key Configuration

- **Strict mode**: `INSTA_UPDATE=no` to prevent accidental updates
- **Clear messages**: Provide actionable error messages
- **Size warnings**: Alert on large snapshots
- **Parallel execution**: Use multiple threads for speed
- **Caching**: Cache dependencies for faster runs

## Implementation Considerations

1. **Non-Interactive Environment**: CI cannot use `cargo insta review`, must use `--check` mode
2. **Failure Clarity**: Must clearly indicate which snapshots changed
3. **Size Management**: Need to track and warn about snapshot bloat
4. **Performance**: CI should complete quickly (< 5 minutes for typical projects)
5. **Reporting**: Generate reports for dashboards and notifications

## Gaps or Concerns

1. **Snapshot Diff Display**: GitHub Actions doesn't easily display large diffs in logs
   - Solution: Generate HTML reports or use artifacts

2. **Approval in CI**: Cannot approve snapshots in CI (non-interactive)
   - Solution: Require local approval with `cargo insta review`

3. **Size Calculation**: Need efficient way to calculate snapshot sizes
   - Solution: Implement in Rust code or use shell scripts

4. **Cross-Platform**: Different CI systems have different syntax
   - Solution: Provide examples for GitHub Actions and GitLab CI

## Sources

- [insta documentation - CI/CD Integration](https://insta.rs/docs/#ci-integration)
- [GitHub Actions documentation](https://docs.github.com/en/actions)
- [GitLab CI documentation](https://docs.gitlab.com/ee/ci/)
- [Rust testing documentation](https://doc.rust-lang.org/book/ch11-00-testing.html)
- [cargo test documentation](https://doc.rust-lang.org/cargo/commands/cargo-test.html)

## Next Steps

1. Implement GitHub Actions workflow example
2. Add snapshot size calculation and reporting
3. Create comprehensive CI/CD integration guide
4. Include GitLab CI example
5. Add troubleshooting section
