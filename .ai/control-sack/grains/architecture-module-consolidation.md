# Module/Package Consolidation Steering

<!-- STEERING METADATA -->
**Category:** Architecture  
**Scope:** Language-Agnostic  
**Status:** Active  
**Last Updated:** 2025-12-25  
**Authority Chain:** grains → learning/knowledge-base/architecture/

---

## 1. Purpose

**When to Apply:**
- Experiencing friction with too many small packages
- Difficulty navigating codebase due to fragmentation
- Circular dependency issues
- Packages always released together
- Major refactor or architecture review
- New team members struggle to locate code

**Not Applicable:**
- Single-module projects
- Packages with clear, stable boundaries
- Well-structured monorepos without coupling issues

---

## 2. Problem Statement

### Signs of Over-Fragmentation

| Symptom | Impact |
|---------|--------|
| **Nano-packages** | <100 LOC packages that provide minimal abstraction |
| **Lockstep releases** | 5+ packages always versioned together |
| **Import chains** | A → B → C → D for simple operations |
| **Circular deps** | Packages reference each other's internals |
| **Code duplication** | Same utilities copied across packages |
| **Cognitive overhead** | Developer must know 10+ package names to work on feature |

### Signs of Under-Fragmentation

| Symptom | Impact |
|---------|--------|
| **Mega-packages** | >10k LOC single package doing unrelated things |
| **Mixed lifecycles** | Stable APIs bundled with experimental features |
| **Forced coupling** | Changes to feature A trigger rebuilds of unrelated B, C, D |
| **Team conflicts** | Multiple teams editing same package constantly |
| **Reusability blocked** | Cannot depend on X without pulling in Y, Z |

---

## 3. Assessment Checklist

**Before making consolidation decisions, gather:**

```
□ Dependency graph visualization (all packages)
□ Package size metrics (LOC, file count)
□ Change frequency analysis (commits per package, last 6 months)
□ Release coupling data (packages released together ≥80% of time)
□ Team ownership mapping (Conway's Law assessment)
□ Import/usage patterns (who depends on what)
□ Build time impact (monolithic vs modular builds)
□ Public API surface area vs internal code ratio
```

**Key Questions:**
1. Do these packages share a lifecycle?
2. Would a user ever want one without the other?
3. Can these packages be versioned independently?
4. Do changes in A frequently require changes in B?
5. Is the split driven by technical cohesion or team structure?

---

## 4. Merge Criteria

**Merge packages when:**

### Primary Indicators (2+ required)

| Criterion | Threshold | Example |
|-----------|-----------|---------|
| **Shared lifecycle** | Released together ≥90% of time | `http-client` + `http-types` always bump together |
| **Tight coupling** | >50% of changes affect both | `auth-core` cannot change without `auth-utils` |
| **Small size** | Both <500 LOC | `config-parser` (200 LOC) + `config-schema` (150 LOC) |
| **Single responsibility** | Combined package still cohesive | `user-domain` merges `user-entity`, `user-repository` |
| **No external dependents** | Only used internally | `internal-helpers` split 5 ways for no reason |
| **Circular dependency** | Packages reference each other | A imports B, B imports A → merge into AB |

### Conway's Law Override
If packages are split only because Team A and Team B exist, but the code is cohesive:
- **Option 1:** Merge packages, one team owns
- **Option 2:** Shared ownership model
- **Option 3:** Keep split, accept overhead (document why)

---

## 5. Split Criteria

**Split packages when:**

### Primary Indicators (2+ required)

| Criterion | Threshold | Example |
|-----------|-----------|---------|
| **Multiple responsibilities** | Violates Single Responsibility Principle | `utils` package doing networking + parsing + logging |
| **Independent versioning** | Feature A stable (v2.0), Feature B experimental (v0.3) | `core-api` (stable) vs `experimental-features` (unstable) |
| **Selective dependencies** | Users want subset without transitive deps | `db-full` → split into `db-core` + `db-postgres` + `db-mysql` |
| **Large size** | >5k LOC with identifiable subdomains | `app` (12k LOC) → `app-domain`, `app-infra`, `app-api` |
| **Team boundaries** | Two teams with clear ownership | `billing` (Team A) vs `inventory` (Team B) |
| **Reusability blocked** | Code useful elsewhere but coupled to giant package | `validation-lib` buried in `web-framework` |

### Heuristics for Ideal Package Size

**General Guidelines (Language-Agnostic):**

| Size Category | LOC Range | File Count | Guideline |
|---------------|-----------|------------|-----------|
| **Nano** | <100 | 1-3 | Avoid unless pure type definitions or constants |
| **Small** | 100-1k | 3-15 | ✅ Ideal for focused utilities, single-purpose libs |
| **Medium** | 1k-5k | 15-50 | ✅ Typical feature package, domain module |
| **Large** | 5k-10k | 50-100 | ⚠️ Review for split opportunities |
| **Mega** | >10k | 100+ | 🚨 Strong candidate for splitting |

**Dependency Count Heuristics:**

| Metric | Healthy | Warning | Critical |
|--------|---------|---------|----------|
| **Direct dependencies** | <10 | 10-20 | >20 (review necessity) |
| **Dependents (internal)** | <20 | 20-50 | >50 (core package, split carefully) |
| **Transitive depth** | <5 levels | 5-8 levels | >8 (refactor chain) |

---

## 6. Consolidation Strategy

### Merge Process (Safe Steps)

```
Phase 1: Preparation
  1. Create feature branch for consolidation
  2. Document current dependency graph
  3. Identify all external consumers of both packages
  4. Run full test suite (baseline)

Phase 2: Code Migration
  5. Choose target package (usually the larger/more stable one)
  6. Move code from deprecated package to target
     - Preserve git history (use `git mv` or equivalent)
     - Maintain directory structure if sensible
  7. Update internal imports/references
  8. Add deprecation warnings to old package (interim period)

Phase 3: Dependency Updates
  9. Update all internal dependents to use merged package
 10. Publish merged package with new version
 11. Publish deprecated package as thin re-export wrapper (transition period)
     - Old package re-exports from new package
     - Logs deprecation warnings

Phase 4: Validation
 12. Run full test suite
 13. Build all dependent projects
 14. Verify no performance regression
 15. Update documentation, README, migration guides

Phase 5: Deprecation (after 1-2 release cycles)
 16. Remove deprecated package
 17. Archive or delete old package repository
 18. Update dependency graph documentation
```

### Split Process (Safe Steps)

```
Phase 1: Design
  1. Identify logical boundaries (use domain-driven design)
  2. Draw new module boundaries on paper/diagram
  3. List what moves where (create manifest)
  4. Check for circular dependencies in plan (STOP if found)

Phase 2: Scaffolding
  5. Create new empty packages with metadata
  6. Set up build configurations
  7. Define public API contracts (interfaces/types)

Phase 3: Code Migration
  8. Move code to new packages (preserve git history)
  9. Start with leaf nodes (least dependencies)
 10. Update imports incrementally
 11. Make original package re-export from new ones (compatibility layer)

Phase 4: Dependency Flip
 12. Original package now depends on new packages (inverted)
 13. External consumers still import from original (no breaking change yet)
 14. Add deprecation warnings to old imports

Phase 5: Transition Period
 15. Publish all packages together for N releases (N=2-3)
 16. Provide migration guides
 17. Update documentation

Phase 6: Finalization
 18. Remove re-export layer from original package
 19. Mark original package as deprecated (or delete if fully replaced)
 20. Update all examples, docs, tutorials
```

---

## 7. Dependency Graph Validation

**After any consolidation, verify:**

### Automated Checks

```bash
# Language-agnostic commands (adjust per ecosystem):

# 1. Generate dependency graph
[cargo tree / npm ls / go mod graph / pip show]

# 2. Detect circular dependencies
[madge --circular / dpdm --circular / custom script]

# 3. Check for orphaned packages
[grep unused in lockfile]

# 4. Validate layered architecture
[dependency-cruiser / arch-unit / custom linter]
```

### Manual Review Checklist

```
□ No circular dependencies (A→B→A)
□ Clear direction of dependency flow (e.g., app→domain→infra)
□ Public packages don't depend on internal packages
□ Stable packages don't depend on experimental packages
□ Shared/common package is truly shared (not dumping ground)
□ Test packages can depend on main code (not vice versa)
```

### Dependency Principles

| Rule | Correct | Incorrect |
|------|---------|-----------|
| **Acyclic** | A→B→C | A→B→A |
| **Layered** | UI→Domain→DB | DB→UI |
| **Stable Dependencies** | Unstable→Stable | Stable→Unstable |
| **No God Package** | Focused `utils-math` | Monolithic `utils` |

---

## 8. Rollback Strategy

**If consolidation causes issues:**

### Merge Rollback (Undo Merge)

```
1. Revert merge commit in version control
2. Re-publish deprecated package as standalone
3. Update dependents to use old package again
4. Document reason for rollback (learn from it)
5. Plan alternative consolidation approach
```

### Split Rollback (Undo Split)

```
1. Mark new packages as deprecated immediately
2. Restore re-export layer in original package
3. Update dependents to import from original again
4. Archive new package repositories (keep for reference)
5. Analyze what went wrong (circular deps? Wrong boundaries?)
```

### Prevention via Feature Flags

**For high-risk consolidations:**

```
- Publish both old and new structures simultaneously
- Use feature flags in consuming code
- Gradual rollout (5% → 25% → 50% → 100%)
- Monitor error rates, build times, performance
- Full rollback capability at each stage
```

---

## 9. Conway's Law Considerations

**Team Structure Affects Module Structure**

### Principle
> "Organizations design systems that mirror their communication structure."  
> — Melvin Conway

### Implications for Consolidation

| Scenario | Recommendation |
|----------|----------------|
| **Two teams, tightly coupled code** | Merge packages → consider merging teams or shared ownership |
| **One team, fragmented packages** | Merge packages → reduce coordination overhead |
| **Shared package, multiple editors** | Keep split → clear ownership boundaries |
| **Monolithic package, one team** | Keep merged → avoid premature optimization |

### Anti-Patterns to Avoid

| Anti-Pattern | Problem | Solution |
|--------------|---------|----------|
| **Org chart modules** | Packages split by team, not by domain | Reorganize by business capability |
| **Political boundaries** | Keeping bad split to avoid team conflict | Address team structure, not code |
| **Premature splitting** | Splitting before understanding domain | Keep together until boundaries emerge |

---

## 10. Language-Specific Investigation

**This document is generic. For language-specific guidance, create:**

```
.ai/control-sack/grains/architecture-module-consolidation-[language].md
```

**Required language-specific sections:**

1. **Tooling:** Dependency analysis tools for the language
2. **Build System:** How consolidation affects builds (Cargo, npm, Go modules, Maven)
3. **Versioning:** Semantic versioning conventions
4. **Publishing:** Package registry considerations
5. **Migration Examples:** Real code examples of merge/split
6. **Performance:** Impact on compile time, bundle size, tree-shaking
7. **Best Practices:** Community standards for package size, naming

**Languages to prioritize:**
- Rust (`cargo`, crates)
- JavaScript/TypeScript (`npm`, packages)
- Go (modules)
- Python (`pip`, packages)
- Java/Kotlin (`maven`, `gradle`, modules)

**Cross-reference to:**
- `learning/best-practices/architecture/modular-architecture.md`
- `learning/knowledge-base/architecture/dependency-management.md`

---

## 11. References

**Internal Learning Resources:**
- `learning/knowledge-base/architecture/modular-architecture.md`
- `learning/knowledge-base/architecture/dependency-inversion.md`
- `learning/best-practices/architecture/package-design.md`

**External Resources:**
- Conway's Law: http://www.melconway.com/Home/Conways_Law.html
- "Domain-Driven Design" by Eric Evans (bounded contexts)
- "Fundamentals of Software Architecture" by Richards & Ford

**Tools (Language-Agnostic Concepts):**
- Dependency graph visualizers
- Circular dependency detectors
- Static analysis tools for architecture rules

---

## 12. Checklist Summary

**Before Consolidation:**
```
□ Assessed current module boundaries with metrics
□ Identified specific problems (over/under-fragmentation)
□ Analyzed dependency graph
□ Consulted team ownership structure
□ Documented current state
```

**During Consolidation:**
```
□ Followed safe migration process (merge or split)
□ Preserved git history where possible
□ Maintained backward compatibility layer
□ Ran full test suite at each step
□ Updated documentation
```

**After Consolidation:**
```
□ Validated no circular dependencies
□ Verified layered architecture rules
□ Monitored build times and performance
□ Collected team feedback
□ Documented lessons learned
□ Updated dependency graph documentation
```

---

**End of Steering Document**
