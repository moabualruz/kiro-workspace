# Package Consolidation Patterns

## Overview

Package consolidation is the strategic process of organizing code into modules with optimal boundaries. This document provides criteria for when to merge, split, or maintain separate packages based on coupling, cohesion, and organizational structure.

**Core Principle:** *Optimize for change, not for current organization.*

---

## 1. Package Boundaries - What Makes a Good Boundary

A well-defined package boundary exhibits:

### Strong Cohesion
- All code serves a **single, well-defined purpose**
- Components within the package naturally belong together
- Changes to one component often affect others in the same package
- Low internal complexity relative to interface simplicity

### Loose Coupling
- **Minimal dependencies** on other packages
- Clean, stable API surface
- Changes within the package don't cascade to dependents
- No circular dependencies

### Clear Ownership
- **Single team** or domain responsible for the package
- Well-defined stakeholders for changes
- Clear versioning and release authority

### Stable Interface
- Public API changes infrequently
- Semantic versioning can be applied meaningfully
- Breaking changes are rare and planned

---

## 2. Signs of Over-Fragmentation

### Too Many Tiny Packages (<100 lines)
**Symptoms:**
- Packages with 1-3 files totaling <100 LOC
- More boilerplate (package.json, build config) than actual code
- Difficult to navigate codebase (too many directories)

**Impact:**
- High maintenance overhead per line of code
- Dependency hell (version conflicts across micro-packages)
- Build complexity outweighs benefits

**Example:**
```
packages/
  utils-string/         (50 lines)
  utils-array/          (40 lines)
  utils-object/         (60 lines)
  utils-date/           (70 lines)
```
**Better:** Consolidate into `packages/utils/` (~220 lines with clear internal modules)

---

### Excessive Cross-Package Dependencies
**Symptoms:**
- Package A imports 8+ symbols from Package B
- Circular dependency temptations (workarounds via shared types)
- "God package" everyone depends on

**Impact:**
- Cannot version packages independently
- Changes ripple across multiple packages
- False sense of modularity

**Heuristic:** If Package A uses >30% of Package B's exports, consider merging.

---

### Packages That Always Change Together
**Symptoms:**
- 90%+ of commits touch multiple packages simultaneously
- PRs routinely span 3+ packages for a single feature
- Release notes say "Updated packages X, Y, Z together"

**Impact:**
- Versioning overhead without benefit
- Forced lockstep releases
- Cognitive load tracking related changes

**Solution:** Merge into single package with internal module structure.

---

### Artificial Boundaries
**Symptoms:**
- Boundaries based on file type (models/, controllers/, services/)
- "Left-pad syndrome" (utility extracted prematurely)
- Organizational politics, not technical necessity

**Impact:**
- Breaks feature cohesion (feature code spread across packages)
- Hard to reason about feature completeness
- Premature abstraction

**Principle:** Boundaries should reflect **domain concepts**, not code patterns.

---

## 3. Signs of Under-Fragmentation

### Packages with Multiple Unrelated Responsibilities
**Symptoms:**
- Package handles authentication, logging, and HTTP utils
- Multiple bounded contexts in one package
- Team says "it's the junk drawer package"

**Impact:**
- Unclear ownership
- Unrelated changes trigger unnecessary rebuilds
- Impossible to version meaningfully

**Example:**
```
packages/common/
  auth.ts          (authentication logic)
  logger.ts        (logging framework)
  http.ts          (HTTP client)
  validation.ts    (input validation)
```
**Better:** Split into `auth`, `observability`, `http-client`, `validation`

---

### Packages Over 10,000 Lines
**Symptoms:**
- Single package exceeds 10K LOC
- Build times >30 seconds
- New contributors get lost

**Impact:**
- Hard to understand scope
- Merge conflicts frequent
- Test suite takes minutes

**Guideline:** Consider splitting if package exceeds 10K LOC *and* has identifiable sub-domains.

---

### Version Conflicts Within Package
**Symptoms:**
- Module A needs dependency X@1.0, Module B needs X@2.0
- Internal APIs evolve at different rates
- Multiple CHANGELOG sections for unrelated features

**Impact:**
- Cannot upgrade dependencies cleanly
- Breaking changes affect unrelated code
- Semantic versioning becomes meaningless

**Solution:** Split into packages with independent version lifecycles.

---

## 4. Merge Criteria (When to Combine)

### Shared Lifecycle (Always Deploy Together)
- **Test:** Have these packages *ever* been deployed separately?
- **If never:** Strong merge candidate
- **If rarely:** Consider merge if other criteria met

### Tight Coupling (High Import Count)
**Quantitative Thresholds:**
- Package A imports >20 symbols from Package B
- >50% of Package A's files import from Package B
- Dependency graph shows bidirectional dependencies (after refactor)

**Action:** Merge and use internal modules for organization.

### Small Size (Both Under Threshold)
**Rule:** If both packages <500 LOC *and* serve related purposes, merge.

**Example:**
```
packages/
  date-formatter/   (300 LOC)
  date-parser/      (400 LOC)
```
**Better:** `packages/date-utils/` with `formatter.ts` and `parser.ts`

### Same Team Ownership
**Conway's Law Application:**
- If one team owns both packages
- Team velocity increases with consolidation
- Communication overhead decreases

**Caveat:** Don't merge if packages serve different domains (even if same team).

---

## 5. Split Criteria (When to Separate)

### Independent Versioning Needs
**Scenario:** 
- Package A (stable, v3.x, breaking changes yearly)
- Module B (experimental, v0.x, breaking changes monthly)

**Action:** Split B into separate package with independent semver.

### Different Deployment Schedules
**Example:**
- **Core library:** Released quarterly, high stability
- **Experimental features:** Released weekly, opt-in

**Solution:** Split to avoid forcing consumers to upgrade unnecessarily.

### Multiple Bounded Contexts
**Domain-Driven Design Trigger:**
- Package contains code for "User Management" *and* "Billing"
- Separate ubiquitous languages
- Different business stakeholders

**Action:** Split along bounded context lines.

### Different Team Ownership
**Organizational Reality:**
- Team A owns authentication
- Team B owns authorization
- Currently in same package → friction over releases

**Solution:** Split to enable autonomous teams.

---

## 6. Consolidation Process

### Step A: Map Dependency Graph
**Tools:**
- `madge --circular --extensions ts ./packages` (detect cycles)
- `nx graph` (visualize Nx workspaces)
- `depcheck` (find unused dependencies)

**Output:** 
- Visual dependency graph
- List of circular dependencies (must fix before consolidating)
- Import frequency matrix (Package A → B import count)

---

### Step B: Identify Merge/Split Candidates

**Merge Candidates Scoring:**
```
Score = (Coupling × 2) + (Joint Commits × 3) + (Size Penalty × 1)

Coupling: Import count A↔B (0-10 scale)
Joint Commits: % of commits touching both (0-10 scale)
Size Penalty: 10 if both <500 LOC, 0 otherwise

Threshold: Score >20 → Consider merge
```

**Split Candidates Scoring:**
```
Score = (Unrelated Changes × 3) + (Version Conflicts × 5) + (Team Boundaries × 2)

Unrelated Changes: % of commits touching unrelated code (0-10)
Version Conflicts: Count of dep version mismatches (0-10)
Team Boundaries: Different teams = 10, same = 0

Threshold: Score >15 → Consider split
```

---

### Step C: Plan Migration Path

**For Merging:**
1. Create target package structure
2. Move code incrementally (one module at a time)
3. Update imports via codemod:
   ```bash
   jscodeshift -t transform.js --oldPkg=@org/pkgA --newPkg=@org/merged
   ```
4. Deprecate old packages (mark as deprecated in package.json)
5. Run full test suite after each module migration

**For Splitting:**
1. Identify split boundary (single responsibility per new package)
2. Extract module to new package (copy, don't move yet)
3. Update dependencies in new package
4. Deprecate old exports, add re-exports pointing to new package
5. After 1-2 release cycles, remove deprecated code

---

### Step D: Execute Incrementally

**Anti-Pattern:** "Big bang" consolidation (breaks everything, hard to revert)

**Best Practice:** Incremental migration with feature flags
```typescript
// Phase 1: New package exists, old imports still work
import { foo } from '@org/old-package'; // Deprecated but functional

// Phase 2: Re-exports with warnings
// old-package/index.ts
export { foo } from '@org/new-package';
console.warn('[DEPRECATED] Import from @org/new-package instead');

// Phase 3: Remove old package (after migration period)
```

**Timeline:** 1 release cycle per phase (minimum 3 releases for clean migration)

---

### Step E: Verify No Circular Dependencies

**Pre-Consolidation Check:**
```bash
madge --circular --extensions ts,tsx ./packages
```

**Post-Consolidation Check:**
```bash
# Should return empty
madge --circular --extensions ts,tsx ./packages/merged-package
```

**If Circulars Found:**
1. Identify cycle nodes
2. Extract shared types to separate package (if domain-agnostic)
3. Use dependency inversion (interfaces in dependent package)
4. Re-run check

---

### Step F: Update Documentation

**Required Updates:**
- [ ] README.md (new package structure)
- [ ] CHANGELOG.md (migration notes)
- [ ] Architecture diagrams (dependency graph)
- [ ] Upgrade guide (for consumers)
- [ ] CODEOWNERS (GitHub) or equivalent

**Example Migration Guide:**
```markdown
## Migration from @org/old-pkgA and @org/old-pkgB to @org/merged

**Before:**
\`\`\`typescript
import { foo } from '@org/old-pkgA';
import { bar } from '@org/old-pkgB';
\`\`\`

**After:**
\`\`\`typescript
import { foo, bar } from '@org/merged';
\`\`\`

**Codemod Available:**
\`\`\`bash
npx @org/codemod migrate-to-merged ./src
\`\`\`
```

---

## 7. Heuristics

### Ideal Package Size: 1,000-5,000 Lines
**Rationale:**
- Small enough to understand in <1 day
- Large enough to justify package overhead
- Aligns with cognitive load research (7±2 chunks)

**Exceptions:**
- Framework/library core: Can exceed 10K LOC if well-structured
- Shared types: Can be <100 LOC if stable

---

### Ideal Dependency Count: ≤10 Direct Dependencies
**Rationale:**
- Each dependency = potential breaking change source
- >10 deps suggests package doing too much
- Easier security audits with fewer deps

**How to Reduce:**
- Inline small utilities (if <50 LOC and no security implications)
- Use peer dependencies for shared frameworks
- Extract unrelated functionality to separate package

---

### Cohesion > Convenience
**Principle:** Don't merge packages just because they're used together.

**Example:**
```
packages/
  logging/      (used by all packages)
  http-client/  (used by all packages)
```
**Don't merge** into `common-utils` — they serve different purposes.

**Do merge:**
```
packages/
  logging-core/       (500 LOC)
  logging-formatters/ (300 LOC)
  logging-transports/ (400 LOC)
```
**Into:** `packages/logging/` (1200 LOC, single cohesive purpose)

---

### Package Fan-Out Metric
**Definition:** Number of packages that depend on this package

**Guideline:**
- Fan-out <5: Normal package
- Fan-out 5-10: Review API stability (many dependents)
- Fan-out >10: **Danger zone** — any breaking change affects many packages

**Action for High Fan-Out:**
- Freeze API (only additive changes)
- Version conservatively (major bumps rare)
- Consider splitting if serving multiple purposes

---

## 8. Conway's Law: Team Structure Affects Optimal Package Structure

### The Law
> "Organizations which design systems are constrained to produce designs which are copies of the communication structures of these organizations."  
> — Melvin Conway

### Application to Package Boundaries

**Scenario 1: Single Team, Multiple Packages**
- **Risk:** Over-fragmentation (team can coordinate changes easily)
- **Guideline:** Prefer fewer, larger packages (team owns entire domain)

**Scenario 2: Multiple Teams, Single Package**
- **Risk:** Merge conflicts, unclear ownership, slow releases
- **Guideline:** Split package along team boundaries

**Scenario 3: Platform Team + Feature Teams**
- **Platform Package:** Stable, versioned conservatively, low release frequency
- **Feature Packages:** Depend on platform, version independently, high release frequency
- **Guideline:** Clear platform/feature split in package structure

---

### Inverse Conway Maneuver
**Strategy:** Reorganize packages to encourage desired team structure

**Example:**
- **Current:** Monolithic package, siloed teams
- **Desired:** Cross-functional teams owning features
- **Action:** Split package by feature (user-management, billing, analytics)
- **Result:** Teams naturally organize around packages

---

### Communication Overhead Formula
```
Overhead = n(n-1)/2

Where n = number of teams touching a package
```

**Examples:**
- 1 team: 0 overhead
- 2 teams: 1 communication link
- 3 teams: 3 communication links
- 4 teams: 6 communication links (unsustainable)

**Guideline:** If >3 teams touch a package regularly, split or clarify ownership.

---

## Decision Matrix

| Criteria | Merge | Split | Maintain |
|----------|-------|-------|----------|
| **Size** | Both <500 LOC | >10K LOC with sub-domains | 1K-5K LOC |
| **Coupling** | >20 imports between | <5 imports between | 5-20 imports |
| **Joint Commits** | >80% | <10% | 10-80% |
| **Team Ownership** | Same team | Different teams | Same team, clear modules |
| **Versioning** | Lockstep versions | Independent versions | Related versions |
| **Domain** | Same bounded context | Different contexts | Single context |
| **Dependencies** | Shared deps | Conflicting deps | Compatible deps |

---

## Anti-Patterns to Avoid

### 1. Premature Extraction
**Mistake:** Extracting code to separate package before it's stable  
**Rule:** Wait for 3+ uses before extracting (Rule of Three)

### 2. "Utils" Package
**Mistake:** Catch-all package for unrelated utilities  
**Solution:** Create domain-specific utils (e.g., `date-utils`, `string-utils`) or inline small helpers

### 3. Circular Dependencies
**Mistake:** Package A depends on B, B depends on A  
**Solution:** Extract shared code to third package C, or use dependency inversion

### 4. Over-Engineering
**Mistake:** Creating 50 packages for 5K LOC codebase  
**Solution:** Start with monorepo/monolith, split when pain is clear

### 5. Ignoring Conway's Law
**Mistake:** Package structure fights team structure  
**Solution:** Align packages with team boundaries or reorganize teams

---

## Tooling Recommendations

### Dependency Analysis
- **madge**: Circular dependency detection
- **dependency-cruiser**: Advanced dependency rules
- **nx graph**: Visualize workspace dependencies

### Migration Automation
- **jscodeshift**: Codemod framework for automated refactoring
- **ts-morph**: TypeScript AST manipulation
- **eslint-plugin-import**: Enforce import rules during migration

### Metrics
- **cloc**: Lines of code counting
- **git-stats**: Commit frequency analysis
- **SonarQube**: Coupling metrics

---

## Case Study: Consolidating Fragmented Utils

### Before
```
packages/
  string-utils/     (80 LOC)
  array-utils/      (120 LOC)
  object-utils/     (150 LOC)
  number-utils/     (90 LOC)
  date-utils/       (200 LOC)
```
**Issues:**
- 5 packages, 640 total LOC
- Each package has package.json, tsconfig, tests (200 LOC overhead each)
- Import chaos: `import { capitalize } from '@org/string-utils'`
- Version hell: All must stay in sync (but don't)

### After
```
packages/
  utils/
    src/
      string.ts     (80 LOC)
      array.ts      (120 LOC)
      object.ts     (150 LOC)
      number.ts     (90 LOC)
      date.ts       (200 LOC)
    index.ts        (exports all)
```
**Benefits:**
- 1 package, 640 LOC code (same)
- 1 package.json, 1 tsconfig (80% less overhead)
- Tree-shakable: `import { capitalize } from '@org/utils/string'`
- Single version, easier to maintain

**Migration Path:**
1. Create `@org/utils` with re-exports from old packages
2. Add deprecation warnings to old packages
3. Codemod all imports after 1 release cycle
4. Remove old packages after 2 release cycles

---

## References

- Martin, Robert C. *Clean Architecture* (package cohesion principles)
- Conway, Melvin. "How Do Committees Invent?" (Conway's Law)
- Evans, Eric. *Domain-Driven Design* (bounded contexts)
- Nygard, Michael. *Release It!* (deployment boundaries)

---

## Summary Checklist

Before consolidating packages, verify:

- [ ] Mapped dependency graph (no surprises)
- [ ] Identified merge/split candidates using scoring model
- [ ] Considered team structure (Conway's Law)
- [ ] Planned incremental migration (no big bang)
- [ ] Prepared codemod/migration scripts
- [ ] Updated documentation and upgrade guides
- [ ] Verified no circular dependencies post-migration
- [ ] Measured impact (build time, test time, developer velocity)

**Golden Rule:** *Consolidate to reduce coordination overhead, split to enable independent evolution.*
