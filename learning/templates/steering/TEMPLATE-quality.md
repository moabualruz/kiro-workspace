# [Quality Aspect] - Quality Steering Template

**Category**: Quality  
**Version**: 1.0  
**Date**: YYYY-MM-DD

**Focus Area**: [Error Handling | Testing | Code Review | Validation | Type Safety | Logging]

---

## Purpose

Binding quality steering for [aspect].  
Ensures all code maintains high standards for [aspect], catches defects early, and maintains consistency across specs.

---

## Core Quality Principles

1. **Zero Tolerance** — [Aspect] violations are blocking (never merge/commit with violations)
2. **Type-First** — Leverage type system to catch errors at compile-time, not runtime
3. **Test-Driven** — All [aspect] covered by tests before code ships
4. **Explicit Recovery** — Failures explicitly handled, never silent
5. **Traceable** — Every [aspect] decision linked to requirement

---

## When to Load This Steering File

- "Code review for [aspect]"
- "[Aspect] check"
- "Validate [aspect] in code"
- "Ensure no [aspect] violations"
- "Test [aspect] coverage"

---

## Quality Standards (Mandatory Enforcement)

### Standard 1: [Specific Quality Aspect]

**Rule**: [Specific enforceable rule]

**Why**: [Justification from learning]

**How to Verify**:
- Use [tool/technique]
- Check [specific pattern]
- Fail if [violation pattern]

**Example**:
```rust
// GOOD ✅
if let Err(e) = operation() {
    match e.kind() {
        ErrorKind::NotFound => { /* specific recovery */ }
        ErrorKind::PermissionDenied => { /* specific recovery */ }
    }
}

// BAD ❌
if let Err(_) = operation() {
    // Silent failure
}
```

### Standard 2: [Another Quality Aspect]

[Similar structure: Rule, Why, How to Verify, Example]

### Standard 3: [Third Quality Aspect]

[Similar structure]

---

## Code Review Checklist

Before approving code, verify:

### Aspect: [Quality Aspect Name]
- [ ] All [aspect] items follow Standard 1
- [ ] No [aspect] violations detected
- [ ] Tests cover [aspect] edge cases
- [ ] [Aspect] decisions traced to requirement
- [ ] Code comment explains [aspect] choice

### Aspect: [Quality Aspect Name]
- [ ] All [aspect] items follow Standard 2
- [ ] [Verification method] shows compliance
- [ ] [Aspect] metrics meet target [X%]

---

## Testing Standards

### Test Naming
```rust
test_req_[REQ_ID]_[aspect]_[scenario]
```

### Test Coverage Requirements
- Happy path: ✅ Covered
- Error cases: ✅ All major errors tested
- Edge cases: ✅ Per aspect requirements
- Recovery: ✅ Tested for all recovery paths

### Failure = Blocking
If any test fails:
- Code may NOT be committed
- Failure investigated before fix
- Root cause addressed, not symptom

---

## Quality Metrics

| Metric | Target | Tool | Failure Threshold |
|--------|--------|------|-------------------|
| [Metric 1] | [X]% | [tool] | < [Y]% |
| [Metric 2] | [X]% | [tool] | < [Y]% |
| [Aspect 1] Violations | 0 | [tool/manual] | > 0 |

---

## Related Learning Documents

- **knowledge-base**: learning/knowledge-base/[domain]/[aspect].md
- **best-practices**: learning/best-practices/[project]/[aspect-patterns].md
- **checklists**: learning/checklists/code-quality/[aspect]-checklist.md

---

## Stop Conditions (MANDATORY ESCALATE)

You MUST STOP and ask user if:

- [ ] Quality aspect unclear
- [ ] Standard contradicts requirement
- [ ] Test fails in ways suggesting design flaw
- [ ] Quality tool unavailable
- [ ] User asks to bypass standard

---

## Enforcement Workflow

```
Code Written
    ↓
Run Quality Tool → [Tool]
    ↓
Violations Found? → YES → Fix Code → Re-run
                  → NO ↓
Write Tests for [Aspect]
    ↓
Tests Passing? → NO → Fix Tests/Code
              → YES ↓
Code Review Checklist
    ↓
All Checks? → NO → Fix Issues
           → YES ↓
Mark Complete ✅
```

---

## Forbidden Actions

You MUST NOT:

- ❌ Commit code with [aspect] violations
- ❌ Skip [aspect] tests
- ❌ Use workarounds to bypass [aspect] rules
- ❌ Suppress warnings/errors from [aspect] tools
- ❌ Review code without [aspect] checklist

---

## Success Criteria

Code passes quality review when:

✅ 0 violations of Standard 1  
✅ 0 violations of Standard 2  
✅ 0 violations of Standard 3  
✅ 100% [aspect] tests passing  
✅ [Metric 1] meets target  
✅ [Metric 2] meets target  
✅ Code review checklist 100% passed  

---

## Reference

- **quality-steering.md** - Parent quality document
- **quality-code-review-steering.md** - Code review process
- **learning/checklists/code-quality/** - Quality checklists
