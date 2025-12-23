# [Feature Name] - Development Steering Template

**Category**: Development  
**Version**: 1.0  
**Date**: YYYY-MM-DD

**SSD Phase Links**:  
- Requirements: REQ-[NAME]
- Design: Section [X]
- Implementation: Task [ID]

---

## Purpose

High-level steering for developing [feature/capability].  
This steering ensures the development follows SSD phases, maintains traceability, and applies appropriate design patterns.

---

## Core Development Principles

1. **Requirements-First** — All code traces back to acceptance criteria in requirements.md
2. **Design-Driven** — Implementation follows architecture from design.md, section [X]
3. **Test-Driven** — Tests written before/during implementation, 100% passing
4. **Traceable** — Every function/module comments reference requirement + design + steering
5. **Error-Handling** — All failure paths typed-discriminated per quality-error-handling-steering.md

---

## When to Load This Steering File

- "Implementing [feature name]"
- "Developing [capability]"
- "Code for [requirement ID]"
- "Task [task ID]"

---

## SSD Workflow (What You MUST Do)

| Phase | Action | Deliverable |
|-------|--------|-------------|
| **Requirements** | Read requirements.md section X | Understanding of acceptance criteria |
| **Design** | Load design.md section Y | Architectural approach confirmed |
| **Tasks** | Find task [ID] in tasks.md | Metadata: REQ refs, Design refs |
| **Research** | Load steering docs for patterns | knowledge-base docs for principles |
| **Implementation** | Write code per design + steering | Code with traceability comments |
| **Testing** | Write tests per requirements | 100% tests passing, zero warnings |
| **Trace Update** | Mark task [ID] complete | Link code → test → requirement |

---

## Implementation Rules (Mandatory)

### Rule 1: Requirement Traceability

Every function/module MUST have header comment:
```rust
/// REQ-[ID]: [Requirement description]
/// Design: Section [X]
/// Steering: [steering-doc.md] (Rule [N])
```

### Rule 2: Design Adherence

Code structure MUST match design.md section [X]:
- Module organization: [pattern from design]
- Function signatures: [pattern from design]
- Error handling: [pattern from design]

### Rule 3: Error Handling

All fallible operations MUST:
- Type-discriminate errors (see quality-error-handling-steering.md)
- Provide specific recovery suggestions
- Log with file context (see operations-logging-steering.md)

### Rule 4: Testing

Tests MUST:
- Cover all acceptance criteria from requirements
- Test happy path AND error cases
- Follow naming: `test_req_[ID]_[scenario]`
- Achieve 80%+ coverage

### Rule 5: No Bypass

You MUST NOT:
- Skip any SSD phase
- Write code without design
- Leave code without tests
- Use generic error handling
- Implement without steering

---

## Code Quality Standards

| Aspect | Standard | Source |
|--------|----------|--------|
| Error Type Discrimination | All I/O errors type-discriminated | quality-error-handling-steering.md |
| Module Organization | Per design.md section [X] | architecture-module-split.md |
| Logging | Includes file/path context | operations-logging-steering.md |
| Comments | Every function has traceability comment | quality-code-review-steering.md |
| Tests | 100% acceptance criteria covered | quality-testing-steering.md |
| Warnings | Zero compiler/clippy warnings | quality-steering.md |

---

## Related Learning Documents

- **knowledge-base**: learning/knowledge-base/patterns/[pattern-name].md (if async, error-handling, etc.)
- **best-practices**: learning/best-practices/[project-name]/[feature-patterns].md
- **templates**: learning/templates/[type]/[template-name].md

---

## Stop Conditions (MANDATORY ESCALATE)

You MUST STOP and ask user if:

- [ ] Requirements unclear or incomplete
- [ ] Design contradicts requirements
- [ ] No steering found for needed pattern
- [ ] Task metadata incomplete (missing REQ/Design refs)
- [ ] Test fails in ways that suggest design flaw
- [ ] Requirement asks for bypass of steering rule

---

## Phase Completion Checklist

### Phase 1: Requirements (Complete in order)
- [ ] requirements.md read and understood
- [ ] All acceptance criteria clear
- [ ] No ambiguities in requirement
- [ ] Agent sign-off in requirements.md

### Phase 2: Design
- [ ] design.md section [X] read
- [ ] Design matches requirements
- [ ] Applicable patterns identified
- [ ] Steering docs loaded

### Phase 3: Tasks
- [ ] Task [ID] identified in tasks.md
- [ ] Task has metadata (REQ/Design refs)
- [ ] All dependencies verified complete

### Phase 4: Research
- [ ] Needed steering docs found/loaded
- [ ] Learning docs loaded for principles
- [ ] All patterns understood

### Phase 5: Implementation
- [ ] Implementation plan created
- [ ] Code written per design + steering
- [ ] Traceability comments added
- [ ] All tests written

### Phase 6: Testing
- [ ] 100% tests passing
- [ ] Zero compilation warnings
- [ ] Zero clippy warnings
- [ ] 80%+ code coverage

### Phase 7: Trace Update
- [ ] Task marked complete in tasks.md
- [ ] Requirements marked in requirements.md
- [ ] .agent-routing.json refreshed
- [ ] Next task identified

---

## Forbidden Actions

You MUST NOT:

- ❌ Write code without reading requirements.md
- ❌ Skip design review against requirements
- ❌ Use generic error handling
- ❌ Write code without tests
- ❌ Commit without 100% tests passing
- ❌ Skip SSD phase
- ❌ Leave traceability comments unwritten

---

## Success Criteria

This development is complete when:

✅ 100% tests passing  
✅ Zero compilation warnings  
✅ Every function traced to requirement + design + steering  
✅ Error handling type-discriminated  
✅ All acceptance criteria addressed  
✅ Task marked complete in tasks.md  
✅ .agent-routing.json refreshed  

---

## Reference

- **AGENTS.md** - SSD Workflow section
- **agent-execution-workflow.md** - Phase-by-phase details
- **quality-error-handling-steering.md** - Error handling rules
- **quality-testing-steering.md** - Testing standards
