# Reference System Status

## Purpose

Track the verification status of the Reference System (RS). This file proves:
1. RS code is frozen and buildable
2. RS behavior is captured via characterization tests
3. RS test suite is stable and passing
4. RS baseline is ready for migration

**⚠️ CRITICAL:** Migration cannot proceed to Phase 3 until all gates in this file pass.

## Reference System Definition

| Field | Value |
|-------|-------|
| **RS Location** | `{{source_repository}}` |
| **RS Version** | `{{rs_version}}` (Git commit: `{{rs_commit_hash}}`) |
| **RS Frozen Date** | `{{rs_frozen_date}}` |
| **RS Language** | `{{source_language}}` v`{{source_language_version}}` |
| **RS Framework** | `{{source_framework}}` v`{{source_framework_version}}` |
| **RS Build Tool** | `{{build_tool}}` v`{{build_tool_version}}` |

**Last Verification:** `{{last_verification_date}}`

---

## Build Status

### Build Environment

| Component | Version | Status | Notes |
|-----------|---------|--------|-------|
| **OS** | `{{os_name}}` `{{os_version}}` | <!-- FILL: ✅/⚠️/❌ --> | <!-- FILL --> |
| **Language Runtime** | `{{source_language}}` v`{{language_version}}` | <!-- FILL: ✅/⚠️/❌ --> | <!-- FILL --> |
| **Build Tool** | `{{build_tool}}` v`{{build_tool_version}}` | <!-- FILL: ✅/⚠️/❌ --> | <!-- FILL --> |
| **Package Manager** | `{{package_manager}}` v`{{pm_version}}` | <!-- FILL: ✅/⚠️/❌ --> | <!-- FILL --> |

### Build Commands

```bash
# Clone RS repository
cd {{source_repository}}
git checkout {{rs_commit_hash}}

# Install dependencies
{{dependency_install_command}}  # Example: npm install, pip install -r requirements.txt

# Build
{{build_command}}  # Example: npm run build, cargo build

# Run tests
{{test_command}}  # Example: npm test, pytest
```

### Build Results

| Metric | Value | Threshold | Status |
|--------|-------|-----------|--------|
| **Build Success** | <!-- FILL: Yes/No --> | Yes (required) | <!-- FILL: ✅/⚠️/❌ --> |
| **Build Time** | `{{build_time_seconds}}s` | < `{{max_build_time}}s` | <!-- FILL: ✅/⚠️/❌ --> |
| **Build Warnings** | `{{warning_count}}` | 0 (ideally) | <!-- FILL: ✅/⚠️/❌ --> |
| **Build Errors** | `{{error_count}}` | 0 (required) | <!-- FILL: ✅/⚠️/❌ --> |

**Build Artifacts:**
- [ ] Executable/Binary: `{{artifact_path}}`
- [ ] Libraries: `{{library_paths}}`
- [ ] Assets: `{{asset_paths}}`

**Build Issues:**
<!-- FILL: List any build warnings/errors and resolutions -->

| Issue | Severity | Resolution | Status |
|-------|----------|------------|--------|
| <!-- FILL --> | <!-- FILL: Error/Warning --> | <!-- FILL --> | <!-- FILL: ✅/⚠️/❌ --> |

---

## Test Coverage

### Test Suite Overview

| Metric | Value | Threshold | Status |
|--------|-------|-----------|--------|
| **Total Tests** | `{{total_test_count}}` | > 0 | <!-- FILL: ✅/⚠️/❌ --> |
| **Passing Tests** | `{{passing_test_count}}` | `{{total_test_count}}` (100%) | <!-- FILL: ✅/⚠️/❌ --> |
| **Failing Tests** | `{{failing_test_count}}` | 0 | <!-- FILL: ✅/⚠️/❌ --> |
| **Skipped Tests** | `{{skipped_test_count}}` | 0 (ideally) | <!-- FILL: ✅/⚠️/❌ --> |
| **Test Pass Rate** | `{{pass_rate}}%` | 100% | <!-- FILL: ✅/⚠️/❌ --> |
| **Test Execution Time** | `{{test_time_seconds}}s` | < `{{max_test_time}}s` | <!-- FILL: ✅/⚠️/❌ --> |

### Code Coverage

| Metric | Value | Threshold | Status |
|--------|-------|-----------|--------|
| **Line Coverage** | `{{line_coverage}}%` | ≥ 80% | <!-- FILL: ✅/⚠️/❌ --> |
| **Branch Coverage** | `{{branch_coverage}}%` | ≥ 70% | <!-- FILL: ✅/⚠️/❌ --> |
| **Function Coverage** | `{{function_coverage}}%` | ≥ 80% | <!-- FILL: ✅/⚠️/❌ --> |
| **Uncovered Lines** | `{{uncovered_line_count}}` | < `{{max_uncovered_lines}}` | <!-- FILL: ✅/⚠️/❌ --> |

**Coverage Report:** `{{coverage_report_path}}`

**Coverage Gaps:**
<!-- FILL: List critical code paths not covered by tests -->

| Module/Function | Coverage | Critical? | Plan |
|----------------|----------|-----------|------|
| <!-- FILL --> | `{{coverage}}%` | <!-- FILL: Yes/No --> | <!-- FILL: Add characterization tests / Accept gap --> |

---

## Characterization Tests

**⚠️ CRITICAL:** These tests capture RS behavior for migration verification.

### Characterization Test Status

| Metric | Value | Threshold | Status |
|--------|-------|-----------|--------|
| **Characterization Tests** | `{{char_test_count}}` | ≥ `{{min_char_test_count}}` | <!-- FILL: ✅/⚠️/❌ --> |
| **Passing Characterization Tests** | `{{char_passing_count}}` | `{{char_test_count}}` (100%) | <!-- FILL: ✅/⚠️/❌ --> |
| **Failing Characterization Tests** | `{{char_failing_count}}` | 0 | <!-- FILL: ✅/⚠️/❌ --> |
| **Coverage by Char Tests** | `{{char_coverage}}%` | ≥ 80% | <!-- FILL: ✅/⚠️/❌ --> |

### Characterization Test Categories

| Category | Test Count | Passing | Failing | Coverage |
|----------|------------|---------|---------|----------|
| **Golden Master Tests** | `{{golden_test_count}}` | `{{golden_passing}}` | `{{golden_failing}}` | `{{golden_coverage}}%` |
| **Snapshot Tests** | `{{snapshot_test_count}}` | `{{snapshot_passing}}` | `{{snapshot_failing}}` | `{{snapshot_coverage}}%` |
| **Property Tests** | `{{property_test_count}}` | `{{property_passing}}` | `{{property_failing}}` | `{{property_coverage}}%` |
| **Error Injection Tests** | `{{error_test_count}}` | `{{error_passing}}` | `{{error_failing}}` | `{{error_coverage}}%` |
| **Integration Tests** | `{{integration_test_count}}` | `{{integration_passing}}` | `{{integration_failing}}` | `{{integration_coverage}}%` |

**Characterization Test Location:** `{{char_test_directory}}`

### Critical Characterization Tests

<!-- FILL: List most important characterization tests -->

| Test Name | Purpose | Status | Notes |
|-----------|---------|--------|-------|
| `{{test_name}}` | <!-- FILL: What behavior does this verify? --> | <!-- FILL: ✅/⚠️/❌ --> | <!-- FILL --> |
| <!-- Example --> test_payment_processing_golden_master | Verifies end-to-end payment flow output | ✅ | Baseline snapshot updated 2024-01-15 |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

---

## Behavioral Baseline

### Golden Masters

| Golden Master | Last Updated | Size | Status |
|---------------|--------------|------|--------|
| `{{golden_master_file}}` | `{{update_date}}` | `{{file_size}}` | <!-- FILL: ✅/⚠️/❌ --> |
| <!-- Example --> tests/goldens/payment_output.json | 2024-01-15 | 1.2 MB | ✅ |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

**Golden Master Location:** `{{golden_master_directory}}`

### Snapshots

| Snapshot | Test | Last Updated | Status |
|----------|------|--------------|--------|
| `{{snapshot_file}}` | `{{test_name}}` | `{{update_date}}` | <!-- FILL: ✅/⚠️/❌ --> |
| <!-- Example --> __snapshots__/user_api.snap | test_user_creation | 2024-01-15 | ✅ |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

**Snapshot Location:** `{{snapshot_directory}}`

---

## Known Limitations

### RS Bugs Preserved for Behavioral Equivalence

<!-- FILL: Bugs in RS that MUST be replicated in target for behavioral equivalence -->

| Bug ID | Description | Location | Impact | Preserve? |
|--------|-------------|----------|--------|-----------|
| <!-- FILL --> | <!-- FILL --> | `{{file_path}}:{{line_number}}` | <!-- FILL: High/Medium/Low --> | <!-- FILL: Yes/No --> |
| <!-- Example --> BUG-001 | Double charge on rapid button clicks | payment.js:215 | Low (0.01% occurrence) | Yes (characterization test verifies this bug) |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

### RS Performance Characteristics

| Metric | Baseline Value | Acceptable Range | Notes |
|--------|---------------|------------------|-------|
| <!-- FILL --> Average response time | `{{baseline_latency}}ms` | `{{min_latency}}`-`{{max_latency}}ms` | <!-- FILL --> |
| <!-- Example --> API endpoint /users | 45ms | 40-50ms | 95th percentile: 65ms |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

### RS Quirks & Edge Cases

<!-- FILL: Unusual behaviors that are NOT bugs but must be preserved -->

| Quirk | Description | Location | Test |
|-------|-------------|----------|------|
| <!-- FILL --> | <!-- FILL --> | `{{file_path}}:{{line_number}}` | `{{test_name}}` |
| <!-- Example --> | Returns empty array instead of null for no results | api.js:112 | test_empty_results |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

---

## Stability Tracking

### RS Change History (Post-Freeze)

**⚠️ CRITICAL:** RS should be FROZEN. Any changes must be documented.

| Date | Commit | Change Description | Reason | Approved By |
|------|--------|-------------------|--------|-------------|
| `{{change_date}}` | `{{commit_hash}}` | <!-- FILL --> | <!-- FILL --> | `{{approver}}` |
| <!-- Example --> 2024-01-20 | abc123f | Fix critical security vulnerability | CVE-2024-001 | @security_lead |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

**Baseline Update Required:** <!-- FILL: Yes/No --> (If RS changed, characterization tests must be re-run)

### Test Flakiness

| Test Name | Flake Rate | Last Flake | Root Cause | Mitigation |
|-----------|------------|------------|------------|------------|
| <!-- FILL --> | `{{flake_percent}}%` | `{{last_flake_date}}` | <!-- FILL --> | <!-- FILL --> |
| <!-- Example --> test_async_timeout | 2% | 2024-01-18 | Race condition in test setup | Increased timeout from 100ms to 500ms |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

---

## Phase Gate Checklist

**⚠️ ALL must pass before proceeding to Phase 3 (Port Execution).**

### Build Gates

- [ ] RS builds successfully without errors
- [ ] RS build is reproducible (same commit = same artifact)
- [ ] Build environment documented and reproducible

### Test Gates

- [ ] All existing tests pass (100% pass rate)
- [ ] Test suite runs without flakiness (< 1% flake rate)
- [ ] Code coverage ≥ 80% (or documented gaps accepted)

### Characterization Test Gates

- [ ] Characterization tests exist for all critical paths
- [ ] All characterization tests pass (100% pass rate)
- [ ] Golden masters/snapshots captured and versioned
- [ ] Characterization test coverage ≥ 80%

### Documentation Gates

- [ ] All behavioral contracts documented (see `03_behavioral_contracts.md`)
- [ ] All known bugs/quirks documented in this file
- [ ] RS performance baseline established

### Freeze Gates

- [ ] RS commit hash fixed and documented
- [ ] RS code frozen (no changes without approval)
- [ ] Change control process in place

---

## Verification History

| Date | Verifier | Build Status | Test Status | Characterization Test Status | Notes |
|------|----------|--------------|-------------|------------------------------|-------|
| `{{verification_date}}` | `{{verifier}}` | <!-- FILL: ✅/⚠️/❌ --> | <!-- FILL: ✅/⚠️/❌ --> | <!-- FILL: ✅/⚠️/❌ --> | <!-- FILL --> |
| <!-- Example --> 2024-01-15 | @qa_lead | ✅ | ✅ | ✅ | Baseline established |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

---

## Notes

<!-- FILL: Any additional context, caveats, or open questions -->

**Next Steps:**  
Once all gates pass, proceed to Phase 3 (Port Execution) using behavioral contracts and characterization tests as acceptance criteria.
