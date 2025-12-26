# SRP Compliance Report - RiceCoder

**Analysis Date:** December 26, 2025  
**Analyst:** Rice (SRP Compliance Sub-Agent)  
**Scope:** All crates in `projects/ricecoder/crates/`

---

## Executive Summary

**Total Crates Reviewed:** 9  
**Total Files Reviewed:** 174  
**SRP Violations Found:** 27  
**Critical Violations:** 4 files (>1000 lines)  
**Overall Grade:** **B-** (Partial Compliance - 84.5% pass rate)

### Severity Breakdown

| Severity | Count | Percentage |
|----------|-------|------------|
| Critical (>1000 lines) | 4 | 2.3% |
| High (500-1000 lines) | 19 | 10.9% |
| Medium (Multiple responsibilities) | 4 | 2.3% |
| **Total Violations** | **27** | **15.5%** |
| **Compliant Files** | **147** | **84.5%** |

### Key Findings

**Strengths:**
- 84.5% of files demonstrate strong SRP compliance
- Excellent separation in ricecoder-api, ricecoder-cli, ricecoder-activity-log (100% compliant)
- Clean error handling modules across all crates
- Strong use of traits for abstraction

**Critical Issues:**
- **ricecoder-tui** has 4 critical violations (1136-1642 lines)
- **ricecoder-mcp** has 6 files >500 lines with god object patterns
- **ricecoder-commands** has god object pattern in CommandRegistry
- **ricecoder-agents** has integration layer mixing 7 concerns

---

## Crate-by-Crate Analysis

### 1. ricecoder-tui

**Overall Assessment:** ⚠️ **CRITICAL**  
**Files Analyzed:** 100  
**Violations Found:** 20 (20%)  
**Grade:** **C-**

#### Critical Violations (>1000 Lines)

##### performance.rs - 1642 lines

**Responsibilities:** 7+ distinct concerns  
**Severity:** CRITICAL

| Responsibility | Lines | Type |
|----------------|-------|------|
| Lazy loading | 1-108 | Infrastructure |
| Diff optimization | 110-152 | UI Performance |
| FPS tracking | 154-266 | Monitoring |
| Memory profiling | 267-460 | System Monitoring |
| Content caching | 461-556 | Data Management |
| Job queue | 557-1000 | Task Scheduling |
| Progress reporting | 1001-1270 | UI Feedback |
| CPU/Memory profiling | 1271-1640 | Diagnostics |

**Fix:** Split into 7 modules (~230 lines each)

---

##### plugins.rs - 1596 lines

**Responsibilities:** 8+ distinct concerns  
**Severity:** CRITICAL

**God Object:** PluginManager (426 lines, 15+ methods)

**Fix:** Split into 8 modules (~200 lines each):
- plugin/core.rs
- plugin/theme.rs  
- plugin/registry.rs
- plugin/sandbox.rs
- plugin/manager.rs
- plugin/discovery.rs
- plugin/extensions.rs
- plugin/marketplace.rs

---

##### app_context.rs - 1229 lines

**Responsibilities:** 6+ distinct concerns  
**Severity:** CRITICAL

**God Object:** AppState (144 line struct, 11+ fields mixing UI/domain/infrastructure)

**Fix:** Split by DDD layers into 6 modules (~200 lines each)

---

##### monitoring.rs - 1136 lines

**Responsibilities:** 6+ distinct concerns  
**Severity:** CRITICAL

**Fix:** Split into 6 monitoring modules (~190 lines each)

---

#### High Violations (500-1000 Lines)

| File | Lines | Responsibilities | Severity |
|------|-------|------------------|----------|
| view.rs | 1041 | 5 (all app modes) | HIGH |
| model.rs | 869 | 12+ (god struct) | HIGH |
| style.rs | 845 | 4 | HIGH |
| widgets.rs | 840 | 4 | HIGH |
| mod.rs | 822 | 3+ | HIGH |
| input_area.rs | 821 | 4 | HIGH |
| main.rs | 803 | 5 | HIGH |
| app.rs | 773 | 5 | HIGH |
| terminal_state.rs | 714 | 3 | HIGH |
| error_handling.rs | 667 | 4 | HIGH |
| handler.rs | 656 | 3 | HIGH |
| layout.rs | 620 | 4 | HIGH |
| update.rs | 611 | Multiple | HIGH |
| reactive_ui_updates.rs | 571 | 4 | HIGH |
| command_palette.rs | 553 | 3 | HIGH |
| error.rs | 538 | 7 | HIGH |

**Total:** 16 high-severity violations

---

### 2. ricecoder-mcp

**Overall Assessment:** ⚠️ **Needs Work**  
**Files Analyzed:** 28  
**Violations Found:** 6 (21.4%)  
**Grade:** **B-**

#### Violations

##### server_management.rs - 890 lines  
**Responsibilities:** 4  
**Severity:** HIGH  
**God Object:** ServerManager  
**Fix:** Split into 5 modules

---

##### tool_execution.rs - 825 lines  
**Responsibilities:** 5  
**Severity:** HIGH  
**God Method:** execute() (303 lines)  
**Fix:** Split into 5 modules

---

##### tool_orchestration.rs - 798 lines  
**Responsibilities:** 4  
**Severity:** MEDIUM  
**Fix:** Split into 5 modules

---

##### transport.rs - 674 lines  
**Responsibilities:** 4 (3 transport types)  
**Severity:** MEDIUM  
**Fix:** Split into transport/ directory with 4 modules

---

##### protocol_validation.rs - 656 lines  
**Responsibilities:** 3 (cohesive)  
**Severity:** LOW-MEDIUM  
**Fix:** Optional split

---

##### config.rs - 572 lines  
**Responsibilities:** 3 (cohesive)  
**Severity:** LOW  
**Fix:** Optional split

---

### 3. ricecoder-commands

**Overall Assessment:** ✅ **Good**  
**Files Analyzed:** 14  
**Violations Found:** 3 (21.4%)  
**Grade:** **B+**

#### Violations

##### executor.rs - 488 lines  
**God Object:** CommandRegistry (158 lines)  
**Fix:** Split into registry/ directory with 4 modules

---

##### manager.rs - 307 lines  
**Mixed validation logic (84 lines)**  
**Fix:** Extract to argument_validator.rs

---

##### registry.rs - 289 lines  
**Hardcoded built-in commands (152 lines)**  
**Fix:** Move to builtin/slash_commands.rs

---

### 4. ricegrep-core

**Overall Assessment:** ✅ **Excellent**  
**Files Analyzed:** 14  
**Violations Found:** 3 (21.4%)  
**Grade:** **A-**

#### Minor Violations

##### ports.rs - 72 lines  
**4 port abstractions**  
**Fix:** Split into ports/ directory

---

##### aggregates.rs - 128 lines  
**2 aggregate roots**  
**Fix:** Split into aggregates/ directory

---

##### value_objects.rs - 149 lines  
**3 value objects**  
**Fix:** Split into value_objects/ directory

---

### 5. ricecoder-activity-log

**Overall Assessment:** ✅ **Perfect**  
**Files Analyzed:** 9  
**Violations Found:** 0 (0%)  
**Grade:** **A+**

All 9 files demonstrate excellent SRP compliance.

---

### 6. ricecoder-agents

**Overall Assessment:** ✅ **Good**  
**Files Analyzed:** 3  
**Violations Found:** 1 (33%)  
**Grade:** **B+**

#### Violation

##### mcp_integration.rs - 897 lines  
**Responsibilities:** 7  
**Severity:** MEDIUM-HIGH  
**Fix:** Split into 5 modules

---

### 7-9. ricecoder-api, ricecoder-cli, ricecoder-ide

**Overall Assessment:** ✅ **Perfect**  
**Violations Found:** 0 (0% each)  
**Grade:** **A+** (all)

Excellent architectural patterns with perfect SRP compliance.

---

## Priority Fixes

### Phase 1: Critical (Week 1)

**ricecoder-tui** - 4 files → 27 modules
1. performance.rs (1642 → 7 files)
2. plugins.rs (1596 → 8 files)
3. app_context.rs (1229 → 6 files)
4. monitoring.rs (1136 → 6 files)

**Effort:** 12-15 days

---

### Phase 2: High (Week 2)

**ricecoder-tui** - 8 files
5. model.rs → 9 modules
6. view.rs → 5 modules
7. app.rs → Extract managers
8. widgets.rs, style.rs, layout.rs

**ricecoder-mcp** - 3 files
9. server_management.rs → 5 modules
10. tool_execution.rs → 5 modules
11. transport.rs → 4 modules

**Effort:** 15-20 days

---

### Phase 3: Medium (Week 3)

**ricecoder-commands** - 3 files
12. executor.rs
13. manager.rs
14. registry.rs

**ricecoder-agents**
15. mcp_integration.rs → 5 modules

**ricegrep-core**
16. ports.rs, aggregates.rs, value_objects.rs

**Effort:** 5-7 days

---

## Metrics Summary

### Overall Workspace

| Metric | Current | Target | Status |
|--------|---------|--------|--------|
| Total files | 174 | - | - |
| SRP violations | 27 (15.5%) | <10% | ⚠️ Above |
| Files >1000 lines | 4 (2.3%) | 0% | ❌ FAIL |
| Files >500 lines | 25 (14.4%) | <10% | ⚠️ Above |
| God objects | 8 | 0 | ❌ FAIL |
| Average file size | 267 lines | <250 | ⚠️ Close |

### By Crate

| Crate | Files | Violations | % | Grade |
|-------|-------|------------|---|-------|
| ricecoder-activity-log | 9 | 0 | 100% | A+ |
| ricecoder-api | 17 | 0 | 100% | A+ |
| ricecoder-cli | 37 | 0 | 100% | A+ |
| ricecoder-ide | 32 | 0 | 100% | A+ |
| ricegrep-core | 14 | 3 | 78.6% | A- |
| ricecoder-commands | 14 | 3 | 78.6% | B+ |
| ricecoder-agents | 3 | 1 | 66.7% | B+ |
| ricecoder-mcp | 28 | 6 | 78.6% | B- |
| ricecoder-tui | 100 | 20 | 80.0% | C- |

---

## Patterns to Apply

### God Object Refactoring
**Reference:** `.ai/control-sack/grains/architecture-god-object-refactoring.md`

### Layered Architecture (DDD)
**Apply to:** app_context.rs, model.rs

### Module Extraction
**Apply to:** All >500 line files

### Interface Segregation
**Apply to:** CommandRegistry, AppState

---

## Recommendations

### Immediate (This Sprint)
1. Establish file size limits (hard cap: 500 lines)
2. Refactor 4 critical TUI files
3. Code review process enforcement

### Medium-Term (Next 2 Sprints)
4. Apply DDD patterns
5. Refactor high-priority violations
6. Consolidate duplications

### Long-Term
7. Architectural boundaries
8. Automated enforcement
9. Knowledge sharing

---

## Conclusion

**Overall Grade:** **B-** (84.5% Compliance)

**Strengths:**
- 4 crates achieve perfect compliance
- Strong patterns in API, CLI, IDE
- Excellent error handling

**Critical Issues:**
- ricecoder-tui has 4 files >1000 lines
- 8 god objects across codebase
- 25 files exceed 500 lines

**Path to Compliance:**
- Week 1: 4 critical files → 27 modules
- Week 2: High-priority violations
- Week 3: Medium-priority cleanup

**Estimated Effort:** 4-6 weeks for >95% compliance

---

**Report Generated:** December 26, 2025  
**Next Review:** After Sprint 1 completion
