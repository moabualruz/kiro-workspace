# Faithful Translation Steering

## Purpose

Defines expectations for migrating features from source projects (OpenCode, Helix, etc.) to target projects (RiceCoder, etc.). Ensures no feature is lost, no logic is skipped, and the translation is verifiable.

---

## Core Principles

### Principle 1: ADD NOT SUBTRACT (NON-NEGOTIABLE)

**We ALWAYS add features, NEVER remove them.**

- If OpenCode has a feature → RiceCoder MUST have it
- If Helix has a better pattern → RiceCoder MUST ALSO incorporate it (don't replace, ADD)
- If RiceCoder has something unique → KEEP IT and add OpenCode/Helix features
- If sources have DIFFERENT flows → Support BOTH flows (configuration or runtime detection)
- **Result**: Target = Source A features + Source B features + Target's existing features

**Examples:**
- OpenCode uses flow A, Helix uses flow B → Support BOTH A and B
- OpenCode has 3 parameters, Helix has 5 → Support ALL 5+ any RiceCoder extras
- OpenCode returns format X, Helix returns format Y → Support BOTH formats (or superset)

### Principle 2: FAITHFUL TRANSLATION

**FAITHFUL TRANSLATION = Read source code → Understand every line → Implement equivalent or better in target**

NOT: Skim → Assume → Mark done

---

## Mandatory Steps Per Task

Every migration task MUST include these steps IN ORDER:

### Step 1: Read Source Code
- [ ] Read the ENTIRE source file(s) from origin project
- [ ] Document every function, every parameter, every edge case
- [ ] Note all error handling paths
- [ ] Note all configuration options

### Step 2: Read Reference Code (if applicable)
- [ ] Read reference implementation (e.g., Helix patterns)
- [ ] Note patterns that are BETTER than source
- [ ] Note patterns we should ALSO support

### Step 3: Read Target Code
- [ ] Read the ENTIRE target implementation
- [ ] Compare function-by-function with source
- [ ] Compare parameter-by-parameter
- [ ] Compare error handling paths

### Step 4: Document Gaps
- [ ] List EVERY missing feature as a subtask
- [ ] List EVERY missing parameter as a subtask
- [ ] List EVERY missing error case as a subtask
- [ ] List EVERY better pattern from reference as a subtask

### Step 5: Implement Gaps
- [ ] Implement each gap subtask
- [ ] Test each implementation
- [ ] Verify parity with source

### Step 6: Verify Translation
- [ ] Run target tests
- [ ] Compare output format with source
- [ ] Verify all parameters work
- [ ] Verify all error cases handled

---

## What "Faithful" Means

| Aspect | Requirement |
|--------|-------------|
| **Parameters** | ALL source parameters must exist in target (same names or documented aliases) |
| **Defaults** | ALL default values must match source |
| **Behavior** | ALL behaviors must match source (or be documented as intentionally different + better) |
| **Errors** | ALL error cases must be handled |
| **Output** | Output format must be compatible (or documented transformation exists) |

---

## What "Or Better" Means (ADD NOT SUBTRACT)

If target has BETTER implementation:
1. Document WHY it's better
2. **Ensure source behavior is STILL supported** (this is non-negotiable)
3. Better = additional capability, not replacement
4. If sources differ → support ALL variations

**Example 1 - Adding parameters:**
- Source: `timeout: number` (single timeout)
- Target: `timeout: number, timeout_kill: number` (graceful + hard timeout)
- ✅ CORRECT: Adds capability while still supporting original behavior

**Example 2 - Different flows:**
- OpenCode: Uses ripgrep directly
- Helix: Uses custom walker + ripgrep
- ✅ CORRECT: Support BOTH (config option or auto-detect)
- ❌ WRONG: Pick one and ignore the other

**Example 3 - Different output formats:**
- OpenCode: Returns `{path, line, content}`
- Helix: Returns `{file, row, text, context}`
- ✅ CORRECT: Return superset `{path/file, line/row, content/text, context}`
- ❌ WRONG: Pick one format and ignore the other

**Rule**: When in doubt, support MORE not less. Configuration > hard-coding.

---

## Task Template Addition

Every migration task in tasks.md MUST have:

```markdown
- [ ] N. Task Name
  - [ ] N.1 Read OpenCode source: `path/to/source.ts`
    - [ ] Document all functions
    - [ ] Document all parameters
    - [ ] Document all error handling
  - [ ] N.2 Read Helix reference (if applicable): `path/to/reference.rs`
    - [ ] Document better patterns
  - [ ] N.3 Read RiceCoder target: `path/to/target.rs`
    - [ ] Compare with source
  - [ ] N.4 Document gaps (add subtasks here)
  - [ ] N.5 Implement gaps
  - [ ] N.6 Verify translation
    - [ ] All parameters work
    - [ ] All errors handled
    - [ ] Output format matches
```

---

## Anti-Patterns (BLOCKING)

| Anti-Pattern | Why It's Wrong |
|--------------|----------------|
| "Verified" without reading code | No verification happened |
| "PASS" without comparison | No comparison happened |
| Skipping parameters | Lost functionality |
| Skipping error handling | Broken edge cases |
| Marking done before implementation | Lying about progress |
| Assuming parity without checking | Features get lost |

---

## When to Use This Grain

Load this grain when:
- Migrating features from one project to another
- Porting functionality between languages
- Implementing "compatible" interfaces
- Any task that says "match X behavior"

---

## Verification Checklist

Before marking ANY migration task complete:

- [ ] I READ the source code (not skimmed)
- [ ] I READ the target code (not assumed)
- [ ] I COMPARED function-by-function
- [ ] I DOCUMENTED all gaps as subtasks
- [ ] I IMPLEMENTED all gap subtasks
- [ ] I TESTED the implementation
- [ ] I VERIFIED output format compatibility
- [ ] ALL subtasks are marked [x]

**If ANY checkbox is unchecked → task is NOT complete**
