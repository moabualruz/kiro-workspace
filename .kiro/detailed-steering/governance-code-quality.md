# Code Quality & Design Enforcement Law

**Category:** Workspace Governance  
**Focus:** SRP, SOLID, testing, modularity enforcement  
**Version:** 1.0  
**Date:** 2025-12-23

---

## Law: Single Responsibility Principle (SRP)

Every module, function, struct must have ONE reason to change.

**Rules:**
- Each file: <1000 lines (split if larger)
- Each function: <50 lines (break down if larger)
- Each struct: Represents ONE concept
- Each module: ONE responsibility

**Violation:** God objects, multi-purpose modules, functions doing too much

→ REFACTOR immediately

---

## Law: SOLID Design Principles

Apply SOLID to all code:

**S (SRP):** Single Responsibility (above)

**O (Open/Closed):** Code open for extension, closed for modification
- Use traits, polymorphism, composition
- Don't modify existing code to add features

**L (Liskov Substitution):** Subtypes substitutable for base types
- No type-specific code paths
- Contracts must hold for all subtypes

**I (Interface Segregation):** Don't force unused interfaces
- Split large interfaces
- Clients depend only on methods they use

**D (Dependency Inversion):** Depend on abstractions, not concretions
- Use traits, not concrete types
- Inject dependencies

---

## Law: Error Handling

All errors must be:

- [ ] Explicitly typed (not generic)
- [ ] Type-discriminated (match on error type)
- [ ] Specific recovery suggested
- [ ] Logged with context
- [ ] No silent failures

Load: `quality-error-handling-steering.md` for details

---

## Law: Testing (Test-Driven Development)

Testing is MANDATORY. Do NOT:
- ❌ Skip tests
- ❌ Mark complete without 100% tests passing
- ❌ Use untested code in production

Do:
- ✅ Write tests first (TDD)
- ✅ 100% tests passing before marking complete
- ✅ 80%+ code coverage minimum
- ✅ Test happy path AND error cases

---

## Law: Code Readability

- [ ] Descriptive names (no abbreviations)
- [ ] Consistent formatting (use language formatter)
- [ ] Line length <100 characters
- [ ] Early returns (avoid deep nesting)
- [ ] No magic numbers (use named constants)
- [ ] Clear imports (no wildcards)

---

## Law: Modularity

- [ ] Each module: clear responsibility
- [ ] Clear public interfaces
- [ ] Internal implementation private
- [ ] No circular dependencies
- [ ] Dependency flow one direction only

Load: `architecture-module-split.md` for details

---

## Law: Code Review Standards

Before committing, verify:

- [ ] SRP: Each file/function ONE responsibility
- [ ] SOLID: Design principles applied
- [ ] Testing: 100% passing, 80%+ coverage
- [ ] Error Handling: All errors typed and handled
- [ ] Readability: Names clear, formatting consistent
- [ ] Traceability: All code traces to requirement
- [ ] Documentation: Public APIs documented
- [ ] No Warnings: Zero compiler/clippy warnings

Load: `quality-code-review-steering.md` for checklist

---

## Law: Violations Are Blocking

If code violates:
- SRP (multiple responsibilities)
- SOLID (tight coupling, large interfaces)
- Testing (incomplete tests)
- Error handling (silent failures)
- Readability (unclear names)

→ STOP  
→ Fix immediately  
→ Cannot proceed without fixing

---

## Law: File Size Limits

- [ ] No file >1000 lines (split into modules)
- [ ] No function >50 lines (break down)
- [ ] No struct without single concept

Violations → Refactor before merge

---

## Law: Line Length & Formatting

- [ ] Max 100 characters per line
- [ ] Use language formatter (rustfmt, black, prettier)
- [ ] Consistent indentation (4 spaces or 2 spaces)
- [ ] No trailing whitespace
- [ ] Consistent bracket style

---

## Law: Comments & Documentation

- [ ] Doc comments on public APIs
- [ ] Minimal implementation comments (code should be clear)
- [ ] TODO comments with clear descriptions
- [ ] No commented-out code
- [ ] Traceability comments for requirements

Load: `quality-code-review-steering.md` for comment standards

---

## Law: Testing Standards

For every function:

- [ ] Unit test written
- [ ] Happy path tested
- [ ] Error cases tested
- [ ] Edge cases tested
- [ ] All tests passing
- [ ] No skipped tests

Load: `quality-testing-steering.md` for test standards

---

## Enforcement Mechanisms

Before writing code:
- [ ] Analyze responsibilities (SRP check)
- [ ] Ensure SOLID compliance
- [ ] Plan test cases
- [ ] Plan error handling

After writing code:
- [ ] Run all tests (100% passing)
- [ ] Run formatter
- [ ] Run linter (zero warnings)
- [ ] Code review against checklist

If any check fails → Fix before proceeding

---

## Keywords for Loading This Document

When you encounter:
- "Code quality"
- "SRP violation"
- "SOLID"
- "Testing"
- "Modularity"
- "Code review"

→ Load this document

---

## Reference

- **quality-code-review-steering.md** - Code review checklist
- **quality-testing-steering.md** - Testing standards
- **quality-error-handling-steering.md** - Error handling
- **architecture-module-split.md** - Module organization
