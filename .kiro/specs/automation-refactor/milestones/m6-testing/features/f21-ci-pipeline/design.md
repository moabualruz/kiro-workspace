# Design: M6.F21 - CI Pipeline Configuration

## Overview

Feature F21 establishes a standardized, reproducible GitHub Actions CI/CD pipeline that validates code quality across multiple platforms (Linux, macOS, Windows) with consistent Rust toolchain versions and optimized build caching. This design ensures that every code change is automatically tested and validated before merging, providing confidence in code quality and cross-platform compatibility.

## Architecture

### Workflow Execution Model

The CI pipeline follows a trigger-based execution model:

```
Code Push/PR → GitHub Actions Trigger → Workflow Initialization
  ↓
Toolchain Setup (Rust + Components)
  ↓
Build Matrix Expansion (3 platforms)
  ↓
Parallel Builds (ubuntu-latest, macos-latest, windows-latest)
  ↓
Test Execution (per platform)
  ↓
Artifact Upload (platform-specific binaries)
  ↓
Status Reporting (GitHub UI + Commit Status)
```

**Design Rationale**: Parallel multi-platform builds maximize validation coverage while minimizing total execution time. Artifact upload enables quick access to binaries for testing and deployment.

### GitHub Actions Workflow Structure

**Workflow File Location**: `.github/workflows/ci.yml`

**Trigger Events**:
- `push`: Triggers on all branches to validate every commit
- `pull_request`: Triggers on PR creation/updates to validate before merge
- `workflow_dispatch`: Manual trigger for on-demand builds

**Design Rationale**: Multiple triggers ensure comprehensive validation coverage. Manual trigger enables debugging and re-running specific builds.

**Workflow Components**:

1. **Initialization Phase**
   - Checkout source code
   - Set up build environment
   - Display environment information (for debugging)

2. **Toolchain Setup Phase**
   - Install Rust using `actions-rs/toolchain@v1`
   - Specify channel (stable) for reproducibility
   - Install components (clippy, rustfmt)
   - Verify installation with `rustc --version`

3. **Build Matrix Phase**
   - Define matrix with `os: [ubuntu-latest, macos-latest, windows-latest]`
   - Each OS runs in parallel
   - Platform-specific environment variables set as needed

4. **Build & Test Phase**
   - Restore cache (if available)
   - Run `cargo build --release`
   - Run `cargo test --all-features`
   - Run `cargo clippy -- -D warnings`
   - Run `cargo fmt -- --check`

5. **Artifact Upload Phase**
   - Upload binaries with platform identifier: `{binary}-{platform}-{version}`
   - Upload test reports (if applicable)
   - Retention: 30 days (GitHub default)

### Multi-Platform Build Strategy

**Build Matrix Configuration**:

```yaml
strategy:
  matrix:
    os: [ubuntu-latest, macos-latest, windows-latest]
  fail-fast: true
```

**Platform-Specific Considerations**:

| Platform | Runner | Binary Extension | Notes |
|----------|--------|------------------|-------|
| Linux | ubuntu-latest | (none) | Primary development platform |
| macOS | macos-latest | (none) | Intel/Apple Silicon support |
| Windows | windows-latest | .exe | MSVC toolchain |

**Design Rationale**: 
- `fail-fast: true` stops other builds if one fails, saving CI resources
- Platform-specific binaries enable quick identification of platform-specific issues
- Three platforms provide comprehensive coverage for desktop/server applications

### Toolchain Setup Design

**Rust Installation Strategy**:

1. **Channel Selection**: Use `stable` channel for reproducibility
   - Rationale: Stable channel provides consistent versions across time
   - Alternative: Could use `nightly` for cutting-edge features (not recommended for CI)

2. **Version Pinning**:
   - Primary: `rust-toolchain.toml` file in repository root
   - Fallback: Latest stable if file not present
   - Rationale: File-based pinning ensures reproducibility across all environments

3. **Component Installation**:
   - `clippy`: Linting and code quality checks
   - `rustfmt`: Code formatting validation
   - Rationale: These components are essential for code quality enforcement

4. **Verification**:
   - Run `rustc --version` to confirm installation
   - Run `cargo --version` to confirm cargo availability
   - Rationale: Early detection of toolchain setup failures

**Design Rationale**: Explicit toolchain setup ensures reproducible builds. Version pinning via `rust-toolchain.toml` allows per-project version control while maintaining CI consistency.

### Build Caching Strategy

**Cache Configuration**:

```yaml
- uses: actions/cache@v3
  with:
    path: |
      ~/.cargo/registry
      ~/.cargo/git
      target/
    key: ${{ runner.os }}-cargo-${{ hashFiles('**/Cargo.lock') }}
    restore-keys: |
      ${{ runner.os }}-cargo-
```

**Cache Layers**:

1. **Registry Cache** (`~/.cargo/registry`): Downloaded crate metadata and sources
2. **Git Cache** (`~/.cargo/git`): Git dependencies
3. **Build Cache** (`target/`): Compiled artifacts

**Cache Key Strategy**:
- Primary key: `{os}-cargo-{Cargo.lock hash}`
- Fallback keys: `{os}-cargo-` (partial match)
- Rationale: Cargo.lock changes indicate dependency updates; hash ensures cache invalidation

**Performance Impact**:
- Cache hit: ~30-50% reduction in build time (dependencies already downloaded)
- Cache miss: Full build (first run or after Cargo.lock change)
- Expected improvement: 30%+ for unchanged dependencies (per requirement F21-4)

**Design Rationale**: 
- Platform-specific caches prevent cross-platform cache conflicts
- Cargo.lock-based invalidation ensures correctness
- Multi-layer caching maximizes hit rate

### Error Handling and Reporting

**Failure Scenarios**:

1. **Toolchain Setup Failure**: Workflow fails immediately, visible in GitHub UI
2. **Build Failure**: Specific platform identified, other platforms continue (fail-fast disabled for this)
3. **Test Failure**: Workflow fails, test output visible in logs
4. **Linting/Formatting Failure**: Workflow fails, violations listed in logs

**Status Reporting**:
- GitHub commit status: ✓ (success) or ✗ (failure)
- PR status checks: Visible on PR page
- Workflow logs: Detailed output for debugging
- Artifacts: Available for 30 days

**Design Rationale**: Multiple reporting channels ensure visibility. Detailed logs enable quick debugging.

## Components and Interfaces

### 1. Workflow Manager

**Responsibility**: Create and maintain `.github/workflows/ci.yml`

**Interface**:
```yaml
name: CI Pipeline
on:
  push:
    branches: [main, develop]
  pull_request:
    branches: [main, develop]
  workflow_dispatch:
```

**Key Methods**:
- `validate_workflow()`: Ensure YAML is valid
- `trigger_on_push()`: Configure push triggers
- `trigger_on_pr()`: Configure PR triggers
- `report_status()`: Update GitHub commit status

### 2. Build Orchestrator

**Responsibility**: Coordinate build matrix and job execution

**Interface**:
```yaml
strategy:
  matrix:
    os: [ubuntu-latest, macos-latest, windows-latest]
  fail-fast: true
```

**Key Methods**:
- `expand_matrix()`: Generate job combinations
- `execute_parallel()`: Run jobs in parallel
- `collect_results()`: Aggregate results from all platforms
- `fail_on_platform_error()`: Fail workflow if any platform fails

### 3. Toolchain Installer

**Responsibility**: Install and verify Rust toolchain

**Interface**:
```yaml
- uses: actions-rs/toolchain@v1
  with:
    toolchain: stable
    components: clippy, rustfmt
    override: true
```

**Key Methods**:
- `install_rust()`: Install Rust compiler
- `install_components()`: Install clippy and rustfmt
- `verify_installation()`: Confirm tools are available
- `use_pinned_version()`: Apply rust-toolchain.toml

### 4. Cache Manager

**Responsibility**: Manage dependency and build caching

**Interface**:
```yaml
- uses: actions/cache@v3
  with:
    path: ~/.cargo/registry, ~/.cargo/git, target/
    key: ${{ runner.os }}-cargo-${{ hashFiles('**/Cargo.lock') }}
```

**Key Methods**:
- `restore_cache()`: Restore cached dependencies
- `invalidate_on_lock_change()`: Detect Cargo.lock changes
- `upload_cache()`: Save new cache entries
- `measure_performance()`: Track cache hit/miss rates

## Data Models

### Workflow Configuration

```yaml
Workflow:
  name: string
  triggers: [push, pull_request, workflow_dispatch]
  jobs:
    - name: string
      runs-on: string (ubuntu-latest | macos-latest | windows-latest)
      steps: [Step]
      
Step:
  name: string
  uses: string (action reference)
  with: {key: value}
  run: string (shell command)
  
BuildMatrix:
  os: [string]
  fail-fast: boolean
```

### Artifact Model

```yaml
Artifact:
  name: string (format: {binary}-{platform}-{version})
  path: string (location of binary)
  retention-days: integer (30)
  platform: string (linux | macos | windows)
```

### Cache Model

```yaml
Cache:
  paths: [string] (registry, git, target)
  key: string (hash-based)
  restore-keys: [string] (fallback patterns)
  hit-rate: float (percentage)
```

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Workflow Triggers Automatically

**For any** code push to a tracked branch, the workflow SHALL trigger automatically and begin execution within 5 minutes.

**Validates: Requirements F21-1 (Acceptance Criteria 2)**

**Rationale**: Automatic triggering ensures no manual intervention is needed. The 5-minute SLA ensures timely feedback.

### Property 2: Multi-Platform Parallel Execution

**For any** workflow run, builds SHALL execute in parallel on all three platforms (ubuntu-latest, macos-latest, windows-latest) simultaneously.

**Validates: Requirements F21-2 (Acceptance Criteria 1)**

**Rationale**: Parallel execution minimizes total build time while ensuring all platforms are validated.

### Property 3: Platform-Specific Artifacts

**For any** successful build, artifacts SHALL be uploaded with platform identifiers in filenames (e.g., `binary-linux-x86_64`, `binary-macos-aarch64`, `binary-windows-x86_64`).

**Validates: Requirements F21-2 (Acceptance Criteria 3)**

**Rationale**: Platform identifiers enable quick identification of which binary is for which platform.

### Property 4: Workflow Fails on Any Platform Failure

**For any** workflow run where at least one platform build fails, the entire workflow SHALL fail and report which platform(s) failed.

**Validates: Requirements F21-2 (Acceptance Criteria 5)**

**Rationale**: Fail-fast behavior ensures no partial successes mask platform-specific issues.

### Property 5: Toolchain Reproducibility

**For any** two workflow runs on different dates with the same source code and rust-toolchain.toml, the same Rust toolchain version SHALL be used.

**Validates: Requirements F21-3 (Acceptance Criteria 6)**

**Rationale**: Reproducibility ensures builds are consistent across time, enabling reliable debugging and auditing.

### Property 6: Cache Invalidation on Dependency Change

**For any** workflow run where Cargo.lock has changed, the build cache SHALL be invalidated and dependencies SHALL be re-downloaded.

**Validates: Requirements F21-4 (Acceptance Criteria 4)**

**Rationale**: Cache invalidation ensures correctness when dependencies change.

### Property 7: Cache Hit Performance Improvement

**For any** workflow run where Cargo.lock is unchanged and cache is available, build time SHALL be reduced by at least 30% compared to a cache miss.

**Validates: Requirements F21-4 (Acceptance Criteria 3)**

**Rationale**: Performance improvement validates that caching is effective and worth the complexity.

## Error Handling

### Toolchain Setup Errors

**Scenario**: Rust installation fails

**Handling**:
- Workflow fails immediately
- Error message displayed in logs
- GitHub commit status shows ✗
- User must investigate and retry

**Recovery**: Manual retry via `workflow_dispatch` after fixing environment

### Build Errors

**Scenario**: Compilation fails on one or more platforms

**Handling**:
- Workflow fails
- Failed platform(s) identified in logs
- Other platforms' results still visible
- GitHub commit status shows ✗

**Recovery**: Fix code and push new commit to trigger new workflow run

### Cache Errors

**Scenario**: Cache restore fails

**Handling**:
- Workflow continues without cache (graceful degradation)
- Build proceeds with full dependency download
- Slower build time but still succeeds
- New cache created for next run

**Recovery**: Automatic; next run will use newly created cache

### Artifact Upload Errors

**Scenario**: Artifact upload fails

**Handling**:
- Workflow fails (build succeeded but upload failed)
- Error message in logs
- GitHub commit status shows ✗

**Recovery**: Manual retry via `workflow_dispatch`

## Testing Strategy

### Unit Testing

**Test Workflow YAML Validity**:
- Validate YAML syntax
- Verify all required fields present
- Check for invalid action references

**Test Cache Key Generation**:
- Verify Cargo.lock hash calculation
- Test cache key format
- Validate fallback key patterns

### Integration Testing

**Test Workflow Execution**:
- Run workflow on test repository
- Verify triggers work (push, PR, manual)
- Confirm all platforms execute
- Validate artifact upload

**Test Toolchain Setup**:
- Verify Rust installation on all platforms
- Confirm components installed
- Test rust-toolchain.toml pinning

**Test Caching**:
- Verify cache restore on second run
- Confirm cache invalidation on Cargo.lock change
- Measure performance improvement

### End-to-End Testing

**Test Complete Pipeline**:
- Push code to test branch
- Verify workflow triggers
- Confirm all platforms build
- Validate artifacts uploaded
- Check GitHub status reporting

**Test Failure Scenarios**:
- Introduce compilation error
- Verify workflow fails appropriately
- Confirm error reporting
- Test recovery process

## Design Decisions and Rationales

| Decision | Rationale | Alternatives Considered |
|----------|-----------|------------------------|
| Use GitHub Actions (not external CI) | Native to GitHub, no additional setup, free for public repos | Jenkins, CircleCI, Travis CI |
| Stable Rust channel | Reproducibility and stability for CI | Nightly (cutting-edge but unstable) |
| Three platforms (Linux, macOS, Windows) | Comprehensive coverage for desktop/server apps | Two platforms (Linux + macOS), single platform |
| Parallel builds with fail-fast | Minimize total time while catching all errors | Sequential builds (slower), no fail-fast (wastes resources) |
| Cargo.lock-based cache invalidation | Ensures correctness when dependencies change | Time-based invalidation (less accurate) |
| 30-day artifact retention | Balance between storage cost and debugging needs | 7 days (too short), 90 days (too expensive) |

## Related Requirements

- **F21-1**: GitHub Actions Workflow - Addressed by Workflow Manager and error handling
- **F21-2**: Multi-Platform Builds - Addressed by Build Orchestrator and build matrix
- **F21-3**: Toolchain Setup - Addressed by Toolchain Installer and version pinning
- **F21-4**: Build Caching - Addressed by Cache Manager and performance optimization

## Exit Criteria

- [x] GitHub Actions workflow created (`.github/workflows/ci.yml`)
- [x] Multi-platform builds configured (3 platforms in build matrix)
- [x] Rust toolchain installed (stable channel with components)
- [x] Build caching configured (Cargo.lock-based invalidation)
- [x] Workflow runs successfully (all platforms execute)
- [x] All platforms build successfully (parallel execution)
- [x] CI/CD documentation provided (this design document)
