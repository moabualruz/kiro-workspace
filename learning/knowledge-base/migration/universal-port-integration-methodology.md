# Universal Port & Integration Methodology

**Category:** Knowledge Base / Migration  
**Created:** 2025-12-26  
**Domain:** Code Migration, Language Porting, System Integration  
**References:** 
- Strangler Fig Pattern (Martin Fowler)
- Branch by Abstraction (AWS Prescriptive Guidance)
- Anti-Corruption Layer (DDD)
- Characterization Testing (Michael Feathers)

---

## WHY (Problem Statement)

Code migration between languages, frameworks, or systems fails frequently due to:

1. **Context Loss**: AI agents and developers lose track of what has been migrated
2. **Behavioral Drift**: Applied standards before behavior is frozen causes subtle bugs
3. **Premature Integration**: Merging reference and target systems too early creates hybrid messes
4. **Implicit Knowledge**: Migration decisions exist only in developers' heads
5. **Scope Creep**: "Just fix this too" during migration causes cascading changes

**Core Insight**: Migration is not a single transformation—it's a disciplined multi-phase process where each phase has strict entry and exit criteria.

---

## WHEN (Applicability)

Use this methodology when:

- Porting code from one programming language to another
- Migrating frameworks (e.g., Express → Fastify, Spring → Quarkus)
- Moving from monolith to microservices
- Integrating legacy systems with modern applications
- Applying new architectural standards to existing code
- Any situation where behavior must be preserved while structure changes

**Prerequisites:**
- Source system accessible and readable
- Target system can be built/run independently
- Clear ownership of migration project
- Time allocated for proper phase execution (not "quick port")

---

## CORE AXIOMS (Non-Negotiable)

### Axiom 1: Two Systems Exist Until Proven Otherwise

```
┌─────────────────┐     ┌─────────────────┐
│ Reference System│     │  Target System  │
│      (RS)       │     │      (TS)       │
│                 │     │                 │
│ Faithful clone  │     │ Standards-      │
│ No standards    │     │ compliant       │
│ Behavior-exact  │     │ Long-term owner │
└─────────────────┘     └─────────────────┘
        │                       │
        └───────┬───────────────┘
                │
        ┌───────▼───────┐
        │  Conformance  │
        │    Layer      │
        │     (CL)      │
        │               │
        │ Translators   │
        │ Adapters      │
        │ Mappings      │
        └───────────────┘
```

**Rule**: RS and TS must not be merged until Phase 5 (slice-by-slice migration).

---

### Axiom 2: Behavior Is Frozen Before Architecture

**Correct Order:**
1. Create RS with exact source behavior
2. Add characterization tests that lock behavior
3. THEN apply target standards in TS
4. THEN migrate slices

**Incorrect Order (WILL FAIL):**
1. ~~Apply standards while translating~~ → Behavior drifts
2. ~~Refactor during translation~~ → Lost functionality
3. ~~Skip characterization tests~~ → No verification baseline

---

### Axiom 3: AI Agents Do Not "Know" The Project

All migration knowledge MUST be externalized:

```
context/
├── 00_identity.md           # What is this migration?
├── 01_dependency_inventory.md  # What do we depend on?
├── 02_dependency_gaps.md    # What's missing in target?
├── 03_behavioral_contracts.md  # What must be preserved?
├── 04_reference_status.md   # RS health
├── 05_target_standards.md   # TS rules
└── 06_mapping_tables.md     # Translations
```

**Rule**: Context files are re-read at session start. No assumptions.

---

## HOW (Implementation)

### Phase 0: Canonical Context System (CCS)

**Objective**: Establish single source of truth before any code is written.

**Tasks:**
1. Create `context/` directory structure
2. Document project identity (source, target, owner, timeline)
3. Inventory ALL dependencies (runtime, dev, implicit, infrastructure)
4. Analyze dependency gaps (found/partial/missing equivalents)
5. Document behavioral contracts (inputs, outputs, side effects)
6. Define target standards (structural, behavioral, code rules)
7. Initialize mapping tables (types, errors, events, APIs)

**Exit Criteria:**
- All 7 context files exist and are non-empty
- No blocking dependency gaps (or resolution plan exists)

**AI Constraints:** Read-only on existing code, write to context/ only.

---

### Phase 1: Reference System Creation

**Objective**: Faithful behavioral clone that compiles and runs.

**Tasks:**
1. **Mechanical Translation**: One source file → one target file
   - Preserve control flow exactly
   - Preserve data shapes exactly
   - Preserve ordering exactly
   - Preserve error semantics exactly
   - NO refactoring, NO stylistic cleanup
   
2. **Compile to Green**: Fix only what's needed to compile
   
3. **Run to Green**: Fix only what's needed to run
   
4. **Characterization Tests**: Lock in observed behavior
   - Golden master tests (capture actual output as expected)
   - Error case tests
   - Side effect tests
   - Timing/ordering tests (if relevant)

**Exit Criteria:**
- RS compiles without errors
- RS runs and produces expected output
- Characterization tests exist and pass (document count)
- `04_reference_status.md` updated

**AI Constraints:** May edit RS code, may NOT apply standards.

---

### Phase 2: Target Standards Declaration

**Objective**: Explicit, enforceable standards for the Target System.

**Standard Categories:**

| Category | Examples |
|----------|----------|
| **Structural** | Layering (DDD/Hexagonal/Clean), dependency directions, forbidden couplings |
| **Behavioral** | Error handling model, transaction semantics, event rules, consistency |
| **Code** | Naming conventions, module layout, mutability rules, interface patterns |

**Tasks:**
1. Document structural rules with rationale
2. Document behavioral rules with examples
3. Document code rules with patterns
4. Create example implementations for each category
5. Validate standards are specific (not vague guidelines)

**Exit Criteria:**
- `05_target_standards.md` complete
- Standards are measurable and enforceable
- Example code exists for each standard category

**AI Constraints:** May research standards, may NOT modify RS or TS code.

---

### Phase 3: Conformance Layer Introduction

**Objective**: Isolation boundary between RS and TS.

**Architecture:**

```
target_system/
├── domain/           # TS domain (standards-compliant)
├── application/      # TS application logic
├── ports/            # TS interfaces (defined by TS)
└── adapters/         # TS adapters (implemented by CL initially)

conformance_layer/
├── adapters/         # Translators that call RS
├── mappings/         # Type/error/event translations
└── README.md         # CL patterns and rules

reference_system/
├── src/              # Faithful behavioral clone
└── tests/            # Characterization tests
```

**Key Principle**: Ports are defined by TS. Adapters live in CL and call RS.

**Tasks:**
1. Define TS ports/interfaces (following target standards)
2. Create CL adapter stubs
3. Implement adapters that translate and call RS
4. Document all translations in `06_mapping_tables.md`
5. Wire TS to use CL

**Exit Criteria:**
- CL directory exists with adapters
- All RS functionality accessible through CL
- TS can call CL (even if TS is just a shell)
- Mapping tables document all translations

**AI Constraints:** May create CL, may NOT modify RS, may create TS interfaces only.

---

### Phase 4: Alignment Without Movement

**Objective**: TS runs correctly using RS behavior through CL.

**Key Principle**: NO FILES HAVE MOVED YET. RS code is still where it was.

**Tasks:**
1. Verify TS compiles with all standards enforced
2. Verify all behavior routes correctly through TS → CL → RS
3. Run characterization tests against TS entry points
4. Verify test results match RS exactly (100% parity)
5. Document any intentional differences

**Exit Criteria:**
- TS builds with zero warnings
- All characterization tests pass via TS→CL→RS path
- Standards verified (linting, type checking pass)
- No code has moved from RS to TS

**AI Constraints:** May edit TS and CL, may NOT move code, may NOT modify RS.

---

### Phase 5: Incremental Migration (Slice-Based)

**Objective**: Migrate vertical slices from RS to native TS implementation.

**Slice Definition:**
- One entry point (API endpoint, command, event handler)
- Complete behavior path (start → processing → result)
- All dependencies for that path

**Per-Slice Process:**

```
1. SELECT slice
   └── Define entry point, behavior path, dependencies

2. DUAL IMPLEMENTATION
   ├── Old path: TS → CL → RS
   └── New path: TS → native TS implementation

3. DIFFERENTIAL VALIDATION
   ├── Same inputs → same outputs?
   ├── Same error conditions → same errors?
   ├── Same side effects?
   └── Acceptable performance?

4. OWNERSHIP FLIP
   └── Route slice to TS implementation

5. DELETE RS CODE
   └── Remove RS code for this slice only
```

**Exit Criteria (per slice):**
- Native TS implementation exists
- Differential tests pass 100%
- Traffic routed to TS
- RS code for slice deleted

**AI Constraints:** May edit TS, may delete RS code for completed slices, ONE slice per task.

---

### Phase 6: Reference System Decommission

**Objective**: RS removed, CL minimized, TS owns everything.

**Tasks:**
1. Verify no remaining RS dependencies
2. Delete or archive `reference_system/` directory
3. Evaluate CL—keep useful third-party adapters, remove internal RS adapters
4. Run final test suite validation
5. Update documentation (remove RS references)
6. Mark migration complete in context files

**Exit Criteria:**
- RS directory deleted or archived
- CL contains only external integrations (if any)
- All tests pass against TS only
- Documentation reflects final state

---

## ANTI-PATTERNS (What to Avoid)

| Anti-Pattern | Impact | Prevention |
|--------------|--------|------------|
| **Big Bang Migration** | Everything breaks at once | Use slice-based approach |
| **Standards in RS** | Behavior drifts from source | Keep RS pure, standards in TS only |
| **Premature Movement** | Lost code, broken references | Movement only in Phase 5 |
| **Implicit Mappings** | Translation bugs | Document ALL mappings in context |
| **Skipped Phases** | Technical debt compounds | Enforce phase gates |
| **Assumed Knowledge** | AI loses context | Re-read context files every session |
| **Multiple Slices Per Task** | Scope creep | One slice, one task |

---

## INDUSTRY PATTERNS INCORPORATED

### Strangler Fig Pattern
- Phase 3-5 implement strangler fig
- CL acts as facade
- Slices are "vines" that replace branches

### Branch by Abstraction
- TS interfaces are abstractions
- CL provides old implementation
- Native TS provides new implementation
- Gradual switch-over

### Anti-Corruption Layer (DDD)
- CL protects TS domain from RS legacy concepts
- Translations happen in CL only
- TS domain stays clean

### Characterization Testing
- Phase 1 creates golden master tests
- Tests lock in behavior before refactoring
- Differential validation uses characterization approach

### Dual-Write/Parallel Run
- Phase 5 runs both paths
- Comparison validates equivalence
- Ownership flips after validation

---

## LANGUAGE/FRAMEWORK CONSIDERATIONS

| From | To | Special Considerations |
|------|-----|----------------------|
| **Dynamic → Static** | Python → Rust | Type mappings critical, may need Option<T> wrappers |
| **Static → Dynamic** | Java → JavaScript | Lose compile-time safety, add runtime validation |
| **OOP → Functional** | C# → Haskell | State management patterns change completely |
| **Sync → Async** | Ruby → Node.js | Callback/Promise transformations |
| **Framework Migration** | Express → Fastify | Middleware patterns differ |
| **Monolith → Microservices** | Modular Monolith → Distributed | Add network boundary handling |

---

## RESOURCES

### Templates
- `learning/templates/migration/` - Fill-in-the-blank project templates
- `learning/templates/migration/context/` - Context file templates
- `learning/templates/migration/phases/` - Phase execution guides
- `learning/templates/migration/prompts/` - AI task prompts

### Steering
- `.ai/control-sack/grains/migration-port-integration-steering.md` - Master steering
- `.ai/control-sack/grains/migration-phase-*-checklist.md` - Phase checklists
- `.ai/control-sack/grains/faithful-translation-steering.md` - ADD NOT SUBTRACT principle

### External References
- [Strangler Fig Pattern - Martin Fowler](https://martinfowler.com/bliki/StranglerFigApplication.html)
- [Branch by Abstraction - AWS](https://docs.aws.amazon.com/prescriptive-guidance/latest/modernization-decomposing-monoliths/branch-by-abstraction.html)
- [Working Effectively with Legacy Code - Michael Feathers](https://www.oreilly.com/library/view/working-effectively-with/0131177052/)
- [Anti-Corruption Layer - microservices.io](https://microservices.io/patterns/refactoring/anti-corruption-layer.html)

---

## QUICK REFERENCE

```
PHASE 0: Context → All context files exist
PHASE 1: Reference System → RS compiles, runs, tests pass
PHASE 2: Standards → TSS complete and enforceable
PHASE 3: Conformance Layer → CL wraps RS, TS calls CL
PHASE 4: Alignment → TS→CL→RS matches RS directly
PHASE 5: Slice Migration → Per-slice native TS + validation
PHASE 6: Decommission → RS deleted, TS owns all
```

**Key Rules:**
1. Phase gates are hard stops
2. One phase, one focus
3. No movement before Phase 5
4. No standards in RS
5. Context directory is sacred
