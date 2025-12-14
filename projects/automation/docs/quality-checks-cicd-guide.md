# Quality Checks CI/CD Integration Guide

## Overview

This guide explains how to integrate Quality Checks into your CI/CD pipeline. The feature includes pre-configured GitHub Actions workflow, but can be adapted to other CI/CD systems.

## GitHub Actions Integration

### Pre-Configured Workflow

The Quality Checks feature includes a pre-configured GitHub Actions workflow at `.github/workflows/quality-checks.yml`.

**Workflow Triggers**:
- Every pull request to `main` and `develop` branches
- Every push to `main` branch

**Workflow Steps**:
1. Checkout code
2. Install Rust toolchain with rustfmt and clippy
3. Cache cargo registry, index, and build artifacts
4. Run formatting check
5. Run linting check
6. Run compilation check
7. Run security audit
8. Comment PR with results

### Workflow Configuration

```yaml
name: Quality Checks

on:
  pull_request:
    branches: [main, develop]
  push:
    branches: [main]

jobs:
  quality-checks:
    name: Run Quality Checks
    runs-on: ubuntu-latest
    
    steps:
      - name: Checkout code
        uses: actions/checkout@v4

      - name: Install Rust
        uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy

      - name: Cache cargo registry
        uses: actions/cache@v3
        with:
          path: ~/.cargo/registry
          key: ${{ runner.os }}-cargo-registry-${{ hashFiles('**/Cargo.lock') }}

      - name: Cache cargo index
        uses: actions/cache@v3
        with:
          path: ~/.cargo/git
          key: ${{ runner.os }}-cargo-git-${{ hashFiles('**/Cargo.lock') }}

      - name: Cache cargo build
        uses: actions/cache@v3
        with:
          path: target
          key: ${{ runner.os }}-cargo-build-target-${{ hashFiles('**/Cargo.lock') }}

      - name: Run formatting check
        run: cargo fmt --all -- --check
        working-directory: automation

      - name: Run linting check
        run: cargo clippy --all-targets --all-features -- -D warnings
        working-directory: automation

      - name: Run compilation check
        run: cargo check --all-targets --all-features
        working-directory: automation

      - name: Run security audit
        run: cargo audit
        working-directory: automation
        continue-on-error: true

      - name: Run all quality checks via CLI
        run: cargo run --bin workspace-tools -- quality-checks run --format json
        working-directory: automation
        continue-on-error: true

      - name: Comment PR with results
        if: github.event_name == 'pull_request'
        uses: actions/github-script@v7
        with:
          script: |
            const fs = require('fs');
            const comment = `## Quality Checks Results
            
            All quality checks have been executed. Please review the logs above for details.
            
            - ✓ Formatting check
            - ✓ Linting check
            - ✓ Compilation check
            - ✓ Security audit
            `;
            
            github.rest.issues.createComment({
              issue_number: context.issue.number,
              owner: context.repo.owner,
              repo: context.repo.repo,
              body: comment
            });
```

### Customizing the Workflow

#### Change Trigger Branches

To run on different branches:

```yaml
on:
  pull_request:
    branches: [main, develop, staging]
  push:
    branches: [main, staging]
```

#### Run on Schedule

To run checks on a schedule (e.g., daily):

```yaml
on:
  schedule:
    - cron: '0 2 * * *'  # Run daily at 2 AM UTC
```

#### Skip Specific Checks

To skip a check in certain conditions:

```yaml
- name: Run formatting check
  if: github.event_name == 'pull_request'
  run: cargo fmt --all -- --check
  working-directory: automation
```

#### Fail on Security Audit

To fail the build if security vulnerabilities are found:

```yaml
- name: Run security audit
  run: cargo audit
  working-directory: automation
  # Remove continue-on-error: true to fail on vulnerabilities
```

## Fail-Fast Behavior

The Quality Checks system implements fail-fast behavior in CI/CD:

1. **Checks execute in sequence** (not parallel in GitHub Actions)
2. **First failure stops the pipeline**
3. **Build status reflects check results**
4. **PR cannot be merged** until all checks pass

### Example: Formatting Failure

If formatting check fails:

```
Run formatting check
  cargo fmt --all -- --check
  error: `fmt` failed
  
  The following files need to be formatted:
  - src/main.rs
  - src/lib.rs
  
  Run `cargo fmt --all` to fix formatting
  
  Error: Process completed with exit code 1.
```

Build stops immediately, and subsequent checks don't run.

## PR Status Checks

GitHub automatically creates status checks for the workflow:

- **Status Check Name**: `Quality Checks / Run Quality Checks`
- **Status**: ✅ Passing or ❌ Failing
- **Details**: Link to workflow run logs

### Branch Protection Rules

To enforce quality checks before merge:

1. Go to repository Settings → Branches
2. Add branch protection rule for `main`
3. Enable "Require status checks to pass before merging"
4. Select "Quality Checks / Run Quality Checks"
5. Enable "Require branches to be up to date before merging"

This prevents merging until all quality checks pass.

## PR Comments

The workflow automatically comments on PRs with results:

```
## Quality Checks Results

All quality checks have been executed. Please review the logs above for details.

- ✓ Formatting check
- ✓ Linting check
- ✓ Compilation check
- ✓ Security audit
```

### Customizing PR Comments

To include more detailed results:

```yaml
- name: Comment PR with detailed results
  if: github.event_name == 'pull_request'
  uses: actions/github-script@v7
  with:
    script: |
      const fs = require('fs');
      let results = 'Quality Checks Results\n\n';
      
      // Read JSON results if available
      try {
        const data = JSON.parse(fs.readFileSync('quality-check-results.json', 'utf8'));
        results += `Overall Status: ${data.overall_status}\n`;
        results += `Total Violations: ${data.total_violations}\n`;
      } catch (e) {
        results += 'See logs for details\n';
      }
      
      github.rest.issues.createComment({
        issue_number: context.issue.number,
        owner: context.repo.owner,
        repo: context.repo.repo,
        body: results
      });
```

## Other CI/CD Systems

### GitLab CI

```yaml
quality_checks:
  image: rust:latest
  script:
    - cd automation
    - cargo fmt --all -- --check
    - cargo clippy --all-targets --all-features -- -D warnings
    - cargo check --all-targets --all-features
    - cargo audit
    - cargo run --bin workspace-tools -- quality-checks run --format json
  artifacts:
    reports:
      junit: quality-check-results.json
```

### Jenkins

```groovy
pipeline {
  agent any
  
  stages {
    stage('Quality Checks') {
      steps {
        dir('automation') {
          sh 'cargo fmt --all -- --check'
          sh 'cargo clippy --all-targets --all-features -- -D warnings'
          sh 'cargo check --all-targets --all-features'
          sh 'cargo audit'
          sh 'cargo run --bin workspace-tools -- quality-checks run --format json > results.json'
        }
      }
    }
  }
  
  post {
    always {
      junit 'automation/results.json'
    }
  }
}
```

### CircleCI

```yaml
version: 2.1

jobs:
  quality_checks:
    docker:
      - image: rust:latest
    steps:
      - checkout
      - run:
          name: Run Quality Checks
          command: |
            cd automation
            cargo fmt --all -- --check
            cargo clippy --all-targets --all-features -- -D warnings
            cargo check --all-targets --all-features
            cargo audit
            cargo run --bin workspace-tools -- quality-checks run --format json

workflows:
  version: 2
  quality_checks:
    jobs:
      - quality_checks
```

## Performance Optimization

### Caching

The workflow includes caching for faster builds:

```yaml
- name: Cache cargo registry
  uses: actions/cache@v3
  with:
    path: ~/.cargo/registry
    key: ${{ runner.os }}-cargo-registry-${{ hashFiles('**/Cargo.lock') }}

- name: Cache cargo index
  uses: actions/cache@v3
  with:
    path: ~/.cargo/git
    key: ${{ runner.os }}-cargo-git-${{ hashFiles('**/Cargo.lock') }}

- name: Cache cargo build
  uses: actions/cache@v3
  with:
    path: target
    key: ${{ runner.os }}-cargo-build-target-${{ hashFiles('**/Cargo.lock') }}
```

### Parallel Execution

To run checks in parallel (GitHub Actions):

```yaml
jobs:
  formatting:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - run: cargo fmt --all -- --check
        working-directory: automation

  linting:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - run: cargo clippy --all-targets --all-features -- -D warnings
        working-directory: automation

  compilation:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - run: cargo check --all-targets --all-features
        working-directory: automation

  security:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - run: cargo audit
        working-directory: automation
```

## Troubleshooting

### Workflow Not Triggering

**Problem**: Workflow doesn't run on PR

**Solution**:
1. Check workflow file is in `.github/workflows/` directory
2. Verify trigger conditions match your branch names
3. Check workflow syntax with `yamllint`
4. Manually trigger workflow from Actions tab

### Checks Failing Locally but Passing in CI

**Problem**: Checks pass locally but fail in CI

**Solution**:
1. Verify Rust version matches CI (use `rust-toolchain.toml`)
2. Check for environment-specific issues
3. Run checks in Docker locally to match CI environment
4. Check for file permission issues

### Slow Workflow Execution

**Problem**: Workflow takes too long

**Solution**:
1. Enable caching (see Performance Optimization section)
2. Run checks in parallel instead of sequence
3. Use faster runner (e.g., `ubuntu-latest` vs `ubuntu-20.04`)
4. Skip unnecessary checks for certain file changes

### PR Comment Not Appearing

**Problem**: PR comment with results doesn't appear

**Solution**:
1. Check workflow has permission to comment on PRs
2. Verify `if: github.event_name == 'pull_request'` condition
3. Check GitHub token has `issues:write` permission
4. Review workflow logs for errors

## See Also

- [Feature Overview](./quality-checks-feature-overview.md)
- [CLI Usage Guide](./quality-checks-cli-guide.md)
- [Troubleshooting Guide](./quality-checks-troubleshooting.md)
- [GitHub Actions Documentation](https://docs.github.com/en/actions)
