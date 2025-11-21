# Test Extraction Quick Reference

## The Problem in 30 Seconds

- **398 files** have embedded test code
- **~27,000 lines** of test code mixed with production code
- Tests compiled into binary (increases size by 5-10%)
- Violates Rust best practices

## The Solution in 30 Seconds

Move all `#[cfg(test)]` modules from `src/` to `tests/` directory.

## Key Statistics

| Metric | Value |
|--------|-------|
| Files with embedded tests | 398 |
| Estimated test code lines | 27,000+ |
| Estimated effort | 8-13 hours |
| Expected binary size reduction | 5-10% |
| Test pass rate target | 100% |

## Module Breakdown

### High Priority (130+ files)

- Workflow: 50+ files
- Standards: 50+ files
- Learning: 30+ files

### Medium Priority (66 files)

- Protocol: 16 files
- Generation: 15 files
- Governance: 15 files
- Metadata: 20 files

### Low Priority (202 files)

- CLI: 20 files
- LLM Integration: 10 files
- Document Management: 11 files
- Commands: 7 files
- Core: 6 files
- Build: 5 files
- Storage: 4 files
- Telemetry: 5 files
- Testing: 9 files
- Migration: 3 files
- MCP: 2 files

## Implementation Timeline

| Phase | Duration | Tasks |
|-------|----------|-------|
| 1. Preparation | 2 hours | Create structure, prepare automation |
| 2. Extraction | 4 hours | Run automated extraction |
| 3. Verification | 4 hours | Test, verify, fix issues |
| 4. CI/CD Updates | 2 hours | Update pipelines |
| 5. Documentation | 1 hour | Update guides |
| **Total** | **13 hours** | **Complete refactoring** |

## Before & After

### Before

```rust
// src/workflow/validation.rs
pub fn validate() { ... }

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_validate() { ... }
}
```

### After

```rust
// src/workflow/validation.rs
pub fn validate() { ... }

// tests/workflow/validation_tests.rs
use workspace_tools::workflow::validation::*;

#[test]
fn test_validate() { ... }
```

## Expected Benefits

✅ Smaller binary (5-10% reduction)
✅ Cleaner production code
✅ Better test organization
✅ Follows Rust conventions
✅ Faster compilation
✅ Better IDE support
✅ Easier maintenance

## Success Criteria

- [ ] All 398 files extracted
- [ ] All tests pass
- [ ] No compilation errors
- [ ] Binary size reduced
- [ ] CI/CD passes
- [ ] Test coverage maintained

## Related Documents

| Document | Purpose |
|----------|---------|
| TEST_REORGANIZATION_PLAN.md | Detailed strategy and phases |
| TEST_EXTRACTION_ANALYSIS.md | Complete analysis of all 398 files |
| TEST_EXTRACTION_SPEC.md | Formal specification |
| TEST_REFACTORING_SUMMARY.md | Executive summary |

## Quick Commands

```bash
# Check current test count
cargo test --lib -- --list | wc -l

# Run all tests
cargo test

# Check binary size before
ls -lh target/release/wst

# Build release
cargo build --release

# Check binary size after
ls -lh target/release/wst

# Run clippy
cargo clippy --all-targets --all-features
```

## File Organization Pattern

```
tests/
├── common/
│   ├── fixtures.rs
│   ├── helpers.rs
│   └── mod.rs
├── {module}/
│   ├── {submodule}_tests.rs
│   ├── {submodule}_integration_tests.rs
│   └── mod.rs
└── ...
```

## Naming Convention

- `{module}_tests.rs` - Unit tests extracted from module
- `{module}_integration_tests.rs` - Integration tests
- `{module}_property_tests.rs` - Property-based tests
- `test_fixtures.rs` - Shared test fixtures
- `test_utils.rs` - Test utilities

## Import Pattern

```rust
// In tests/workflow/validation_tests.rs
use workspace_tools::workflow::validation::*;

#[test]
fn test_something() {
    // test code
}
```

## Automation Script Pseudocode

```rust
for each file in src/ {
    if file contains #[cfg(test)] {
        1. Extract test module code
        2. Create corresponding test file in tests/
        3. Remove #[cfg(test)] block from source
        4. Update imports in test file
        5. Verify compilation
    }
}
```

## Risks & Mitigations

| Risk | Mitigation |
|------|-----------|
| Broken imports | Automated script + verification |
| Lost tests | Run full test suite after |
| Compilation errors | Incremental extraction |
| CI/CD failures | Update test discovery paths |

## Approval Checklist

- [ ] Product Owner: Approved
- [ ] Technical Lead: Approved
- [ ] QA: Approved
- [ ] DevOps: Approved

## Contact & Questions

For detailed information, refer to:

- Strategy: TEST_REORGANIZATION_PLAN.md
- Analysis: TEST_EXTRACTION_ANALYSIS.md
- Specification: TEST_EXTRACTION_SPEC.md
