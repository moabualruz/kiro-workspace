# God Object Refactoring Steering

**Category:** Architecture  
**Scope:** Language-agnostic  
**Authority:** Generic pattern (see Language-Specific Investigation section)

---

## 1. Purpose

Apply this pattern when:
- A single file/module has grown beyond manageable size
- Multiple unrelated responsibilities coexist in one unit
- Changes to one feature require touching the same file as unrelated features
- Testing requires understanding too many concepts simultaneously
- New team members struggle to understand the component's scope

**Not applicable when:**
- File is large but highly cohesive (single responsibility, well-organized)
- Splitting would create excessive indirection without clarity gains
- File contains generated code or data structures

---

## 2. Problem Statement

### Signs of a God Object

**Size Metrics:**
- **Warning threshold:** 500+ lines
- **Critical threshold:** 1000+ lines
- **Emergency threshold:** 2000+ lines

**Responsibility Metrics:**
- Handles 3+ distinct business concerns
- Mixed abstraction levels (infrastructure + business logic + presentation)
- 5+ reasons to change (violates Single Responsibility Principle)

**Change Frequency:**
- Modified in 50%+ of recent commits
- Frequent merge conflicts
- Changes span unrelated features

**Cognitive Load:**
- Requires 15+ minutes to explain to a new developer
- Contains 10+ public functions/methods with unrelated purposes
- Difficult to name without using "and", "manager", "handler", "utils"

---

## 3. Assessment Checklist

Before refactoring, complete this analysis:

### 3.1 Responsibility Mapping
- [ ] List all distinct responsibilities (business concepts)
- [ ] Identify dependencies between responsibilities
- [ ] Map external dependencies (libraries, frameworks, other modules)
- [ ] Document current test coverage per responsibility

### 3.2 Dependency Analysis
- [ ] List all incoming references (who uses this?)
- [ ] List all outgoing references (what does this use?)
- [ ] Identify circular dependencies
- [ ] Map shared state or global variables

### 3.3 Risk Assessment
- [ ] Is this code in active development? (merge conflict risk)
- [ ] What's the test coverage? (<80% = high risk)
- [ ] Are there known bugs? (document before starting)
- [ ] What's the deployment frequency? (plan extraction windows)

### 3.4 Success Criteria
- [ ] Define target file sizes (recommendation: <300 lines per file)
- [ ] Define cohesion goal (1-2 responsibilities per file)
- [ ] Identify measurable improvements (test time, build time, complexity)

---

## 4. Decomposition Strategy

### Phase 1: Preparation
1. **Freeze non-essential changes** to the god object
2. **Establish baseline metrics:**
   - Current line count
   - Current test coverage
   - Current build/test execution time
3. **Create tracking document** (`refactor-log.md` in spec folder)
4. **Enable version control checkpoints** (branch or tags)

### Phase 2: Responsibility Identification
1. **Group code by responsibility:**
   - Use comments/annotations to mark boundaries
   - Look for natural clusters (data structures + operations)
   - Identify infrastructure vs. business logic vs. orchestration

2. **Name each responsibility:**
   - If you can't name it clearly, it's not well-defined
   - Avoid vague names: "Manager", "Handler", "Utils", "Helper"
   - Use domain language: "UserAuthentication", "OrderValidation", "PriceCalculator"

3. **Draw dependency graph:**
   - Use mermaid, PlantUML, or simple text arrows
   - Identify leaves (no dependencies) vs. roots (many dependencies)

### Phase 3: Extraction Planning
1. **Sort responsibilities by extraction order** (see Section 5)
2. **For each responsibility, document:**
   - Target file path/module name
   - Required dependencies to move
   - Tests to relocate
   - Breaking changes (if any)

3. **Plan verification steps** (see Section 6)

---

## 5. Extraction Order

**Rule: Extract dependencies first, dependents last.**

### Recommended Sequence

1. **Leaf nodes** (no internal dependencies):
   - Pure functions
   - Data structures/types
   - Constants/configuration
   - Utility functions used by multiple responsibilities

2. **Domain logic** (business rules):
   - Validation logic
   - Calculation/transformation functions
   - Business rule enforcement

3. **Infrastructure adapters** (external integrations):
   - API clients
   - Database access
   - File system operations
   - Third-party library wrappers

4. **Orchestration/coordination** (high-level flow):
   - Workflow controllers
   - Service composition
   - Request/response handling

### Anti-patterns (Don't Do This)

- ❌ Extracting dependents before dependencies (creates circular imports)
- ❌ Moving 5+ responsibilities in one commit
- ❌ Extracting without updating tests
- ❌ Creating new god objects (moving chaos to a new location)

---

## 6. Verification Gates

**After EACH extraction, verify ALL of the following:**

### Gate 1: Compilation/Syntax
- [ ] Code compiles/parses without errors
- [ ] No new warnings introduced
- [ ] Import/module resolution succeeds

### Gate 2: Tests
- [ ] All existing tests pass
- [ ] Test coverage maintained or improved
- [ ] New tests added for extracted component (if needed)

### Gate 3: Integration
- [ ] Application runs without runtime errors
- [ ] Smoke tests pass (critical user paths)
- [ ] No degradation in startup/execution time

### Gate 4: Code Quality
- [ ] Linting passes
- [ ] Static analysis passes (type checking, etc.)
- [ ] Cyclomatic complexity reduced (measurable)

### Gate 5: Documentation
- [ ] Update architecture diagrams
- [ ] Update import/module documentation
- [ ] Update refactor-log.md with extraction details

**Rollback Trigger:** If ANY gate fails after 30 minutes of debugging, rollback the extraction and analyze root cause.

---

## 7. Extraction Workflow (One at a Time)

### Single Extraction Template

For EACH responsibility to extract:

#### Step 1: Create Target File
- Create new file with clear name
- Add file header/module documentation
- Set up imports/dependencies

#### Step 2: Copy Code
- Copy (don't cut) responsibility code to new file
- Include all related functions/methods/types
- Do NOT delete from original yet

#### Step 3: Update Tests
- Move related tests to new test file
- Update imports in test files
- Run tests against NEW file

#### Step 4: Update Original File
- Replace original code with import/delegation
- Remove duplicated code
- Update internal references

#### Step 5: Verify All Gates
- Run full verification (Section 6)
- Commit ONLY if all gates pass
- Update refactor-log.md

#### Step 6: Commit
- Use atomic commits (one extraction = one commit)
- Commit message format: `refactor: extract [Responsibility] from [GodObject]`
- Include metrics in commit message (lines moved, new file size)

**Repeat for next responsibility.**

---

## 8. Rollback Strategy

### When to Rollback
- Verification gate failure after 30 minutes
- Unexpected breaking changes discovered
- Performance degradation >10%
- Team consensus that approach is wrong

### How to Rollback
1. **Revert last commit** (if using atomic commits)
2. **Document reason** in refactor-log.md
3. **Analyze root cause:**
   - Missed dependency?
   - Incorrect responsibility boundary?
   - Tooling issue?
4. **Adjust plan** before retrying
5. **Consider alternative extraction order**

### Preventing Rollback
- Smaller extractions (100-200 lines at a time)
- Thorough dependency analysis upfront
- Pair programming/review before commit
- Feature flags for runtime behavior changes

---

## 9. Metrics & Success Indicators

### Before/After Comparison

Track these metrics:

| Metric | Before | After | Target |
|--------|--------|-------|--------|
| Lines per file | 1000+ | <300 | <300 |
| Responsibilities per file | 5+ | 1-2 | 1-2 |
| Test execution time | X sec | Y sec | ≤X sec |
| Cyclomatic complexity | High | Medium/Low | <10 per function |
| Time to onboard new dev | Hours | Minutes | <30 min |

### Qualitative Indicators
- Fewer merge conflicts in affected files
- Faster feature development in extracted areas
- Easier testing (unit tests vs. integration tests)
- Clearer naming and module boundaries

---

## 10. Language-Specific Investigation

This is a **generic pattern**. For language-specific guidance:

### Create Language-Specific Steering

If working in a specific language, create:
```
.ai/control-sack/grains/architecture-god-object-refactoring-[language].md
```

**Include:**
- Language-specific module/package patterns
- Dependency injection patterns
- Testing framework integration
- Build system considerations
- Common pitfalls (e.g., circular imports in Python, module resolution in TypeScript)

**Languages commonly needing specific guidance:**
- Rust: Module system, trait objects, ownership implications
- TypeScript: Barrel exports, circular dependencies, type imports
- Python: Circular imports, `__init__.py` patterns
- Go: Package structure, internal packages
- Java: Package structure, dependency injection frameworks

### When to Create Language-Specific Version
- Working on 2+ god object refactors in same language
- Language has unique constraints (ownership, module system)
- Team standardization required

---

## 11. Related Steering Documents

Search for:
- `.ai/control-sack/grains/architecture-module-boundaries-*.md` (module design)
- `.ai/control-sack/grains/quality-refactoring-*.md` (refactoring patterns)
- `.ai/control-sack/grains/testing-*-steering.md` (test migration strategies)

Search in:
- `learning/best-practices/architecture/` (separation of concerns, DDD)
- `learning/templates/application/` (module structure templates)

---

## 12. Quick Reference

**TL;DR for every god object refactor:**

1. ✅ Assess: Is it really a god object? (Section 2)
2. ✅ Map: What are the responsibilities? (Section 3)
3. ✅ Plan: Dependency-first extraction order (Section 5)
4. ✅ Extract: ONE responsibility at a time (Section 7)
5. ✅ Verify: ALL gates after each extraction (Section 6)
6. ✅ Commit: Atomic commits with metrics
7. ✅ Repeat: Until target achieved (Section 9)

**Red flags to STOP:**
- 🚫 Multiple verification gate failures
- 🚫 Increasing complexity instead of decreasing
- 🚫 Team confusion about new structure
- 🚫 Performance regression >10%

**When in doubt:**
- Smaller extractions are safer
- Dependency analysis prevents circular imports
- Tests are your safety net
- Rollback is not failure—it's learning

---

**Version:** 1.0  
**Last Updated:** 2025-12-25  
**Maintainer:** Rice (Autonomous Executor)