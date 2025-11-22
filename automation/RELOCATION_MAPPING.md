# File Relocation Mapping - Milestone 1

## Overview

This document identifies all files that need to be relocated as part of the project restructuring, including binary entry points, configuration files, build scripts, and obsolete code.

## Relocation Categories

### 1. Binary Entry Points (Candidates for `src/bin/`)

**Current Status**: Single entry point in `src/main.rs`

**Analysis**:
- `src/main.rs` - Primary CLI binary entry point
- Currently serves as the only binary
- No additional binaries identified in current structure

**Recommendation**:
- Keep `src/main.rs` as primary entry point for now
- If multiple binaries needed in future, move to `src/bin/main.rs`
- Document binary organization in Cargo.toml

**Action**: No relocation needed at this time

---

### 2. Configuration Files (Move to `config/`)

**Current Status**: Configuration files already organized in `config/` directory

**Files Already in Place**:
- ✅ `config/clippy.toml` - Clippy linting rules
- ✅ `config/rust-toolchain.toml` - Rust version specification
- ✅ `config/insta.yaml` - Snapshot testing configuration
- ✅ `config/.env.example` - Environment variables template

**Files in `.cargo/` Directory**:
- `automation/.cargo/config.toml` - Cargo configuration

**Recommendation**:
- Configuration files are already properly organized
- `.cargo/config.toml` should remain in `.cargo/` (Cargo standard location)
- No relocation needed

**Action**: No relocation needed - already compliant

---

### 3. Build Scripts and Automation (Move to `scripts/`)

**Current Status**: No dedicated `scripts/` directory exists

**Build-Related Files Identified**:
- `automation/build-output.log` - Build output log
- `automation/build-verification.log` - Build verification log
- `automation/check-full.txt` - Cargo check output
- `automation/check-output.txt` - Cargo check output
- `automation/combined-build-and-test-log.txt` - Combined logs
- `automation/doc-build-fixed.log` - Documentation build log
- `automation/doc-build.log` - Documentation build log
- `automation/doc-tests-fixed.log` - Documentation test log
- `automation/doc-tests.log` - Documentation test log
- `automation/full-doc-output.txt` - Full documentation output
- `automation/test_build.txt` - Test build output
- `automation/test-output.log` - Test output log
- `automation/test-results.log` - Test results log
- `automation/test-verification.log` - Test verification log
- `automation/clippy-verification.log` - Clippy verification log

**Analysis**:
- These are build artifacts and logs, not build scripts
- No actual build scripts (shell scripts, PowerShell scripts) identified
- Logs should be moved to `logs/` directory (already exists)
- No build automation scripts found in root

**Recommendation**:
- Create `scripts/` directory structure:
  - `scripts/build/` - Build automation scripts (when created)
  - `scripts/legacy/` - Legacy scripts (when identified)
- Move log files to `logs/` directory (already exists)
- No immediate action needed - structure ready for future scripts

**Action**: Create `scripts/` directory structure (empty for now)

---

### 4. Obsolete Code (Move to `legacy/`)

**Current Status**: Deprecated code already organized in `src/deprecated/`

**Files Already in Place**:
- ✅ `src/deprecated/mod.rs` - Deprecated module root
- ✅ `src/deprecated/DEPRECATION.md` - Deprecation documentation
- ✅ `src/deprecated/modules/` - Deprecated sub-modules
  - `src/deprecated/modules/mod.rs`
  - `src/deprecated/modules/backward_compat.rs`
  - `src/deprecated/modules/MIGRATION.md`

**Additional Deprecated Files**:
- `automation/deprecated/` - Separate deprecated directory
  - `automation/deprecated/DEPRECATION.md`
  - `automation/deprecated/INVENTORY.md`
  - `automation/deprecated/lib.rs`
  - `automation/deprecated/mod.rs`
  - `automation/deprecated/modules/`

**Analysis**:
- Deprecated code is already organized
- Two separate deprecated directories exist (in src/ and root)
- Need to consolidate and clarify structure

**Recommendation**:
- Keep `src/deprecated/` for deprecated source code
- Move `automation/deprecated/` contents to `legacy/` directory
- Create `legacy/` directory at project root
- Document deprecation timeline and migration paths

**Action**: 
1. Create `legacy/` directory
2. Move `automation/deprecated/` to `legacy/deprecated/`
3. Update references in documentation

---

### 5. Log Files (Move to `logs/`)

**Current Status**: `logs/` directory already exists

**Log Files to Relocate**:
- `automation/build-output.log` → `logs/build-output.log`
- `automation/build-verification.log` → `logs/build-verification.log`
- `automation/check-full.txt` → `logs/check-full.txt`
- `automation/check-output.txt` → `logs/check-output.txt`
- `automation/combined-build-and-test-log.txt` → `logs/combined-build-and-test-log.txt`
- `automation/doc-build-fixed.log` → `logs/doc-build-fixed.log`
- `automation/doc-build.log` → `logs/doc-build.log`
- `automation/doc-tests-fixed.log` → `logs/doc-tests-fixed.log`
- `automation/doc-tests.log` → `logs/doc-tests.log`
- `automation/full-doc-output.txt` → `logs/full-doc-output.txt`
- `automation/test_build.txt` → `logs/test_build.txt`
- `automation/test-output.log` → `logs/test-output.log`
- `automation/test-results.log` → `logs/test-results.log`
- `automation/test-verification.log` → `logs/test-verification.log`
- `automation/clippy-verification.log` → `logs/clippy-verification.log`

**Recommendation**:
- Move all log files to `logs/` directory
- Add `logs/` to `.gitignore` (if not already present)
- Keep logs directory for build artifacts

**Action**: Move log files to `logs/` directory

---

## Relocation Summary

### Files to Relocate

| Category | Source | Destination | Count | Status |
|----------|--------|-------------|-------|--------|
| Configuration | Already in `config/` | No change | 4 | ✅ Complete |
| Build Scripts | None identified | `scripts/` | 0 | Ready |
| Deprecated Code | `automation/deprecated/` | `legacy/deprecated/` | 5 | Pending |
| Log Files | Root directory | `logs/` | 15 | Pending |
| Binary Entry Points | `src/main.rs` | No change | 1 | ✅ Complete |

### Total Files to Relocate: 20

---

## Directory Structure After Relocation

```
automation/
├── Cargo.toml
├── Cargo.lock
├── src/
│   ├── main.rs                    # Primary entry point (unchanged)
│   ├── lib.rs
│   ├── cli/
│   ├── commands/
│   ├── core/
│   ├── deprecated/                # Deprecated source code
│   ├── infrastructure/
│   └── utils/
├── config/                        # Configuration files (unchanged)
│   ├── clippy.toml
│   ├── rust-toolchain.toml
│   ├── insta.yaml
│   └── .env.example
├── scripts/                       # Build scripts (new, empty)
│   ├── build/
│   └── legacy/
├── legacy/                        # Obsolete code (new)
│   └── deprecated/
│       ├── DEPRECATION.md
│       ├── INVENTORY.md
│       ├── lib.rs
│       ├── mod.rs
│       └── modules/
├── logs/                          # Build logs (existing)
│   ├── build-output.log
│   ├── test-results.log
│   └── ... (other logs)
├── tests/                         # Integration tests
├── docs/                          # Documentation
└── .gitignore                     # Updated to include logs/
```

---

## Implementation Plan

### Phase 1: Create Directory Structure
1. Create `scripts/` directory with subdirectories
2. Create `legacy/` directory
3. Verify `logs/` directory exists

### Phase 2: Move Deprecated Code
1. Move `automation/deprecated/` contents to `legacy/deprecated/`
2. Update any references to deprecated code
3. Verify imports still work

### Phase 3: Move Log Files
1. Move all `.log` and `.txt` files to `logs/` directory
2. Update `.gitignore` to include `logs/`
3. Update any build scripts that reference log locations

### Phase 4: Verification
1. Run `cargo check` to verify no import errors
2. Run `cargo build` to verify build succeeds
3. Run `cargo test` to verify tests pass
4. Verify binary size (baseline for comparison)

---

## Files NOT Requiring Relocation

### Documentation Files (Keep in Root)
- `README.md` - Project overview
- `ARCHITECTURE.md` - Architecture documentation
- `CONTRIBUTING.md` - Contribution guidelines
- `GETTING_STARTED.md` - Getting started guide
- `QUICKSTART.md` - Quick start guide
- `MODULES.md` - Module documentation
- `DOCUMENTATION_INDEX.md` - Documentation index
- `RELEASE_NOTES_*.md` - Release notes
- `VERSION` - Version file

### Project Files (Keep in Root)
- `Cargo.toml` - Project manifest
- `Cargo.lock` - Dependency lock
- `.gitignore` - Git ignore rules
- `.gitkeep` - Git keep file

### Build Artifacts (Keep in Target)
- `target/` - Build output directory

### Research and Analysis Files (Keep in Root)
- `CURRENT_STRUCTURE.md` - Current structure documentation
- `RESEARCH_FINDINGS_1_0.md` - Research findings
- `RELOCATION_MAPPING.md` - This file

---

## Cargo.toml Updates Required

### Current Configuration
```toml
[package]
name = "automation"
version = "0.1.0"
edition = "2021"

[dependencies]
# ... dependencies

[profile.release]
# ... release profile
```

### No Changes Required
- Configuration files are already in standard locations
- Cargo automatically finds `.cargo/config.toml`
- No Cargo.toml updates needed for relocation

---

## .gitignore Updates Required

### Current Entries
- Likely includes `target/`, `*.log`, etc.

### Additions Needed
```gitignore
# Build logs
logs/*.log
logs/*.txt

# Legacy code (if needed)
legacy/

# Scripts (if needed)
scripts/
```

---

## Verification Checklist

- [ ] `scripts/` directory created with subdirectories
- [ ] `legacy/` directory created
- [ ] Deprecated code moved to `legacy/deprecated/`
- [ ] Log files moved to `logs/`
- [ ] `.gitignore` updated
- [ ] `cargo check` passes
- [ ] `cargo build` succeeds
- [ ] `cargo test` passes
- [ ] Binary size measured and documented
- [ ] All imports verified
- [ ] Documentation updated

---

## Next Steps

1. **Task 1.3**: Analyze test code distribution
2. **Task 1.4**: Create property test for directory structure compliance
3. **Task 2.x**: Create new directory structure
4. **Task 3.x**: Extract test code
5. **Task 4.x**: Move configuration and build files
6. **Task 5.x**: Update import paths and module declarations
