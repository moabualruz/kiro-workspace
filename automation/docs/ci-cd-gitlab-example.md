# GitLab CI/CD Integration Example

This document provides a complete example of integrating snapshot testing with GitLab CI/CD.

## Basic Configuration

Add the following to your `.gitlab-ci.yml`:

```yaml
stages:
  - test

snapshot_tests:
  stage: test
  image: rust:latest
  script:
    - cargo test --all-features
    - cargo insta test --check
  variables:
    INSTA_UPDATE: "no"
  cache:
    paths:
      - target/
      - .cargo/
  allow_failure: false
```

## Advanced Configuration

### With Artifacts and Reports

```yaml
snapshot_tests:
  stage: test
  image: rust:latest
  script:
    - cargo test --all-features --format json > test-results.json
    - cargo insta test --check
  variables:
    INSTA_UPDATE: "no"
  cache:
    paths:
      - target/
      - .cargo/
  artifacts:
    paths:
      - tests/snapshots/
      - test-results.json
    reports:
      junit: test-results.json
    expire_in: 1 week
  allow_failure: false
```

### With Merge Request Comments

```yaml
snapshot_tests:
  stage: test
  image: rust:latest
  script:
    - cargo test --all-features
    - cargo insta test --check || {
        echo "Snapshot changes detected";
        echo "Run 'cargo insta review' locally to approve changes";
        exit 1;
      }
  variables:
    INSTA_UPDATE: "no"
  cache:
    paths:
      - target/
      - .cargo/
  allow_failure: false
  only:
    - merge_requests
    - main
    - develop
```

### With Size Reporting

```yaml
snapshot_tests:
  stage: test
  image: rust:latest
  script:
    - cargo test --all-features
    - cargo insta test --check
    - |
      echo "=== Snapshot Size Report ==="
      du -sh tests/snapshots/ || echo "No snapshots directory"
      find tests/snapshots -name "*.snap" -size +100k -exec echo "Large snapshot: {}" \; || true
  variables:
    INSTA_UPDATE: "no"
  cache:
    paths:
      - target/
      - .cargo/
  allow_failure: false
```

### With Multiple Rust Versions

```yaml
snapshot_tests:
  stage: test
  image: rust:${RUST_VERSION}
  script:
    - cargo test --all-features
    - cargo insta test --check
  variables:
    INSTA_UPDATE: "no"
  cache:
    paths:
      - target/
      - .cargo/
  parallel:
    matrix:
      - RUST_VERSION: ["1.70", "1.75", "stable"]
  allow_failure: false
```

### With Coverage Reporting

```yaml
snapshot_tests:
  stage: test
  image: rust:latest
  script:
    - cargo install tarpaulin
    - cargo tarpaulin --out Xml --output-dir coverage
    - cargo test --all-features
    - cargo insta test --check
  variables:
    INSTA_UPDATE: "no"
  cache:
    paths:
      - target/
      - .cargo/
  artifacts:
    reports:
      coverage_report:
        coverage_format: cobertura
        path: coverage/cobertura.xml
    expire_in: 1 week
  allow_failure: false
```

## Complete Pipeline Example

```yaml
stages:
  - lint
  - test
  - build

# Linting stage
lint:
  stage: lint
  image: rust:latest
  script:
    - cargo fmt -- --check
    - cargo clippy --all-targets --all-features -- -D warnings
  cache:
    paths:
      - target/
      - .cargo/
  allow_failure: false

# Snapshot testing stage
snapshot_tests:
  stage: test
  image: rust:latest
  script:
    - cargo test --all-features
    - cargo insta test --check
  variables:
    INSTA_UPDATE: "no"
  cache:
    paths:
      - target/
      - .cargo/
  artifacts:
    paths:
      - tests/snapshots/
    expire_in: 1 week
  allow_failure: false

# Build stage
build:
  stage: build
  image: rust:latest
  script:
    - cargo build --release
  cache:
    paths:
      - target/
      - .cargo/
  artifacts:
    paths:
      - target/release/wst
    expire_in: 1 week
  allow_failure: false
  only:
    - main
    - develop
```

## Merge Request Integration

### Automatic Comments on Snapshot Changes

Create a script to post comments on merge requests when snapshots change:

```bash
#!/bin/bash
# scripts/check-snapshots.sh

if ! cargo insta test --check; then
    echo "Snapshot changes detected in merge request"
    
    # Post comment to merge request (requires CI_JOB_TOKEN)
    curl --request POST \
      --header "PRIVATE-TOKEN: $CI_JOB_TOKEN" \
      "https://gitlab.com/api/v4/projects/$CI_PROJECT_ID/merge_requests/$CI_MERGE_REQUEST_IID/notes" \
      --form "body=⚠️ Snapshot changes detected. Please review and approve locally with \`cargo insta review\`"
    
    exit 1
fi
```

### Require Approval for Snapshot Changes

In GitLab, you can require approval when snapshots change:

```yaml
snapshot_tests:
  stage: test
  image: rust:latest
  script:
    - cargo test --all-features
    - cargo insta test --check
  variables:
    INSTA_UPDATE: "no"
  cache:
    paths:
      - target/
      - .cargo/
  allow_failure: false
  only:
    - merge_requests
```

Then configure merge request approval rules in GitLab:

1. Go to Project Settings → Merge requests
2. Add approval rule: "Require approval when snapshots change"
3. Set rule to require approval from code owners

## Environment-Specific Configuration

### Development Branch

```yaml
snapshot_tests:dev:
  extends: snapshot_tests
  only:
    - develop
  variables:
    INSTA_UPDATE: "new"  # Allow new snapshots in develop
```

### Main Branch

```yaml
snapshot_tests:main:
  extends: snapshot_tests
  only:
    - main
  variables:
    INSTA_UPDATE: "no"  # Strict mode on main
```

## Troubleshooting

### Issue: "Pending snapshots detected"

**Solution**: Ensure `INSTA_UPDATE: "no"` is set in CI configuration.

### Issue: "Cache not working"

**Solution**: Check cache paths are correct:

```yaml
cache:
  paths:
    - target/
    - .cargo/
```

### Issue: "Artifacts not saved"

**Solution**: Ensure artifacts path exists:

```yaml
artifacts:
  paths:
    - tests/snapshots/
```

### Issue: "Merge request comment not posting"

**Solution**: Verify `CI_JOB_TOKEN` is available and API endpoint is correct.

## Performance Tips

1. **Use Docker layer caching**: GitLab caches Docker layers automatically
2. **Cache Rust dependencies**: Cache `~/.cargo` and `target/`
3. **Parallel jobs**: Use `parallel` matrix for multiple Rust versions
4. **Incremental compilation**: Set `CARGO_INCREMENTAL=1`

## Related Documentation

- [CI/CD Integration Guide](./ci-cd-integration-guide.md)
- [GitHub Actions Example](./ci-cd-github-example.md)
- [Snapshot Testing Guide](./snapshot-testing-guide.md)
