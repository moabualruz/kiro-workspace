# ⚠️ CRITICAL REMINDER: Remove Allow Attributes

## Purpose of This Document

This document serves as a **CRITICAL REMINDER** that all `#[allow(dead_code)]` and `#[allow(unused_imports)]` attributes in the dataset_builder module are **TEMPORARY** and **MUST BE REMOVED**.

## Why This Matters

- Allow attributes suppress compiler warnings
- They hide potential issues in production code
- They indicate incomplete integration
- They violate Rust best practices for production code
- They can mask real problems if left in place

## Current Status

**Status**: 🟡 ATTRIBUTES PRESENT - REMOVAL REQUIRED

The dataset_builder module currently has allow attributes because it's being built incrementally. These are acceptable **ONLY** during active development.

## Where to Find Details

**Primary Tracker**: `.kiro/specs/dataset-builder/ALLOW-ATTRIBUTES-TRACKER.md`

This tracker contains:

- Complete list of all attributes
- Exact file locations
- Removal conditions
- Verification commands
- Removal checklist

## When to Remove

### Phase 1: After Task 5 (Writer Module)

Remove from:

- `classifier.rs`
- `config.rs`
- `models.rs`
- `scanner.rs`

### Phase 2: After Task 6 (Command Handler)

Remove from:

- `mod.rs`

## How to Verify Removal

After removing attributes, run:

```bash
# Should show ZERO warnings
cargo build --target x86_64-pc-windows-gnu

# Should show ZERO warnings
cargo clippy --target x86_64-pc-windows-gnu

# All tests should pass
cargo test --target x86_64-pc-windows-gnu
```

## Consequences of Forgetting

If attributes are not removed:

- ❌ Code quality standards violated
- ❌ Potential issues hidden
- ❌ Feature not truly complete
- ❌ Technical debt accumulated
- ❌ Bad example for future development

## Automated Checks

Before marking tasks complete, check:

```bash
# Count remaining attributes (should be 0 when done)
grep -r "#\[allow" src/commands/dataset_builder/ | wc -l

# Find specific locations
grep -rn "#\[allow(dead_code)\]" src/commands/dataset_builder/
grep -rn "#\[allow(unused_imports)\]" src/commands/dataset_builder/
```

## Integration with Workflow

This reminder is integrated into:

1. **Task Descriptions**: Tasks 5 and 6 include removal reminders
2. **Steering Rules**: `.kiro/steering/rust-code-quality.md` enforces this
3. **Tracker File**: `.kiro/specs/dataset-builder/ALLOW-ATTRIBUTES-TRACKER.md` tracks progress
4. **Summary Document**: `automation/WARNINGS-FIXES-SUMMARY.md` documents the plan

## Final Verification Checklist

Before closing the dataset-builder feature:

- [ ] All `#[allow(dead_code)]` removed
- [ ] All `#[allow(unused_imports)]` removed
- [ ] `cargo build` shows 0 warnings
- [ ] `cargo clippy` shows 0 warnings
- [ ] `cargo test` all passing
- [ ] Tracker file updated to COMPLETE
- [ ] This reminder file archived or deleted

## Questions?

If unsure about removing an attribute:

1. Check the tracker file for context
2. Review the steering rule for guidelines
3. Run the verification commands
4. Ensure the code using the API is implemented

---

**Remember**: These attributes are a **temporary development tool**, not a permanent solution. They **MUST** be removed for production-quality code.
