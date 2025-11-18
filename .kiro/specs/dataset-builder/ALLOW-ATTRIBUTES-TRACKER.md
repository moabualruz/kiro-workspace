# Allow Attributes Removal Tracker

## ⚠️ IMPORTANT: Temporary Attributes Only

All `#[allow(dead_code)]` and `#[allow(unused_imports)]` attributes in this module are **TEMPORARY** and must be removed once development is complete.

## Current Status: 🟢 TASK 6 COMPLETE - READY FOR PHASE 2

All `#[allow(dead_code)]` attributes have been removed from classifier.rs, config.rs, models.rs, scanner.rs, and writer.rs. Only `#[allow(unused_imports)]` attributes remain in mod.rs pending Task 7 completion.

**Task 6 Implementation Complete:**

- ✅ writer.rs fully implemented with split-mode support
- ✅ DatasetCategory enum with from_file_type() mapping
- ✅ Combined mode: writes to training-data.jsonl
- ✅ Split mode: writes to shared.jsonl, planner.jsonl, coder.jsonl
- ✅ Category assignment rules implemented
- ✅ WriteResult and CategoryCounts structs added
- ✅ All tests passing
- ✅ Zero diagnostics errors

## Attributes to Remove

### Module: `src/commands/dataset_builder/mod.rs`

**Attributes**:

- `#[allow(unused_imports)]` on 4 `pub use` statements

**Remove When**: Task 6 (Command handler implementation) is complete

**Verification**:

```bash
# After removal, this should show no warnings:
cargo build --target x86_64-pc-windows-gnu
```

---

### Module: `src/commands/dataset_builder/classifier.rs`

**Attributes**:

- `#[allow(dead_code)]` on `FileClassifier` struct
- `#[allow(dead_code)]` on `ClassifiedFile` struct
- `#[allow(dead_code)]` on `ClassificationResult` struct
- `#[allow(dead_code)]` on `impl FileClassifier` block

**Remove When**: Task 5 (Writer module implementation) is complete

**Why**: Writer module will use these types to generate output files

---

### Module: `src/commands/dataset_builder/config.rs`

**Attributes**:

- `#[allow(dead_code)]` on `ClassificationRule` struct
- `#[allow(dead_code)]` on `DatasetConfig` struct
- `#[allow(dead_code)]` on `PartialConfig` struct
- `#[allow(dead_code)]` on `impl DatasetConfig` block

**Remove When**: Task 5 (Writer module implementation) is complete

**Why**: Writer module will use DatasetConfig for configuration

---

### Module: `src/commands/dataset_builder/models.rs`

**Attributes**:

- `#[allow(dead_code)]` on `FileType` enum
- `#[allow(dead_code)]` on `DatasetEntry` struct
- `#[allow(dead_code)]` on `EntryMetadata` struct
- `#[allow(dead_code)]` on `UnknownReport` struct
- `#[allow(dead_code)]` on `impl DatasetEntry` block
- `#[allow(dead_code)]` on `impl EntryMetadata` block
- `#[allow(dead_code)]` on `impl UnknownReport` block

**Remove When**: Task 5 (Writer module implementation) is complete

**Why**: Writer module will create DatasetEntry instances and write them to files

---

### Module: `src/commands/dataset_builder/scanner.rs`

**Attributes**:

- `#[allow(dead_code)]` on `ScannedFile` struct
- `#[allow(dead_code)]` on `ScanResult` struct
- `#[allow(dead_code)]` on `ScanError` struct
- `#[allow(dead_code)]` on `ScanDecision` enum
- `#[allow(dead_code)]` on `FileScanner` struct
- `#[allow(dead_code)]` on `impl FileScanner` block

**Remove When**: Task 5 (Writer module implementation) is complete

**Why**: Writer module will use FileScanner to scan workspace files

---

## Removal Checklist

### Phase 1: After Task 5 (Writer Module) ✅ COMPLETE

- [x] Remove all attributes from `classifier.rs`
- [x] Remove all attributes from `config.rs`
- [x] Remove all attributes from `models.rs`
- [x] Remove all attributes from `scanner.rs`
- [x] Verify syntax: `getDiagnostics` shows no errors
- [x] Check for warnings: Only `#[allow(unused_imports)]` remain in `mod.rs`

### Phase 2: After Task 6 (Command Handler)

- [ ] Remove all attributes from `mod.rs`
- [ ] Verify build: `cargo build --target x86_64-pc-windows-gnu`
- [ ] Verify tests: `cargo test --target x86_64-pc-windows-gnu`
- [ ] Check for warnings: Should be ZERO warnings
- [ ] Run clippy: `cargo clippy --target x86_64-pc-windows-gnu`
- [ ] Update this tracker to COMPLETE status

### Phase 3: Final Verification

- [ ] Full clean build: `cargo clean && cargo build --release --target x86_64-pc-windows-gnu`
- [ ] All tests pass: `cargo test --target x86_64-pc-windows-gnu`
- [ ] Zero warnings confirmed
- [ ] Update `WARNINGS-FIXES-SUMMARY.md` with final status
- [ ] Archive this tracker file

## Automated Reminder

Add this to your task completion checklist:

**Before marking Task 5 complete**:

```bash
# Check this file and remove Phase 1 attributes
cat .kiro/specs/dataset-builder/ALLOW-ATTRIBUTES-TRACKER.md
```

**Before marking Task 6 complete**:

```bash
# Check this file and remove Phase 2 attributes
cat .kiro/specs/dataset-builder/ALLOW-ATTRIBUTES-TRACKER.md
```

## Quick Reference Commands

### Find All Allow Attributes

```bash
# From automation directory
grep -r "#\[allow(dead_code)\]" src/commands/dataset_builder/
grep -r "#\[allow(unused_imports)\]" src/commands/dataset_builder/
```

### Count Remaining Attributes

```bash
# Should be 0 when complete
grep -r "#\[allow" src/commands/dataset_builder/ | wc -l
```

### Verify Clean Build

```bash
cargo build --target x86_64-pc-windows-gnu 2>&1 | grep -E "warning|error"
# Expected: No output (zero warnings, zero errors)
```

## Status History

| Date | Status | Task | Notes |
|------|--------|------|-------|
| 2024-11-16 | 🟡 IN DEVELOPMENT | Task 4 Complete | All attributes added, 0 warnings achieved |
| 2024-11-16 | 🟢 PHASE 1 COMPLETE | Task 5 Complete | Module attributes removed, writer.rs created |
| 2024-11-16 | 🟢 TASK 6 COMPLETE | Task 6 Complete | Writer module with split-mode support implemented |
| TBD | ✅ COMPLETE | Task 7 Complete | All attributes removed, zero warnings |

---

**⚠️ DO NOT FORGET**: This is a critical cleanup step. The attributes are a temporary measure during incremental development and MUST be removed for production code quality.
