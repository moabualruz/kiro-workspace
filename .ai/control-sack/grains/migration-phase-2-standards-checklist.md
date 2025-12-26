---
inclusion: fileMatch
fileMatchPattern: ['**/migration/**', '**/port/**']
---

# Phase 2: Target Standards Specification Checklist

**Category:** Migration / Checklist
**Phase:** 2 - Target Standards Specification (TSS)
**Gate:** TSS complete, enforceable, and validated with examples

---

## Prerequisites
- [ ] Phase 1 complete (RS runs, tests pass)
- [ ] Target language/framework selected
- [ ] Target project conventions documented

---

## Task Checklist

### 2.1 Structural Standards
- [ ] Module organization rules defined
- [ ] Directory structure specified
- [ ] File naming conventions specified
- [ ] Import/export patterns specified
- [ ] Dependency injection patterns specified

### 2.2 Behavioral Standards
- [ ] Error handling patterns defined
- [ ] Logging patterns defined
- [ ] Async/await patterns defined (if applicable)
- [ ] State management patterns defined
- [ ] Resource cleanup patterns defined

### 2.3 Code Standards
- [ ] Naming conventions specified
  - [ ] Functions/methods
  - [ ] Variables
  - [ ] Types/interfaces
  - [ ] Constants
- [ ] Type safety rules specified
- [ ] Documentation requirements specified
- [ ] Testing requirements specified
- [ ] Performance requirements specified

### 2.4 Quality Standards
- [ ] Linting rules configured
- [ ] Formatting rules configured
- [ ] Code review criteria defined
- [ ] Test coverage requirements defined
- [ ] Build warning policy defined (zero warnings)

### 2.5 Examples Created
- [ ] Example: Simple function (before/after)
- [ ] Example: Complex module (before/after)
- [ ] Example: Error handling (before/after)
- [ ] Example: Async operation (before/after)
- [ ] Example: Dependency injection (before/after)

### 2.6 TSS Documentation
- [ ] Updated: context/05_target_standards.md
  - [ ] All structural standards listed
  - [ ] All behavioral standards listed
  - [ ] All code standards listed
  - [ ] Examples included
  - [ ] Standards are SPECIFIC (not vague)
  - [ ] Standards are ENFORCEABLE (measurable)

### 2.7 Validation
- [ ] Each standard has pass/fail criteria
- [ ] Each standard has enforcement mechanism
- [ ] Examples validate against standards
- [ ] No conflicting standards

---

## Exit Criteria

| Criterion | Status |
|-----------|--------|
| 05_target_standards.md complete | [ ] |
| All standard categories defined | [ ] |
| Examples for all patterns exist | [ ] |
| Standards are specific | [ ] |
| Standards are enforceable | [ ] |
| No vague requirements | [ ] |

---

## AI Agent Rules (Phase 2)

**MAY:**
- Edit context/05_target_standards.md
- Create example files
- Research target language best practices
- Read target project conventions

**MAY NOT:**
- Edit RS code
- Create CL code
- Create TS implementation code
- Apply standards to RS

---

## Standard Quality Checks

Each standard MUST be:

| Quality | Good Example | Bad Example |
|---------|--------------|-------------|
| **Specific** | "Use `Result<T, E>` for fallible operations" | "Handle errors properly" |
| **Enforceable** | "Max function length: 50 lines" | "Keep functions small" |
| **Measurable** | "100% public APIs documented" | "Add good documentation" |
| **Actionable** | "Use `tracing::error!` for errors" | "Log errors" |

---

## Anti-Patterns (BLOCKING)

| Anti-Pattern | Why It's Wrong |
|--------------|----------------|
| Vague standards | Cannot enforce |
| Unenforced standards | Will be ignored |
| No examples | Ambiguous interpretation |
| Conflicting standards | Impossible to satisfy |
| Standards change RS | RS must stay faithful |

---

## Next Phase Trigger

Proceed to Phase 3 when:
- [ ] ALL exit criteria checked
- [ ] Human review of standards (recommended)
- [ ] Examples validate successfully
